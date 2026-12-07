//! The five settings of the second pass of fixes (spec 08, R11): the part size, the line cap, the answer cap, the
//! search time limit and the build folders. Each is read through one function here, which gives the setting's first
//! value when the setting is missing or has a shape it does not take.

use crate::names;
use serde_json::Value;
use std::time::Duration;

/// The first values.
pub const FIRST_PART_SIZE: u64 = 33_554_432;
pub const FIRST_LINE_CAP: u64 = 500;
pub const FIRST_ANSWER_CAP: u64 = 40_000;
pub const FIRST_SEARCH_TIME_LIMIT_MS: u64 = 120_000;
pub const FIRST_BUILD_FOLDERS: [&str; 6] = ["build", "target", "node_modules", ".git", ".cope", ".beads"];

/// A whole number above nought, or the first value.
fn whole(settings: &Value, name: &str, first: u64) -> u64 {
    settings[name].as_u64().filter(|n| *n > 0).unwrap_or(first)
}

/// The size of one part of a file the file tools hand out, in bytes.
pub fn part_size(settings: &Value) -> u64 {
    whole(settings, names::PART_SIZE, FIRST_PART_SIZE)
}

/// The most characters of a matching line a search gives.
pub fn line_cap(settings: &Value) -> u64 {
    whole(settings, names::LINE_CAP, FIRST_LINE_CAP)
}

/// The most characters of an answer, for both search and read.
pub fn answer_cap(settings: &Value) -> u64 {
    whole(settings, names::ANSWER_CAP, FIRST_ANSWER_CAP)
}

/// How long a search may run. Held in milliseconds, so that a test can set a short limit.
pub fn search_time_limit(settings: &Value) -> Duration {
    Duration::from_millis(whole(settings, names::SEARCH_TIME_LIMIT, FIRST_SEARCH_TIME_LIMIT_MS))
}

/// The names of the folders a search does not go into, at any depth. A list of non-empty words, or the first list.
pub fn build_folders(settings: &Value) -> Vec<String> {
    settings[names::BUILD_FOLDERS]
        .as_array()
        .and_then(|a| a.iter().map(|e| e.as_str().filter(|e| !e.trim().is_empty()).map(str::to_string)).collect::<Option<Vec<_>>>())
        .unwrap_or_else(|| FIRST_BUILD_FOLDERS.iter().map(|s| s.to_string()).collect())
}
