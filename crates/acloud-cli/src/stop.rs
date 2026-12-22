use std::sync::atomic::{AtomicBool, Ordering};

use crate::{Result, messages};

static REQUESTED: AtomicBool = AtomicBool::new(false);

pub fn listen() -> Result<()> {
    ctrlc::set_handler(|| REQUESTED.store(true, Ordering::SeqCst))
        .map_err(|e| messages::cannot_run("the stop signal", e))
}

pub fn requested() -> bool {
    REQUESTED.load(Ordering::SeqCst)
}
