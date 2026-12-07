//! One Gate per project, held by a lock the operating system holds for the life of the process (spec 02, B1).
//! The system drops the lock when the process dies, however suddenly, so nothing is left to clear away.

use serde_json::{json, Value};
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

/// The lock, held while this value lives.
pub struct Lock {
    _file: File,
    dir: PathBuf,
}

pub enum Refused {
    /// Another Gate holds it. The address is from its record, if the record could be read.
    Held(Option<Value>),
    Io(io::Error),
}

pub fn address_path(dir: &Path) -> PathBuf {
    dir.join("address.json")
}

/// Read the record of the running Gate's address.
pub fn read_address(dir: &Path) -> Option<Value> {
    serde_json::from_str(&fs::read_to_string(address_path(dir)).ok()?).ok()
}

pub fn acquire(dir: &Path) -> Result<Lock, Refused> {
    fs::create_dir_all(dir).map_err(Refused::Io)?;
    let file = OpenOptions::new().create(true).read(true).write(true).truncate(false).open(dir.join("lock")).map_err(Refused::Io)?;
    match file.try_lock() {
        Ok(()) => Ok(Lock { _file: file, dir: dir.to_path_buf() }),
        Err(TryLockError::WouldBlock) => Err(Refused::Held(read_address(dir))),
        Err(TryLockError::Error(e)) => Err(Refused::Io(e)),
    }
}

impl Lock {
    /// Write the record of this Gate's address: port, pid, version and stamp.
    pub fn record(&self, port: u16) -> io::Result<()> {
        let (version, stamp) = crate::identity();
        let when = crate::clock::now_secs();
        let text = json!({ "port": port, "pid": std::process::id(), "version": version, "stamp": stamp, "started": when }).to_string();
        let tmp = self.dir.join("address.json.tmp");
        fs::write(&tmp, text)?;
        fs::rename(&tmp, address_path(&self.dir))
    }
}
