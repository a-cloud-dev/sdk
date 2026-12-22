use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use wasmtime::component::{Component, HasSelf, Linker, Val};
use wasmtime::{Config, Engine, Error, Result, Store};

use crate::host::Journal;
use crate::host::bindings::Full as Bindings;
use crate::host::bindings::exports::acloud::http::handler;

const FUEL: u64 = 1_000_000_000;

/// What a request returned.
pub struct Answer {
    pub status: u16,
    pub body: String,
}

/// What a request cost.
pub struct Spent {
    /// Everything, start of the instance included.
    pub fuel: u64,
    /// The part of `fuel` spent before the first line of the handler.
    pub startup: u64,
    pub time: Duration,
}

struct Running {
    store: Store<Journal>,
    instance: wasmtime::component::Instance,
}

/// A built plugin that can be called like the server calls it.
pub struct Plugin {
    engine: Engine,
    component: Component,
    linker: Linker<Journal>,
    providers: Vec<Arc<Mutex<Plugin>>>,
    pub journal: Journal,
}

fn method(name: &str) -> handler::Method {
    match name {
        "POST" => handler::Method::Post,
        "PUT" => handler::Method::Put,
        "PATCH" => handler::Method::Patch,
        "DELETE" => handler::Method::Delete,
        _ => handler::Method::Get,
    }
}

impl Plugin {
    pub fn load(bytes: &[u8]) -> Result<Self> {
        let mut config = Config::new();
        config.consume_fuel(true);
        let engine = Engine::new(&config)?;
        let component = Component::new(&engine, bytes)?;
        let mut linker = Linker::new(&engine);
        Bindings::add_to_linker::<_, HasSelf<Journal>>(&mut linker, |state| state)?;
        Ok(Self {
            engine,
            component,
            linker,
            providers: Vec::new(),
            journal: Journal::default(),
        })
    }

    /// Every request gets a fresh instance, as on the server.
    fn start(&mut self) -> Result<Running> {
        let journal = std::mem::take(&mut self.journal);
        let mut store = Store::new(&self.engine, journal);
        store.set_fuel(FUEL)?;
        let instance = self.linker.instantiate(&mut store, &self.component)?;
        Ok(Running { store, instance })
    }

    pub fn request(&mut self, verb: &str, address: &str, body: &str) -> Result<(Answer, Spent)> {
        let (path, query) = address.split_once('?').unwrap_or((address, ""));
        let request = handler::Request {
            method: method(verb),
            path: path.to_owned(),
            query: query.to_owned(),
            headers: Vec::new(),
            body: handler::Content::Bytes(body.as_bytes().to_vec()),
        };
        let began = Instant::now();
        let mut running = self.start()?;
        let startup = FUEL - running.store.get_fuel()?;
        let bindings = Bindings::new(&mut running.store, &running.instance)?;
        let found = bindings
            .acloud_http_handler()
            .call_handle(&mut running.store, &request);
        let time = began.elapsed();
        let fuel = FUEL - running.store.get_fuel()?;
        self.journal = running.store.into_data();
        let response = found?;
        let answer = Answer {
            status: response.status,
            body: match response.body {
                handler::AnswerBody::Bytes(bytes) => String::from_utf8_lossy(&bytes).into_owned(),
                handler::AnswerBody::Blob(id) => format!("blob {id}"),
            },
        };
        let spent = Spent {
            fuel,
            startup,
            time,
        };
        Ok((answer, spent))
    }

    /// Calls a function the plugin offers to others.
    pub fn offered(&mut self, interface: &str, name: &str, values: &[Val]) -> Result<Vec<Val>> {
        let mut running = self.start()?;
        let missing = || Error::msg(format!("{interface} {name} is not offered"));
        let store = &mut running.store;
        let parent = running
            .instance
            .get_export_index(&mut *store, None, interface)
            .ok_or_else(missing)?;
        let index = running
            .instance
            .get_export_index(&mut *store, Some(&parent), name)
            .ok_or_else(missing)?;
        let function = running
            .instance
            .get_func(&mut *store, index)
            .ok_or_else(missing)?;
        let mut results = vec![Val::Bool(false); function.ty(&*store).results().len()];
        let outcome = function.call(&mut *store, values, &mut results);
        self.journal = running.store.into_data();
        outcome.map(|()| results)
    }

    /// Connects the functions named `names` of `interface` to another plugin.
    pub fn provide(
        &mut self,
        interface: &str,
        names: &[&str],
        provider: &Arc<Mutex<Plugin>>,
    ) -> Result<()> {
        let mut instance = self.linker.instance(interface)?;
        for name in names {
            let target = Arc::clone(provider);
            let (interface, called) = (interface.to_owned(), (*name).to_owned());
            instance.func_new(name, move |mut store, _, values, results| {
                store.data_mut().events.push(format!("call {called}"));
                let mut provider = target
                    .lock()
                    .map_err(|_| Error::msg("the other plugin crashed"))?;
                let found = provider.offered(&interface, &called, values)?;
                for (slot, value) in results.iter_mut().zip(found) {
                    *slot = value;
                }
                Ok(())
            })?;
        }
        self.providers.push(Arc::clone(provider));
        Ok(())
    }
}
