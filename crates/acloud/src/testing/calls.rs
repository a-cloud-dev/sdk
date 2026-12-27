//! How often one request may call, as the server counts it.

use crate::host::{Fault, FaultKind};

const PLATFORM_CALLS: u32 = 10_000;
const PLUGIN_CALLS: u32 = 256;

#[derive(Default)]
pub(super) struct Calls {
    platform: u32,
    plugin: u32,
    exceeded: Option<&'static str>,
}

impl Calls {
    pub(super) fn platform_count(&self) -> u32 {
        self.platform
    }

    /// Why the request has to fail, once a limit was passed.
    pub(super) fn exceeded(&self) -> Option<&'static str> {
        self.exceeded
    }

    fn take(
        counter: &mut u32,
        most: u32,
        exceeded: &mut Option<&'static str>,
        message: &'static str,
    ) -> Result<(), Fault> {
        if *counter >= most {
            exceeded.get_or_insert(message);
        }
        *counter = counter.saturating_add(1);
        match *exceeded {
            Some(found) => Err(Fault::new(FaultKind::Limit, found)),
            None => Ok(()),
        }
    }

    pub(super) fn platform(&mut self) -> Result<(), Fault> {
        let message = "more than 10,000 platform calls in one request: every statement, \
                       file and notification is one";
        let exceeded = &mut self.exceeded;
        Self::take(&mut self.platform, PLATFORM_CALLS, exceeded, message)
    }

    pub(super) fn plugin(&mut self) -> Result<(), Fault> {
        let message = "more than 256 calls to other plugins in one request: ask once \
                       with a list";
        let exceeded = &mut self.exceeded;
        Self::take(&mut self.plugin, PLUGIN_CALLS, exceeded, message)
    }
}
