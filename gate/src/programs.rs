//! The one finder of programs (spec 07, A3): a program's name is turned into the file to run.
//!
//! The folders to look through and the endings Windows can run are both handed in. Neither is fixed here, and this
//! module reads no setting of the machine: whoever calls it says where to look and what counts as runnable.

use std::fmt;
use std::path::PathBuf;

/// No file Windows can run was found by this name: the name, and the folders looked in, in the order they were
/// looked through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotFound {
    pub name: String,
    pub folders: Vec<PathBuf>,
}

impl fmt::Display for NotFound {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let folders: Vec<String> = self.folders.iter().map(|folder| folder.display().to_string()).collect();
        write!(f, "not found: no file Windows can run is named {} in the folders looked in: {}", self.name, folders.join("; "))
    }
}

impl std::error::Error for NotFound {}

/// The file to run for a program's name: the folders are looked through in order, and the pick is the first file
/// that is the name with an ending on the list. Within one folder the endings are tried in the list's order. A file
/// that is the name with no ending is never the pick.
pub fn find(name: &str, folders: &[PathBuf], endings: &[String]) -> Result<PathBuf, NotFound> {
    for folder in folders {
        for ending in endings {
            let file = folder.join(format!("{name}{ending}"));
            if file.is_file() {
                return Ok(file);
            }
        }
    }
    Err(NotFound { name: name.to_string(), folders: folders.to_vec() })
}
