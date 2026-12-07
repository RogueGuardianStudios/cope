//! A project, a Gate, the test PlayBook and the stand-in agent host: what a test needs to run Runners with no model.

use cope_gate::dispatch::{self, Ask};
use cope_gate::gate::{lock, Gate, Shared};
use cope_gate::git;
use cope_gate::ledger::Ledger;
use cope_gate::tracker::{InMemory, Tickets};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

pub const HOST: &str = env!("CARGO_BIN_EXE_standin-host");

pub struct World {
    pub shared: Shared,
    pub store: Arc<InMemory>,
    pub project: PathBuf,
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.project);
        let _ = std::fs::remove_dir_all(super::made_up_machine_settings(&self.project));
    }
}

/// A project that is a repository with one commit, a Gate listening for it, the test PlayBook, the stand-in for
/// an agent host, and tickets kept in memory.
pub fn world(name: &str) -> World {
    world_with(name, json!({}))
}

/// The same, with some settings changed, and its Gate standing on a made-up machine whose places are `machine`: a
/// role that reads the machine is given those places in place of the machine's fixed drives. No setting says so.
pub fn world_on_machine(name: &str, change: Value, machine: &[PathBuf]) -> World {
    let w = world_with(name, change);
    cope_gate::guard::made_up_machine(&w.project, machine.to_vec());
    w
}

/// The same, with some settings changed.
pub fn world_with(name: &str, change: Value) -> World {
    let project = std::env::temp_dir().join(format!("cope-runners-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&project);
    std::fs::create_dir_all(project.join("src")).unwrap();
    std::fs::write(project.join("src").join("a.txt"), "alpha\n").unwrap();
    std::fs::write(project.join("src").join("expected.txt"), "right\n").unwrap();
    std::fs::write(project.join(".gitignore"), ".cope/\n").unwrap();
    git::run(&project, &["init", "-q"]).unwrap();
    git::run(&project, &["add", "-A"]).unwrap();
    git::run(&project, &["commit", "-q", "-m", "start"]).unwrap();
    let mut settings = json!({
        "playbook": PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().join("playbooks").join("test"),
        "host": { "program": HOST },
        "tiers": { "low": { "model": "none", "effort": "low" }, "middle": { "model": "none", "effort": "medium" }, "high": { "model": "none", "effort": "high" } },
        "grants": [], "command_environment": ["SYSTEMROOT", "PATH", "TEMP", "TMP"],
        "refusals": { "plain": 2, "probing": 1 }, "fix_rounds": 1, "plan_rounds": 1,
        // A made-up machine: no Gate of a test asks Windows for the person's own stored settings.
        "machine_settings": super::made_up_machine_settings(&project),
    });
    for (k, v) in change.as_object().into_iter().flatten() {
        settings[k] = v.clone();
    }
    let mut gate = Gate::new(Ledger::open(&project.join(".cope").join("gate")).unwrap(), project.clone(), settings);
    let store = Arc::new(InMemory::default());
    gate.tickets = store.clone();
    cope_gate::wire(&mut gate);
    let shared: Shared = Arc::new((Mutex::new(gate), Condvar::new()));
    let port = cope_gate::http::listen(&shared, 0).unwrap();
    lock(&shared).port = port;
    World { shared, store, project }
}

impl World {
    /// Start a role with a script for the stand-in to follow. Returns what the Dispatcher said.
    pub fn try_start(&self, role: &str, ticket: Option<&str>, of: Option<&str>, steps: Value) -> Result<Value, String> {
        let task = format!("Follow this. <<<standin {steps} standin>>>");
        dispatch::start(&self.shared, &Ask { role, ticket, question: Some(&task), worktree_of: of, pointers: None, hand_in: None, one_tier_up: false })
    }

    pub fn start(&self, role: &str, ticket: Option<&str>, of: Option<&str>, steps: Value) -> String {
        self.try_start(role, ticket, of, steps).unwrap()["session"].as_str().unwrap().to_string()
    }

    /// Wait for a session to close. Returns its cause.
    pub fn ended(&self, id: &str) -> String {
        let end = Instant::now() + Duration::from_secs(30);
        let mut g = lock(&self.shared);
        loop {
            if g.session(id).unwrap().closed {
                return g.session(id).unwrap().cause.clone().unwrap_or_default();
            }
            assert!(Instant::now() < end, "{id} did not end");
            g = self.shared.1.wait_timeout(g, Duration::from_millis(100)).unwrap().0;
        }
    }

    /// Start a role and wait for it to end. Returns its name and the cause of its end.
    pub fn run(&self, role: &str, ticket: Option<&str>, of: Option<&str>, steps: Value) -> (String, String) {
        let id = self.start(role, ticket, of, steps);
        let cause = self.ended(&id);
        (id, cause)
    }

    pub fn entries(&self) -> Vec<Value> {
        lock(&self.shared).ledger.entries()
    }

    /// The bodies of one session's entries of one kind.
    pub fn kept(&self, id: &str, kind: &str) -> Vec<Value> {
        self.entries().into_iter().filter(|e| e["session"] == id && e["kind"] == kind).map(|e| e["body"].clone()).collect()
    }

    /// A ticket that is approved and ready, whose one check is `program` with `args`.
    pub fn ticket(&self, program: &str, args: &[&str]) -> String {
        let name = self.store.create("T", "what T delivers", &json!({ "checks": [{ "program": program, "args": args }], "paths": ["src/**"], "plan": 1, "blocked_by": [] })).unwrap();
        self.store.approve(&[name.clone()]).unwrap();
        name
    }
}

pub fn read(path: &str) -> Value {
    json!({ "call": "read", "args": { "path": path } })
}

pub fn write(path: &str, content: &str) -> Value {
    json!({ "call": "write", "args": { "path": path, "content": content } })
}

pub fn report(v: Value) -> Value {
    json!({ "report": v })
}
