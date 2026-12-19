//! The owner lock (design 4.2): only the app instance holding `agents.lock` in the data folder serves agents. The OS
//! releases it when the process ends, crash included, so a stale lock never blocks.

use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::Path;

pub const LOCK_FILE: &str = "agents.lock";

/// Held for as long as this value lives.
#[derive(Debug)]
pub struct OwnerLock {
    _file: File,
}

impl OwnerLock {
    /// `Ok(None)`: another instance serves agents.
    pub fn try_acquire(data_dir: &Path) -> io::Result<Option<OwnerLock>> {
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(data_dir.join(LOCK_FILE))?;
        match file.try_lock() {
            Ok(()) => Ok(Some(OwnerLock { _file: file })),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(e)) => Err(e),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_holders_never_both_serve() {
        let d = tempfile::tempdir().unwrap();
        let a = OwnerLock::try_acquire(d.path()).unwrap();
        assert!(a.is_some());
        assert!(OwnerLock::try_acquire(d.path()).unwrap().is_none());
        drop(a);
        assert!(OwnerLock::try_acquire(d.path()).unwrap().is_some());
    }
}
