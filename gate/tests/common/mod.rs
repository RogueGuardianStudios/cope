//! Helpers for tests that need a real Gate: the built program, run in a temp project on a port of its own.
#![allow(dead_code)]

pub mod book;
pub mod machine;
pub mod world;

use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

pub const GATE: &str = env!("CARGO_BIN_EXE_cope-gate");

/// A port nothing holds now.
pub fn free_port() -> u16 {
    TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port()
}

/// A temp project with settings naming `port`, and a made-up place for the machine's stored settings.
pub fn project(name: &str, port: u16) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cope-test-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join(".cope")).unwrap();
    let settings = serde_json::json!({ "port": port, "goal": "test", "machine_settings": made_up_machine_settings(&dir) });
    fs::write(dir.join(".cope").join("settings.json"), settings.to_string()).unwrap();
    dir
}

/// A made-up place for a test's Gate to read the machine's stored settings from, in place of Windows' own: a
/// folder under the temporary folder, holding the list for the machine and the list for the person, both empty.
/// So no Gate a test makes asks reg.exe for the person's own settings. The same `beside` gives the same folder,
/// and its name holds no word of the path it is for, so a test's own name does not come into the settings.
pub fn made_up_machine_settings(beside: &Path) -> PathBuf {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    beside.hash(&mut hasher);
    let folder = std::env::temp_dir().join(format!("cope-made-up-machine-{:016x}", hasher.finish()));
    fs::create_dir_all(&folder).unwrap();
    for list in [cope_gate::machine::MACHINE_FILE, cope_gate::machine::USER_FILE] {
        if !folder.join(list).is_file() {
            fs::write(folder.join(list), "").unwrap();
        }
    }
    folder
}

/// A junction at `at` leading to the folder `to`, made through Windows' own calls with no program started: the
/// folder is made, opened as a reparse point, and given the mount-point data that names `to`. A junction needs no
/// special rights, which a symbolic link does.
pub fn junction(at: &Path, to: &Path) {
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn CreateFileW(name: *const u16, access: u32, share: u32, security: *mut u8, disposition: u32, flags: u32, template: isize) -> isize;
        fn DeviceIoControl(device: isize, code: u32, input: *const u8, input_len: u32, output: *mut u8, output_len: u32, returned: *mut u32, overlapped: *mut u8) -> i32;
        fn CloseHandle(handle: isize) -> i32;
    }
    const GENERIC_WRITE: u32 = 0x4000_0000;
    const OPEN_EXISTING: u32 = 3;
    const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
    const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
    const FSCTL_SET_REPARSE_POINT: u32 = 0x0009_00A4;
    const IO_REPARSE_TAG_MOUNT_POINT: u32 = 0xA000_0003;
    const INVALID_HANDLE_VALUE: isize = -1;
    // The target whole, from its drive, with no long-path prefix: the name Windows reads ('\??\' before it) and the
    // name it shows.
    let target = fs::canonicalize(to).unwrap().to_string_lossy().trim_start_matches(r"\\?\").to_string();
    let wide = |s: &str| std::ffi::OsStr::new(s).encode_wide().collect::<Vec<u16>>();
    let (substitute, print) = (wide(&format!(r"\??\{target}")), wide(&target));
    let bytes = |w: &[u16]| (w.len() * 2) as u16;
    // The path buffer: the name Windows reads, a nul, the name it shows, a nul.
    let mut names: Vec<u16> = substitute.clone();
    names.push(0);
    names.extend(&print);
    names.push(0);
    let data_len = 8 + (names.len() * 2) as u16;
    let mut buffer: Vec<u8> = Vec::new();
    buffer.extend(IO_REPARSE_TAG_MOUNT_POINT.to_le_bytes());
    buffer.extend(data_len.to_le_bytes());
    buffer.extend(0u16.to_le_bytes());
    buffer.extend(0u16.to_le_bytes());
    buffer.extend(bytes(&substitute).to_le_bytes());
    buffer.extend((bytes(&substitute) + 2).to_le_bytes());
    buffer.extend(bytes(&print).to_le_bytes());
    for w in names {
        buffer.extend(w.to_le_bytes());
    }
    fs::create_dir(at).unwrap();
    let mut name: Vec<u16> = at.as_os_str().encode_wide().collect();
    name.push(0);
    // SAFETY: the name is nul-ended, the buffer is a whole mount-point record of the length it gives, and the handle
    // is closed before the function returns.
    unsafe {
        let handle = CreateFileW(name.as_ptr(), GENERIC_WRITE, 0, std::ptr::null_mut(), OPEN_EXISTING, FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT, 0);
        assert!(handle != INVALID_HANDLE_VALUE, "could not open {} to make a junction: {}", at.display(), std::io::Error::last_os_error());
        let mut returned = 0u32;
        let set = DeviceIoControl(handle, FSCTL_SET_REPARSE_POINT, buffer.as_ptr(), buffer.len() as u32, std::ptr::null_mut(), 0, &mut returned, std::ptr::null_mut());
        let error = std::io::Error::last_os_error();
        CloseHandle(handle);
        assert!(set != 0, "could not make a junction at {}: {error}", at.display());
    }
}

pub fn gate_dir(project: &Path) -> PathBuf {
    project.join(".cope").join("gate")
}

/// A running Gate, killed when dropped.
pub struct Running(pub Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A Gate that this test did not spawn itself (a relay started it, detached). When dropped, the process the
/// project's record of the address names is ended, however the test ended. Make it before the thing that starts the Gate.
pub struct Adopted(pub PathBuf);

impl Drop for Adopted {
    fn drop(&mut self) {
        let rec = fs::read_to_string(gate_dir(&self.0).join("address.json")).unwrap_or_default();
        if let Some(pid) = serde_json::from_str::<serde_json::Value>(&rec).ok().and_then(|v| v["pid"].as_u64()) {
            let _ = Command::new("taskkill").args(["/PID", &pid.to_string(), "/F", "/T"]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
        }
    }
}

/// Whether anything answers on `port`, given a moment for a process that is ending to let go of it.
pub fn port_answers(port: u16) -> bool {
    let end = Instant::now() + Duration::from_secs(5);
    loop {
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_err() {
            return false;
        }
        if Instant::now() >= end {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The Gate's program, set to run for a test: in the test's own project folder, so it holds no file of the build
/// open, and with the user's folder set to a temp one, so it writes nothing among the user's own things.
pub fn gate_command(project: &Path) -> Command {
    let home = project.join(".home");
    let _ = fs::create_dir_all(&home);
    let mut c = Command::new(GATE);
    c.current_dir(project).env("USERPROFILE", &home).env("HOME", &home);
    // Where the project's settings name no place for the machine's stored settings, the Gate's own variable does.
    c.env(cope_gate::machine::VARIABLE, made_up_machine_settings(project));
    c
}

pub fn spawn_serve(project: &Path) -> Child {
    gate_command(project).arg("serve").arg(project).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap()
}

/// Run a Gate that is expected to end by itself, and return (exit code, what it said on standard error). One that
/// has not ended within the wait is ended and the test fails: it must not hang with a Gate left running.
pub fn to_end(mut command: Command) -> (Option<i32>, String) {
    use std::io::Read;
    let mut child = Running(command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn().unwrap());
    let end = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(status) = child.0.try_wait().unwrap() {
            let mut said = String::new();
            let _ = child.0.stderr.take().unwrap().read_to_string(&mut said);
            return (status.code(), said);
        }
        assert!(Instant::now() < end, "the Gate was expected to end by itself and did not");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Wait for the record of the address to hold `port` and for the port to answer.
pub fn wait_up(project: &Path, port: u16) {
    let end = Instant::now() + Duration::from_secs(20);
    while Instant::now() < end {
        let rec = fs::read_to_string(gate_dir(project).join("address.json")).unwrap_or_default();
        if rec.contains(&format!("\"port\":{port}")) && std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("the Gate did not come up on {port}");
}

/// Read one whole HTTP reply from a held connection: (status code, body). Leaves the connection open.
pub fn read_reply(s: &mut std::net::TcpStream) -> (u16, String) {
    use std::io::Read;
    s.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
    let mut head = Vec::new();
    let mut b = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        assert_eq!(s.read(&mut b).unwrap(), 1, "the connection closed before a whole reply");
        head.push(b[0]);
    }
    let head = String::from_utf8_lossy(&head).to_string();
    let len = head.lines().find_map(|l| l.to_ascii_lowercase().strip_prefix("content-length:").and_then(|n| n.trim().parse::<usize>().ok())).unwrap_or(0);
    let mut body = vec![0u8; len];
    s.read_exact(&mut body).unwrap();
    (head.split_whitespace().nth(1).unwrap().parse().unwrap(), String::from_utf8_lossy(&body).to_string())
}

pub fn orc_secret_of(project: &Path) -> String {
    fs::read_to_string(gate_dir(project).join("orc-secret")).unwrap().trim().to_string()
}

/// Ask for a seat. Returns the status, the reply's body, and the held connection (kept open: that is the seat).
pub fn make_seat(port: u16, project: &Path, name: &str) -> (u16, serde_json::Value, std::net::TcpStream) {
    use std::io::Write;
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
    let body = serde_json::json!({ "name": name, "version": "0.0.0", "stamp": "test-stamp" }).to_string();
    write!(s, "POST /seat HTTP/1.1\r\nHost: 127.0.0.1\r\nAuthorization: Bearer {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", orc_secret_of(project), body.len()).unwrap();
    let (code, text) = read_reply(&mut s);
    (code, serde_json::from_str(&text).unwrap_or(serde_json::Value::Null), s)
}

/// Run `serve` to its end and return (exit code, what it said on standard error).
pub fn serve_to_end(project: &Path) -> (Option<i32>, String) {
    let mut c = gate_command(project);
    c.arg("serve").arg(project);
    to_end(c)
}

/// Send raw bytes to the Gate's listener and return the status of its reply, or None if it gave none.
pub fn raw(port: u16, request: &[u8]) -> Option<u16> {
    use std::io::{Read, Write};
    let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).ok()?;
    s.set_read_timeout(Some(Duration::from_secs(10))).ok()?;
    s.write_all(request).ok()?;
    let mut head = [0u8; 12];
    s.read_exact(&mut head).ok()?;
    String::from_utf8_lossy(&head).split_whitespace().nth(1)?.parse().ok()
}

/// A Gate started as the agent host starts it (`cope-gate orc <folder>`), with its standard input and output
/// held by the test. It is killed when dropped.
pub struct Seated {
    child: Running,
    stdin: Option<std::process::ChildStdin>,
    lines: std::sync::mpsc::Receiver<String>,
    asked: u64,
}

/// Start the Gate in `folder` with the user's folder at `home`, which must be outside `folder`: nothing of the
/// test's own is then put in the folder the Gate is started in.
///
/// The Gate is shut off from the real PATH: its PATH is one folder under `home` that is not made, so a program it
/// runs by a bare name is not one of the machine the test runs on.
pub fn seat_in(folder: &Path, home: &Path) -> Seated {
    use std::io::BufRead;
    let mut child = Running(seat_command(folder, home).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap());
    let (stdin, stdout) = (child.0.stdin.take(), child.0.stdout.take().unwrap());
    let (send, lines) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in std::io::BufReader::new(stdout).lines().map_while(Result::ok) {
            if send.send(line).is_err() {
                break;
            }
        }
    });
    Seated { child, stdin, lines, asked: 0 }
}

/// The command `seat_in` starts the Gate with, before its input and output are taken.
pub fn seat_command(folder: &Path, home: &Path) -> Command {
    fs::create_dir_all(home).unwrap();
    let no_programs = home.join("no programs on this path");
    let mut c = Command::new(GATE);
    c.arg("orc").arg(folder).current_dir(home).env("USERPROFILE", home).env("HOME", home).env("PATH", &no_programs);
    c.env(cope_gate::machine::VARIABLE, made_up_machine_settings(home));
    c
}

impl Seated {
    /// Call one tool and return (what the Gate said, whether it was a refusal).
    pub fn call(&mut self, tool: &str, args: serde_json::Value) -> (serde_json::Value, bool) {
        use std::io::Write;
        self.asked += 1;
        let stdin = self.stdin.as_mut().unwrap();
        writeln!(stdin, "{}", serde_json::json!({ "jsonrpc": "2.0", "id": self.asked, "method": "tools/call", "params": { "name": tool, "arguments": args } })).unwrap();
        stdin.flush().unwrap();
        let line = self.lines.recv_timeout(Duration::from_secs(30)).expect("the Gate answered the call");
        let reply: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(reply["id"], self.asked, "{reply}");
        let said = serde_json::from_str(reply["result"]["content"][0]["text"].as_str().unwrap_or_else(|| panic!("the reply holds text: {reply}"))).unwrap();
        (said, reply["result"]["isError"] == true)
    }

    /// The Gate's list of tools, as it gives it to the agent host.
    pub fn tools(&mut self) -> Vec<serde_json::Value> {
        use std::io::Write;
        self.asked += 1;
        let stdin = self.stdin.as_mut().unwrap();
        writeln!(stdin, "{}", serde_json::json!({ "jsonrpc": "2.0", "id": self.asked, "method": "tools/list" })).unwrap();
        stdin.flush().unwrap();
        let line = self.lines.recv_timeout(Duration::from_secs(30)).expect("the Gate gave its list of tools");
        let reply: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(reply["id"], self.asked, "{reply}");
        reply["result"]["tools"].as_array().unwrap_or_else(|| panic!("the reply holds a list of tools: {reply}")).clone()
    }

    /// Close the Gate's standard input, as the agent host does when the session closes, and wait for it to end.
    pub fn end(mut self) {
        drop(self.stdin.take());
        let end = Instant::now() + Duration::from_secs(20);
        while self.child.0.try_wait().unwrap().is_none() {
            assert!(Instant::now() < end, "the Gate was expected to end when its standard input closed and did not");
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}
