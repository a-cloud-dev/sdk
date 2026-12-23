use acloud::host::{Fault, FaultKind, Host, Level, Rows, Services, SettingValue, install};
use acloud::{Actor, Person, Result, Value, blobs};

struct Uploads;

impl Services for Uploads {
    fn upload_start(&mut self, _name: &str, _media_type: &str) -> Result<u64, Fault> {
        Ok(1)
    }
}

fn absent<T>() -> Result<T, Fault> {
    Err(Fault::new(FaultKind::Unavailable, "not in this test"))
}

impl Host for Uploads {
    fn query(&mut self, _statement: &str, _parameters: Vec<Value>) -> Result<Rows, Fault> {
        absent()
    }
    fn begin(&mut self) -> Result<(), Fault> {
        absent()
    }
    fn commit(&mut self) -> Result<(), Fault> {
        absent()
    }
    fn rollback(&mut self) -> Result<(), Fault> {
        absent()
    }
    fn actor(&mut self) -> Result<Actor, Fault> {
        absent()
    }
    fn people(&mut self, _ids: &[String]) -> Result<Vec<Person>, Fault> {
        absent()
    }
    fn setting(&mut self, _name: &str) -> Result<Option<SettingValue>, Fault> {
        absent()
    }
    fn log(&mut self, _level: Level, _message: &str, _fields: &[(&str, &str)]) {}
    fn services(&mut self) -> Option<&mut dyn Services> {
        Some(self)
    }
}

pub fn started() -> Result<blobs::Upload> {
    let _host = install(Box::new(Uploads));
    blobs::create("a.txt", "text/plain")
}
