//! The plain form of a path.
//!
//! The exact form of a path on Windows starts with `\\?\`. The Guard makes and compares exact forms; git and most
//! other programs will not take one. Everything handed to a program, and everything compared with what a program
//! or a person wrote, uses the plain form.

use std::path::{Path, PathBuf};

const EXACT: &str = "\\\\?\\";

pub fn plain_str(path: &str) -> &str {
    path.trim_start_matches(EXACT)
}

pub fn plain(path: &Path) -> PathBuf {
    PathBuf::from(plain_str(&path.to_string_lossy()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_exact_form_and_the_plain_form_come_out_the_same() {
        assert_eq!(plain(Path::new("\\\\?\\C:\\a\\b")), PathBuf::from("C:\\a\\b"));
        assert_eq!(plain(Path::new("C:\\a\\b")), PathBuf::from("C:\\a\\b"));
        assert_eq!(plain_str("\\\\?\\C:\\a"), "C:\\a");
    }
}
