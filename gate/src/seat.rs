//! The Orc's secret (spec 02, F1): made once, kept in the Gate's folder, which no Runner can read.

use std::fs;
use std::io;
use std::path::Path;

/// The Orc's secret: kept in the Gate's folder, outside every Runner's root. Made on first need, then read.
pub fn orc_secret(dir: &Path) -> io::Result<String> {
    let file = dir.join("orc-secret");
    if let Ok(t) = fs::read_to_string(&file) {
        let t = t.trim().to_string();
        if !t.is_empty() {
            return Ok(t);
        }
    }
    let key = crate::secret::fresh().map_err(io::Error::other)?;
    fs::create_dir_all(dir)?;
    fs::write(&file, &key)?;
    Ok(key)
}
