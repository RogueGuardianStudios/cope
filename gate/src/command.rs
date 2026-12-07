//! Running a program the Gate was told to run.

use crate::ledger::Ledger;
use serde_json::{json, Value};
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::io::Read;
use std::process::{Child, Command, Output, Stdio};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

/// The variables a program is started with: those of the Gate's own whose names are on the allow list, whatever
/// their case, and no others (spec 01, 5.4). A variable whose name is not plain text is never on a list.
pub fn environment(keep: &[String]) -> Vec<(OsString, OsString)> {
    std::env::vars_os().filter(|(k, _)| k.to_str().is_some_and(|k| keep.iter().any(|a| a.eq_ignore_ascii_case(k)))).collect()
}

/// The names of the machine's two settings the one finder looks with: its list of folders and its list of endings.
const FOLDERS: &str = "PATH";
const ENDINGS: &str = "PATHEXT";

/// The file to run for a program as a check or a grant names it, found with the one finder of programs (A3), looking
/// with the machine's settings as they are now (A6): its list of folders in order, and its own list of endings
/// Windows can run, written small as the installer writes them.
///
/// A whole path is that file, where it is one. A name that carries an ending on the list is that file, looked for
/// through the folders. A path that is not whole is looked for nowhere. Any other name is the name with an ending.
pub fn find(settings: &Value, program: &str) -> Result<PathBuf, String> {
    if Path::new(program).is_absolute() {
        return if Path::new(program).is_file() { Ok(PathBuf::from(program)) } else { Err(format!("not found: there is no file at {program}")) };
    }
    let fresh = crate::machine::environment(settings, &[FOLDERS.to_string(), ENDINGS.to_string()]);
    let value = |name: &str| fresh.iter().find(|(k, _)| k.to_str().is_some_and(|k| k.eq_ignore_ascii_case(name))).map(|(_, v)| v.clone()).unwrap_or_default();
    let folders: Vec<PathBuf> = std::env::split_paths(&value(FOLDERS)).filter(|folder| folder.is_absolute()).collect();
    let endings: Vec<String> = value(ENDINGS).to_string_lossy().split(';').map(str::trim).filter(|e| !e.is_empty()).map(str::to_lowercase).collect();
    if program.is_empty() || program.contains(['/', '\\', ':']) {
        return Err(crate::programs::NotFound { name: program.to_string(), folders }.to_string());
    }
    let carries = Path::new(program).extension().map(|e| format!(".{}", e.to_string_lossy().to_lowercase())).is_some_and(|e| endings.contains(&e));
    let looked = if carries { crate::programs::find(program, &folders, &[String::new()]) } else { crate::programs::find(program, &folders, &endings) };
    looked.map_err(|not_found| not_found.to_string())
}

// carries out: tool-runner:runs-it
/// Start a program with its arguments: nothing on its input, and only the variables on the allow list (spec 01, 8.4
/// and 5.4), with the machine's settings read afresh as the settings say (A6). It knows nothing of who asked or why.
///
/// A program is started directly, with no shell, except a '.cmd' or '.bat' file: Rust's standard library starts
/// one of those through Windows' command program (`cmd.exe /e:ON /v:OFF /d /c`), quoting each argument itself so
/// that it arrives as it was given, and refusing to start one whose arguments it cannot quote safely.
///
/// Each program is put in a job of its own as soon as it is started, and everything it starts is in that job with it,
/// so that ending the job ends them all, a program whose parent has already ended among them (spec 07, A5).
pub fn start(program: &str, args: &[String], dir: &Path, keep: &[String], settings: &Value) -> std::io::Result<Child> {
    let child = Command::new(program).args(args).current_dir(dir).env_clear().envs(crate::machine::environment(settings, keep)).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
    if let Some(job) = job::Job::holding(&child) {
        jobs().insert(child.id(), job);
    }
    Ok(child)
}

/// The job each started program is in, by the program's number, until the wait for it is over.
fn jobs() -> std::sync::MutexGuard<'static, std::collections::HashMap<u32, job::Job>> {
    static JOBS: std::sync::OnceLock<Mutex<std::collections::HashMap<u32, job::Job>>> = std::sync::OnceLock::new();
    JOBS.get_or_init(Default::default).lock().unwrap_or_else(|e| e.into_inner())
}

/// End everything still running of a program the Gate started: everything in its job.
fn end_its_job(pid: u32) {
    if let Some(job) = jobs().get(&pid) {
        job.end();
    }
}

/// A Windows job object, declared straight against kernel32, which the standard library already links.
#[cfg(windows)]
mod job {
    use std::ffi::c_void;
    use std::os::windows::io::AsRawHandle;

    type Handle = *mut c_void;

    #[link(name = "kernel32")]
    extern "system" {
        fn CreateJobObjectW(attributes: *mut c_void, name: *const u16) -> Handle;
        fn AssignProcessToJobObject(job: Handle, process: Handle) -> i32;
        fn TerminateJobObject(job: Handle, exit_code: u32) -> i32;
        fn CloseHandle(handle: Handle) -> i32;
    }

    /// A job of its own, holding one program and everything it starts. Closing it ends nothing.
    pub struct Job(Handle);

    // SAFETY: a job's handle may be used and closed from any thread.
    unsafe impl Send for Job {}

    impl Job {
        /// A new job with the program in it, or nothing where Windows would not make one or put the program in it.
        pub fn holding(child: &std::process::Child) -> Option<Job> {
            // SAFETY: no attributes and no name are asked for; a null handle is how failure is told.
            let handle = unsafe { CreateJobObjectW(std::ptr::null_mut(), std::ptr::null()) };
            if handle.is_null() {
                return None;
            }
            let job = Job(handle);
            // SAFETY: both handles are open: the job's is ours, and the program's is held by `child`.
            let put = unsafe { AssignProcessToJobObject(job.0, child.as_raw_handle() as Handle) };
            (put != 0).then_some(job)
        }

        /// End every program in the job, with the code 1.
        pub fn end(&self) {
            // SAFETY: the handle is open until the job is dropped.
            unsafe { TerminateJobObject(self.0, 1) };
        }
    }

    impl Drop for Job {
        fn drop(&mut self) {
            // SAFETY: the handle is open, and is closed once, here.
            unsafe { CloseHandle(self.0) };
        }
    }
}

/// Elsewhere than on Windows there is no job, and a program is ended by its tree alone.
#[cfg(not(windows))]
mod job {
    pub struct Job;
    impl Job {
        pub fn holding(_: &std::process::Child) -> Option<Job> {
            None
        }
        pub fn end(&self) {}
    }
}

// carries out: tool-runner:captures-raw-result
/// What a program that has ended produced: how it ended, and everything it printed, kept whole in the log's own
/// store (8.6). What a stopped program had printed is kept too (11.4). This is the result that counts.
pub fn captured(ledger: &Ledger, out: &Output, stopped: bool) -> Result<Value, String> {
    let mut all = out.stdout.clone();
    all.extend_from_slice(&out.stderr);
    let (pointer, hash, lines) = ledger.keep_output(&all).map_err(|e| e.to_string())?;
    Ok(json!({ "exit_code": out.status.code(), "lines": lines, "output": pointer, "hash": hash, "stopped": stopped }))
}

/// The longest any command may be let run: one day. A check's own limit longer than it is refused, the Orc may write
/// no longer setting, and the setting and the wait are held to it, so that no limit can make the wait overflow.
pub const LIMIT_CEILING: Duration = Duration::from_secs(86_400);

/// The limit where the project's settings name none: 10 minutes (spec 07, A5).
pub const LIMIT_WHERE_NONE_IS_SET: Duration = Duration::from_secs(600);

/// The time limit of every command a Runner asks the Gate to run: the project's setting, in seconds, or 10 minutes
/// where it is absent (spec 07, A5), and never longer than the ceiling, whatever the settings file says.
pub fn limit(settings: &Value) -> Duration {
    settings[crate::names::COMMAND_LIMIT].as_u64().map(Duration::from_secs).unwrap_or(LIMIT_WHERE_NONE_IS_SET).min(LIMIT_CEILING)
}

/// Wait for a started program to end, reading everything it prints as it goes. Every command is answered by its
/// limit at the latest (spec 07, A5). At the limit the program is ended with everything it started. The wait for
/// its output is bounded by the same limit: where the program has ended, or been ended, while something it started
/// still holds its output open, what was read by the limit is what it produced, and it counts as having run past
/// its limit. Returns what it produced, and whether it ran past its limit. A program stopped from elsewhere (11.4)
/// ends the wait as it ends.
pub fn wait_within(mut child: Child, limit: Duration) -> std::io::Result<(Output, bool)> {
    /// Read one of the program's outputs into `into` as it comes, and say on `done` when it is closed.
    fn reading(from: Option<impl Read + Send + 'static>, into: Arc<Mutex<Vec<u8>>>, done: mpsc::Sender<()>) {
        std::thread::spawn(move || {
            if let Some(mut from) = from {
                let mut chunk = [0u8; 8192];
                while let Ok(n) = from.read(&mut chunk) {
                    if n == 0 {
                        break;
                    }
                    into.lock().unwrap_or_else(|e| e.into_inner()).extend_from_slice(&chunk[..n]);
                }
            }
            let _ = done.send(());
        });
    }
    let (stdout, stderr) = (Arc::new(Mutex::new(Vec::new())), Arc::new(Mutex::new(Vec::new())));
    let (done, closed) = mpsc::channel();
    reading(child.stdout.take(), stdout.clone(), done.clone());
    reading(child.stderr.take(), stderr.clone(), done);
    // A limit too large to add to now is held to the ceiling, and the wait still ends at it.
    let now = Instant::now();
    let deadline = now.checked_add(limit).unwrap_or(now + LIMIT_CEILING);
    let mut past = false;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if !past && Instant::now() >= deadline {
            past = true;
            end_tree(child.id());
            let _ = child.kill();
        }
        std::thread::sleep(Duration::from_millis(25));
    };
    // The output is waited for until the limit, and no longer. Ended at the limit, what it started has a moment
    // to let go of the output as it goes.
    let until = if past { Instant::now() + AFTER_THE_END } else { deadline };
    let mut open = 2;
    while open > 0 {
        match closed.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(()) => open -= 1,
            Err(_) => {
                past = true;
                break;
            }
        }
    }
    // Past the limit, whatever is still running of it is ended: a program whose parent has already ended, too.
    if past {
        end_its_job(child.id());
    }
    jobs().remove(&child.id());
    let taken = |v: &Arc<Mutex<Vec<u8>>>| v.lock().unwrap_or_else(|e| e.into_inner()).clone();
    Ok((Output { status, stdout: taken(&stdout), stderr: taken(&stderr) }, past))
}

/// How long the output of a program ended at its limit is waited for, for what it started to let go of it.
const AFTER_THE_END: Duration = Duration::from_secs(2);

pub fn end_tree(pid: u32) {
    // Every process it started goes with it (11.4): everything in its job, where the Gate put it in one, and its
    // tree as Windows can find it.
    end_its_job(pid);
    let _ = Command::new("C:\\Windows\\System32\\taskkill.exe").args(["/PID", &pid.to_string(), "/T", "/F"]).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_on_the_list_is_passed_whatever_its_case() {
        let keep = vec!["path".to_string()];
        let got = environment(&keep);
        assert!(got.iter().all(|(k, _)| k.to_str().unwrap().eq_ignore_ascii_case("path")));
        assert_eq!(got.len(), 1, "PATH is set wherever tests run");
        assert!(environment(&[]).is_empty());
    }

    #[test]
    fn the_limit_of_a_command_is_the_projects_setting_and_10_minutes_where_it_is_absent() {
        assert_eq!(limit(&json!({})), Duration::from_secs(10 * 60));
        assert_eq!(limit(&json!({ "command_limit_secs": 3 })), Duration::from_secs(3));
    }
}
