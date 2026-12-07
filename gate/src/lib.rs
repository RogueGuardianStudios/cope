//! COPE's Gate. The Guard and the Ledger were proven in the trial in /spike and are carried over from it.
//! Clause numbers in comments are those of spec 01, "Starting a confined Runner".


/// The version string and the build stamp. The env vars COPE_VERSION_OVERRIDE and COPE_STAMP_OVERRIDE
/// stand in for them, so tests can tell two builds apart without two builds.
pub fn identity() -> (String, String) {
    identity_with(std::env::var("COPE_VERSION_OVERRIDE").ok(), std::env::var("COPE_STAMP_OVERRIDE").ok())
}

pub fn identity_with(version: Option<String>, stamp: Option<String>) -> (String, String) {
    (version.unwrap_or_else(|| env!("CARGO_PKG_VERSION").to_string()), stamp.unwrap_or_else(|| env!("COPE_BUILD_STAMP").to_string()))
}

/// What `version` prints: `<version> <stamp>`.
pub fn version_line() -> String {
    let (v, s) = identity();
    format!("{v} {s}")
}

/// Give a Gate the actions it can take as a slot of an agent pattern, and the part that takes a Runner's report.
/// This is where the parts are put together: the engine knows an action by its name, and the Guard hands a report
/// on, and neither knows which part carries it out.
pub fn wire(gate: &mut gate::Gate) {
    gate.actions.insert("land".into(), land::as_action);
    gate.actions.insert("keep proposals".into(), retro::as_action);
    gate.take_report = Some(dispatch::take_report);
    // The machine's settings as the Gate starts, so that what changes on the machine while it runs is known.
    machine::started(&gate.settings);
}

pub mod api;
pub mod bindings;
pub mod bringin;
pub mod caps;
pub mod cards;
pub mod chart;
pub mod clock;
pub mod command;
pub mod conformance;
pub mod copying;
pub mod decisions;
pub mod dispatch;
pub mod engine;
pub mod files;
pub mod firstcontact;
pub mod gate;
pub mod git;
pub mod guard;
pub mod guidance;
pub mod history;
pub mod http;
pub mod install;
pub mod land;
pub mod ledger;
pub mod lock;
pub mod machine;
pub mod mapchange;
pub mod names;
pub mod net;
pub mod ontology;
pub mod orc;
pub mod overrun;
pub mod page;
pub mod parts;
pub mod past;
pub mod paths;
pub mod plan;
pub mod playbook;
pub mod programs;
pub mod research;
pub mod retro;
pub mod reword;
pub mod runner;
pub mod scan;
pub mod seat;
pub mod secret;
pub mod settings;
pub mod setup;
pub mod taxonomy;
pub mod things;
pub mod tools;
pub mod tracker;
pub mod uses;
pub mod usual;
pub mod withdraw;
pub mod work;
