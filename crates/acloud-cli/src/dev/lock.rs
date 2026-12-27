use std::fs::{File, TryLockError};

use crate::messages::dev as messages;
use crate::{Result, messages as general, user};

/// Held while `dev` runs for a plugin with an a.cloud of its own. The system
/// lets go of it when the process ends, however it ends.
pub struct Lock {
    _file: File,
}

impl Lock {
    pub fn take(plugin: &str) -> Result<Self> {
        let folder = user::folder()?.join("dev");
        user::ensure(&user::folder()?)?;
        user::ensure(&folder)?;
        let path = folder.join(format!("{plugin}.lock"));
        let file = user::open_private(&path)?;
        match file.try_lock() {
            Ok(()) => Ok(Self { _file: file }),
            Err(TryLockError::WouldBlock) => Err(messages::already_runs(plugin)),
            Err(TryLockError::Error(problem)) => Err(general::file(&path, problem)),
        }
    }
}
