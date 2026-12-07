use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, VecDeque};
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static READ_BYTES: AtomicU64 = AtomicU64::new(0);
static READ_LARGEST: AtomicU64 = AtomicU64::new(0);

/// For tests: how many bytes the Ledger has read from parts and side files since the count was last reset, in this process.
pub fn bytes_read() -> u64 {
    READ_BYTES.load(Ordering::SeqCst)
}

/// For tests: the largest amount read from a part or side file in one go since the count was last reset.
pub fn largest_read() -> u64 {
    READ_LARGEST.load(Ordering::SeqCst)
}

/// For tests: start the count of bytes read, and of the largest read, again from nothing.
pub fn reset_read_count() {
    READ_BYTES.store(0, Ordering::SeqCst);
    READ_LARGEST.store(0, Ordering::SeqCst);
}

fn note_read(n: u64) {
    READ_BYTES.fetch_add(n, Ordering::SeqCst);
    READ_LARGEST.fetch_max(n, Ordering::SeqCst);
}

/// A reader that counts what is read from it.
struct Counted<R>(R);

impl<R: Read> Read for Counted<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.0.read(buf)?;
        note_read(n as u64);
        Ok(n)
    }
}

impl<R: Seek> Seek for Counted<R> {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.0.seek(pos)
    }
}

/// How much is asked of a file at a time when it is read as a stream.
const STREAM_BUFFER: usize = 64 * 1024;

/// A file read as a stream, counted. None where it is not there.
fn stream(path: &Path) -> io::Result<Option<BufReader<Counted<File>>>> {
    match File::open(path) {
        Ok(f) => Ok(Some(BufReader::with_capacity(STREAM_BUFFER, Counted(f)))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// The name of the log's first part, and so of the whole log while it has not rolled, in the Gate's folder.
pub const FILE: &str = "ledger.jsonl";

/// A step of a roll where a test can have the Ledger stop, as a stop of the whole Gate would. Only a test sets one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RollStop {
    /// The old part has reached the size and the new part's file is not yet made.
    BeforeNewPart,
    /// The new part's file is made and empty.
    AfterNewPart,
    /// Half of the seal is written, with no end of line.
    TornSeal,
    /// The seal is whole and the entry that was being added is not yet written.
    AfterSeal,
    /// The seal is whole in the part and the index has not yet been brought up to it.
    BeforeSealIndexed,
    /// The seal is whole in the part and half of its line is in the index, with no end of line.
    TornSealIndexed,
}

/// The folder, in the Gate's folder, that holds the side files of large texts, each named by its SHA-256 fingerprint.
pub const TEXT_DIR: &str = "texts";

/// A text inside an entry that is longer than this many bytes as written is kept in a side file (spec 08, R4). A
/// fixed size, not a setting.
pub const TEXT_LIMIT: usize = 8192;

/// The name of the index's file, beside the parts in the Gate's folder.
pub const INDEX_FILE: &str = "ledger.index";

/// What this build writes when it makes a record, so that a record it did not make can be told from one it did, and
/// not by the index, which may have been deleted. A record with this file, or with more than one part, is this
/// build's own; a record in the one old file with neither is an older Gate's (spec 08, R9).
pub const MADE_FILE: &str = "ledger.made";

/// One entry of the index: which entry, and where in the parts its line is. The index holds no short line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexEntry {
    pub n: u64,
    pub when: u64,
    pub session: String,
    pub kind: String,
    /// Which part the entry's line is in, counted from 1.
    pub part: u64,
    /// Where the line starts in its part, in bytes.
    pub pos: u64,
    /// How long the line is, its end of line included.
    pub len: u64,
    /// The entry's link in the chain. The last entry of the index gives how far the index reaches.
    pub link: String,
}

impl IndexEntry {
    fn to_line(&self) -> String {
        json!({ "n": self.n, "when": self.when, "session": self.session, "kind": self.kind, "part": self.part, "pos": self.pos, "len": self.len, "link": self.link }).to_string() + "\n"
    }

    fn from_line(line: &[u8]) -> Option<IndexEntry> {
        let v: Value = serde_json::from_slice(line).ok()?;
        Some(IndexEntry {
            n: v["n"].as_u64()?, when: v["when"].as_u64()?, session: v["session"].as_str()?.to_string(), kind: v["kind"].as_str()?.to_string(),
            part: v["part"].as_u64()?, pos: v["pos"].as_u64()?, len: v["len"].as_u64()?, link: v["link"].as_str()?.to_string(),
        })
    }

    /// The index entry of a line of a part, from the line as it is written.
    fn of_line(line: &[u8], part: u64, pos: u64) -> Option<IndexEntry> {
        let v: Value = serde_json::from_slice(line).ok()?;
        let e = &v["e"];
        Some(IndexEntry {
            n: e["n"].as_u64()?, when: e["when"].as_u64().unwrap_or(0), session: e["session"].as_str().unwrap_or("").to_string(),
            kind: e["kind"].as_str().unwrap_or("").to_string(), part, pos, len: line.len() as u64, link: v["chain"].as_str()?.to_string(),
        })
    }
}

/// What the Ledger did with the index when it was opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexState {
    /// It reached the last entry of the record.
    Whole,
    /// It was behind the record and was indexed again from where it reached, for this many entries.
    CaughtUp(u64),
    /// It was missing, could not be read or did not agree with the record, and was made again from the parts.
    Rebuilt,
    /// It could not be kept. The record is as it was, and the index is made again at the next open.
    Unkept,
}

/// The index as it is in the Gate's folder: its whole entries, in order. A torn last line is not one.
pub fn read_index(dir: &Path) -> Vec<IndexEntry> {
    let mut out = Vec::new();
    let Ok(Some(mut r)) = stream(&dir.join(INDEX_FILE)) else { return out };
    let mut line = Vec::new();
    loop {
        line.clear();
        if !matches!(r.read_until(b'\n', &mut line), Ok(n) if n > 0) || !line.ends_with(b"\n") {
            break;
        }
        match IndexEntry::from_line(&line) {
            Some(e) => out.push(e),
            None => break,
        }
    }
    out
}

/// 12.1: one log, added to at the end and never changed.
pub struct Ledger {
    file: File,
    pub number: u64,
    chain: String,
    pub dir: PathBuf,
    /// 12.8: set when a broken last entry was dropped at the start.
    pub dropped: bool,
    /// How long the open part is after its last whole entry.
    len: u64,
    /// Which part is the open one, counted from 1. Part 1 is the file `FILE`; part k is `ledger.k.jsonl`.
    part: u64,
    /// A part is closed once it reaches this many bytes (spec 08, R1).
    part_size: u64,
    /// The last entry of the open part is a seal, so the part is not closed on it.
    last_is_seal: bool,
    /// Set when an entry could not be written whole and could not be taken back out. Nothing more is added
    /// after that, since anything added would sit on a broken chain.
    failed: bool,
    /// A stand-in for a stop during a roll. None unless a test sets it, and then the roll does as it always does.
    stop: Option<RollStop>,
    /// The index's file, open to be added to. None where the index could not be kept.
    index: Option<File>,
    /// What was done with the index at the start.
    pub index_state: IndexState,
    /// What the Ledger holds of the record in memory (spec 08, R6).
    mem: Memory,
}

/// How many of the newest entries have their short line held.
pub const SHORT_LINES_HELD: usize = 300;

/// The brief of an entry, as a list shows it: what the page shows of it. The word for a report that is not yet
/// screened depends on entries that come after, so it is not made here and stays with the page.
pub fn short_line(e: &Value) -> String {
    use crate::names::kinds;
    let b = &e["body"];
    match e["kind"].as_str().unwrap_or("") {
        kinds::CALL => format!("{} {}", b["tool"].as_str().unwrap_or(""), b["args"].to_string().chars().take(140).collect::<String>()),
        kinds::REFUSAL => format!("{}: {}", b["rule"].as_str().unwrap_or(""), b["why"].as_str().unwrap_or("")),
        kinds::END => b["cause"].as_str().unwrap_or("").to_string(),
        kinds::EVENT_FOR_THE_ORC => b["why"].as_str().unwrap_or("").to_string(),
        _ => b.to_string().chars().take(160).collect(),
    }
}

/// The short line of one entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShortLine {
    pub n: u64,
    pub brief: String,
}

/// Which entries of the record a query asks for: those of the kinds given (any kind where none is given), of the
/// session given, with the number given, and then only the newest few of those.
#[derive(Clone, Debug, Default)]
pub struct Query {
    kinds: Vec<String>,
    session: Option<String>,
    n: Option<u64>,
    newest: Option<usize>,
}

impl Query {
    /// Every entry.
    pub fn all() -> Query {
        Query::default()
    }
    /// Of this kind. Asked again, of this kind too.
    pub fn kind(mut self, kind: &str) -> Query {
        self.kinds.push(kind.to_string());
        self
    }
    /// Of any of these kinds.
    pub fn kinds(mut self, kinds: &[&str]) -> Query {
        self.kinds.extend(kinds.iter().map(|k| k.to_string()));
        self
    }
    pub fn session(mut self, session: &str) -> Query {
        self.session = Some(session.to_string());
        self
    }
    pub fn number(mut self, n: u64) -> Query {
        self.n = Some(n);
        self
    }
    /// Only the newest `k` of the entries that fit the rest.
    pub fn newest(mut self, k: usize) -> Query {
        self.newest = Some(k);
        self
    }
    fn fits(&self, e: &IndexEntry) -> bool {
        (self.kinds.is_empty() || self.kinds.contains(&e.kind)) && self.session.as_ref().is_none_or(|s| *s == e.session) && self.n.is_none_or(|n| n == e.n)
    }
}

/// Which call a result or a refusal ends, found as `all_calls` finds it, one entry at a time.
#[derive(Default)]
struct Pairing {
    /// The calls not yet ended, by number, with the session that made them.
    open: HashMap<u64, String>,
    /// The last call each session made, that is not yet ended.
    latest: HashMap<String, u64>,
}

impl Pairing {
    /// Take in the next entry. Some is the number of the call it ends.
    fn see(&mut self, e: &Value) -> Option<u64> {
        let session = e["session"].as_str().unwrap_or("");
        match e["kind"].as_str().unwrap_or("") {
            crate::names::kinds::CALL => {
                let n = e["n"].as_u64().unwrap_or(0);
                self.open.insert(n, session.to_string());
                self.latest.insert(session.to_string(), n);
                None
            }
            crate::names::kinds::RESULT | crate::names::kinds::REFUSAL => {
                let at = match e["body"]["of"].as_u64() {
                    Some(of) => Some(of),
                    None => self.latest.get(session).copied(),
                };
                let call = at.filter(|n| self.open.get(n).is_some_and(|s| s == session))?;
                self.open.remove(&call);
                if self.latest.get(session) == Some(&call) {
                    self.latest.remove(session);
                }
                Some(call)
            }
            _ => None,
        }
    }
}

/// What the Ledger holds of the record: the index, with the small fields of each entry, and the short lines of the
/// newest entries. Nothing of the texts.
#[derive(Default)]
struct Memory {
    /// One per entry, in order: where its line is, and the body of its index view.
    held: Vec<(IndexEntry, Value)>,
    /// What the index takes, in bytes, as worked out when each entry was taken in.
    bytes: u64,
    pairing: Pairing,
    /// The short lines of the newest entries, oldest first.
    short: VecDeque<ShortLine>,
}

impl Memory {
    /// Take in an entry: where its line is, and the small fields of it.
    fn take_in(&mut self, entry: &Value, at: IndexEntry) {
        let of = self.pairing.see(entry);
        let body = index_view(entry, of)["body"].take();
        self.bytes += (std::mem::size_of::<(IndexEntry, Value)>() + at.session.len() + at.kind.len() + at.link.len() + body.to_string().len()) as u64;
        self.held.push((at, body));
    }

    fn keep_short(&mut self, line: ShortLine) {
        self.short.push_back(line);
        while self.short.len() > SHORT_LINES_HELD {
            self.short.pop_front();
        }
    }

    fn view(&self, i: usize) -> Value {
        let (e, body) = &self.held[i];
        json!({ "n": e.n, "when": e.when, "session": e.session, "kind": e.kind, "body": body })
    }

    /// The places in `held` of the entries that fit the query, in order.
    fn find(&self, q: &Query) -> Vec<usize> {
        let mut at: Vec<usize> = match q.n {
            Some(n) if n >= 1 => (n as usize - 1..n as usize).filter(|i| self.held.get(*i).is_some_and(|(e, _)| q.fits(e))).collect(),
            Some(_) => Vec::new(),
            None => (0..self.held.len()).filter(|i| q.fits(&self.held[*i].0)).collect(),
        };
        if let Some(k) = q.newest {
            at = at.split_off(at.len().saturating_sub(k));
        }
        at
    }
}

fn link(prev: &str, entry: &str) -> String {
    let mut h = Sha256::new();
    h.update(prev.as_bytes());
    h.update(entry.as_bytes());
    crate::secret::hex(&h.finalize())
}

/// The bytes of a log. A log that is not there is empty. One that is there and cannot be read is an error:
/// it is never taken for an empty one, since the next entry would then be numbered from the start again.
fn bytes(path: &Path) -> io::Result<Vec<u8>> {
    let mut all = Vec::new();
    match File::open(path) {
        Ok(f) => Counted(f).read_to_end(&mut all).map(|_| all),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

/// An entry as it was written, taken from its line. A line is the chain's link and then the entry, and nothing
/// else. Nothing where the line is not laid out so.
fn as_written(line: &[u8]) -> Option<&str> {
    let text = std::str::from_utf8(line).ok()?.strip_suffix('\n')?;
    let (_, rest) = text.strip_prefix("{\"chain\":\"")?.split_once("\",\"e\":")?;
    rest.strip_suffix('}')
}

/// The key of the object that stands in an entry for a text kept in a side file, with the fingerprint as its value.
const SIDE_KEY: &str = "side_file";
/// The key of that object that holds the text's length in bytes.
const SIDE_LENGTH_KEY: &str = "length";

/// The file a side file is kept in, in the Gate's folder.
pub fn side_file_path(dir: &Path, fingerprint: &str) -> PathBuf {
    dir.join(TEXT_DIR).join(fingerprint)
}

/// The side file a value stands for, where it is the object that stands in for a text: the fingerprint and the length.
fn side_pointer(v: &Value) -> Option<(&str, u64)> {
    let o = v.as_object().filter(|o| o.len() == 2)?;
    Some((o.get(SIDE_KEY)?.as_str()?, o.get(SIDE_LENGTH_KEY)?.as_u64()?))
}

/// Keep a text in its side file, once, written and synced under its fingerprint. Where it is there already, it stays.
fn keep_text(dir: &Path, text: &str) -> io::Result<String> {
    let hash = crate::secret::hex(&Sha256::digest(text.as_bytes()));
    let at = side_file_path(dir, &hash);
    if fs::metadata(&at).map(|m| m.len() == text.len() as u64).unwrap_or(false) {
        return Ok(hash);
    }
    fs::create_dir_all(dir.join(TEXT_DIR))?;
    // Written whole under another name and then named by its fingerprint, so that a stop never leaves half of a text there.
    let tmp = dir.join(TEXT_DIR).join(format!("{hash}.tmp"));
    let mut f = File::create(&tmp)?;
    f.write_all(text.as_bytes())?;
    f.sync_all()?;
    drop(f);
    fs::rename(&tmp, &at)?;
    Ok(hash)
}

/// Every text inside the value that is over `TEXT_LIMIT` bytes as written is kept in a side file and, in its place,
/// the value holds the fingerprint and the length. The rest of the value stays as it is.
fn lift_texts(dir: &Path, v: &mut Value) -> io::Result<()> {
    match v {
        Value::String(s) if Value::String(s.clone()).to_string().len() > TEXT_LIMIT => {
            let hash = keep_text(dir, s)?;
            *v = json!({ SIDE_KEY: hash, SIDE_LENGTH_KEY: s.len() });
        }
        Value::Array(a) => a.iter_mut().try_for_each(|x| lift_texts(dir, x))?,
        Value::Object(o) => o.values_mut().try_for_each(|x| lift_texts(dir, x))?,
        _ => {}
    }
    Ok(())
}

/// A side file's text, read whole and counted. None where it is not there, cannot be read or is not the text it is named for.
fn side_text(dir: &Path, hash: &str, len: u64) -> Option<String> {
    let mut bytes = Vec::new();
    Counted(File::open(side_file_path(dir, hash)).ok()?).read_to_end(&mut bytes).ok()?;
    (bytes.len() as u64 == len).then(|| String::from_utf8(bytes).ok()).flatten()
}

/// The texts put back in place of what stands for them. Where a side file is missing, the value stays as it is.
fn restore_texts(dir: &Path, v: &mut Value) {
    if let Some(text) = side_pointer(v).and_then(|(hash, len)| side_text(dir, hash, len)) {
        *v = Value::String(text);
        return;
    }
    match v {
        Value::Array(a) => a.iter_mut().for_each(|x| restore_texts(dir, x)),
        Value::Object(o) => o.values_mut().for_each(|x| restore_texts(dir, x)),
        _ => {}
    }
}

// carries out: ledger:chain-is-over-what-was-written
/// A line of a part, checked as the entry numbered `n + 1` that follows the link `chain`. Some is the line read,
/// where it is whole and is that entry. A line is read as bytes, so one cut off inside a character is a broken
/// last entry (12.8) and not an unreadable log.
///
/// A link is checked against the entry as it was written, byte for byte, and not against the entry read and
/// written out again. The two can differ: a number with a fraction does not always read back as the same number.
fn check_line(line: &[u8], n: u64, chain: &str) -> Option<Value> {
    if !line.ends_with(b"\n") {
        return None;
    }
    let v: Value = serde_json::from_slice(line).ok()?;
    let e = as_written(line).map(String::from).unwrap_or_else(|| v["e"].to_string());
    (v["e"]["n"].as_u64() == Some(n + 1) && v["chain"].as_str() == Some(link(chain, &e).as_str())).then_some(v)
}

/// Walk the chain over a part read as a stream, one line at a time, for a part that carries on from the entry
/// numbered `n` whose link is `chain`. Ok is the number of the last entry, its link and how many bytes are whole
/// entries; Err is the number of the first that is wrong. The outer error is that the part could not be read.
fn walk_file(path: &Path, n: u64, chain: &str) -> io::Result<Result<(u64, String, u64), u64>> {
    let (mut n, mut chain, mut good) = (n, chain.to_string(), 0u64);
    let Some(mut r) = stream(path)? else { return Ok(Ok((n, chain, 0))) };
    let mut line = Vec::new();
    loop {
        line.clear();
        if r.read_until(b'\n', &mut line)? == 0 {
            return Ok(Ok((n, chain, good)));
        }
        let Some(v) = check_line(&line, n, &chain) else { return Ok(Err(n + 1)) };
        chain = v["chain"].as_str().unwrap().to_string();
        n += 1;
        good += line.len() as u64;
    }
}

/// 12.7: walk the chain. Ok is how many whole entries there are; Err names the first that is wrong, or is 0
/// where the log is there and cannot be read at all.
pub fn verify(path: &Path) -> Result<(u64, String, u64), u64> {
    match walk_file(path, 0, "") {
        Ok(r) => r,
        Err(_) => Err(0),
    }
}

/// Every whole entry of a log, in order.
pub fn read_all(path: &Path) -> Vec<Value> {
    let dir = path.parent().unwrap_or(Path::new("."));
    bytes(path).unwrap_or_default().split(|b| *b == b'\n').filter_map(|l| serde_json::from_slice::<Value>(l).ok()).map(|v| whole(dir, &v["e"])).collect()
}

/// An entry with the texts that were kept in side files put back.
fn whole(dir: &Path, e: &Value) -> Value {
    let mut e = e.clone();
    restore_texts(dir, &mut e["body"]);
    e
}

/// One call a session made, and what came of it.
pub struct Carried {
    pub session: String,
    /// The number of the call's own entry.
    pub n: u64,
    pub when: u64,
    pub tool: String,
    pub args: Value,
    /// The result entry's body, where the call was carried out or failed in the carrying out.
    pub result: Option<Value>,
    pub refused: bool,
    /// When the result or the refusal was written.
    pub ended: Option<u64>,
    /// The number of the result's or the refusal's own entry.
    pub ended_by: Option<u64>,
}

impl Carried {
    /// Carried out, and nothing went wrong in the carrying out.
    pub fn done(&self) -> bool {
        self.result.as_ref().is_some_and(|r| r["failed"].is_null())
    }
}

/// Every call in a log, each with its result or its refusal. This is the one place the two are paired.
///
/// A result names its call by the call's number (`of`). Entries written before that was so are paired the old
/// way: a result belongs to the last call its session made.
pub fn all_calls(entries: &[Value]) -> Vec<Carried> {
    let mut out: Vec<Carried> = Vec::new();
    let mut by_n: HashMap<u64, usize> = HashMap::new();
    let mut latest: HashMap<String, usize> = HashMap::new();
    for e in entries {
        let session = e["session"].as_str().unwrap_or("");
        let kind = e["kind"].as_str().unwrap_or("");
        match kind {
            crate::names::kinds::CALL => {
                let n = e["n"].as_u64().unwrap_or(0);
                out.push(Carried {
                    session: session.to_string(), n, when: e["when"].as_u64().unwrap_or(0),
                    tool: e["body"]["tool"].as_str().unwrap_or("").to_string(), args: e["body"]["args"].clone(),
                    result: None, refused: false, ended: None, ended_by: None,
                });
                by_n.insert(n, out.len() - 1);
                latest.insert(session.to_string(), out.len() - 1);
            }
            crate::names::kinds::RESULT | crate::names::kinds::REFUSAL => {
                let at = match e["body"]["of"].as_u64() {
                    Some(of) => by_n.get(&of).copied(),
                    None => latest.remove(session),
                };
                if let Some(c) = at.map(|i| &mut out[i]).filter(|c| c.session == session && c.ended.is_none()) {
                    if kind == crate::names::kinds::RESULT {
                        c.result = Some(e["body"].clone());
                    } else {
                        c.refused = true;
                    }
                    c.ended = Some(e["when"].as_u64().unwrap_or(0));
                    c.ended_by = e["n"].as_u64();
                }
            }
            _ => {}
        }
    }
    out
}

/// The fields of an entry that readers filter on, as the index holds them (spec 08, R5): the entry's number, time,
/// session and kind, and a body with only those fields, at the key paths the entry has them. `of` is the number of
/// the call a result or a refusal answers, where the pairing has found one for it.
pub fn index_view(entry: &Value, of: Option<u64>) -> Value {
    use crate::names::kinds as k;
    let b = &entry["body"];
    let mut out = serde_json::Map::new();
    let mut keep = |path: &[&str]| {
        let mut from = b;
        for key in path {
            match from.get(*key) {
                Some(x) => from = x,
                None => return,
            }
        }
        let mut to = &mut out;
        for key in &path[..path.len() - 1] {
            to = to.entry(key.to_string()).or_insert_with(|| json!({})).as_object_mut().unwrap();
        }
        to.insert(path[path.len() - 1].to_string(), from.clone());
    };
    match entry["kind"].as_str().unwrap_or("") {
        k::CALL => {
            keep(&["tool"]);
            if b["tool"] == "run" {
                keep(&["args", "program"]);
                keep(&["args", "args"]);
            }
        }
        k::RESULT | k::REFUSAL => {}
        k::HANDLED => keep(&["event"]),
        k::PLAN_PROPOSED => {
            keep(&["plan"]);
            keep(&["from"]);
        }
        k::TASK => {
            for f in ["root"] {
                keep(&[f]);
            }
            keep(&["role", "name"]);
            for f in ["program_tools", crate::research::LIMIT_HOLDS, crate::research::TAKEN_UP_AT_STOP, crate::names::SCREENS] {
                keep(&[f]);
            }
        }
        k::END => {
            keep(&["cause"]);
            keep(&["ending"]);
        }
        k::LANDING_FINISHED => {
            keep(&["landed"]);
            keep(&["ticket"]);
            keep(&["commit"]);
        }
        k::EVENT_FOR_THE_ORC => {
            keep(&["why"]);
            keep(&["more"]);
        }
        k::MAP_BROUGHT_IN => {
            keep(&["original"]);
            keep(&["folder"]);
            keep(&["on"]);
        }
        k::TOKEN => {
            for (key, value) in b.as_object().into_iter().flatten().filter(|(key, _)| *key != "details") {
                out.insert(key.clone(), value.clone());
            }
        }
        _ => {}
    }
    match entry["kind"].as_str().unwrap_or("") {
        k::TASK => {
            let writes = b["write_set"].as_array().is_some_and(|w| !w.is_empty());
            out.insert("writes".into(), json!(writes));
        }
        k::RESULT => {
            for f in ["exit_code", "failed", "ending"] {
                if let Some(x) = b.get(f) {
                    out.insert(f.into(), x.clone());
                }
            }
            out.insert("has_output".into(), json!(b["output"].is_string()));
        }
        _ => {}
    }
    if matches!(entry["kind"].as_str(), Some(k::RESULT | k::REFUSAL)) {
        if let Some(of) = b["of"].as_u64().or(of) {
            out.insert("of".into(), json!(of));
        }
    }
    json!({ "n": entry["n"], "when": entry["when"], "session": entry["session"], "kind": entry["kind"], "body": out })
}

/// The index view of every entry given, in order, with each result and refusal paired to its call as `all_calls` pairs them.
pub fn index_views(entries: &[Value]) -> Vec<Value> {
    let paired: HashMap<u64, u64> = all_calls(entries).iter().filter_map(|c| c.ended_by.map(|r| (r, c.n))).collect();
    entries.iter().map(|e| index_view(e, e["n"].as_u64().and_then(|n| paired.get(&n).copied()))).collect()
}

/// The calls one session made.
pub fn calls(entries: &[Value], session: &str) -> Vec<Carried> {
    all_calls(entries).into_iter().filter(|c| c.session == session).collect()
}

/// The file of part `k`.
fn part_path(dir: &Path, k: u64) -> PathBuf {
    if k <= 1 { dir.join(FILE) } else { dir.join(format!("ledger.{k}.jsonl")) }
}

/// The number of a part from its file's name, or None for a file that is not a part.
fn part_number(name: &str) -> Option<u64> {
    if name == FILE {
        return Some(1);
    }
    let k: u64 = name.strip_prefix("ledger.")?.strip_suffix(".jsonl")?.parse().ok()?;
    (k >= 2 && name == format!("ledger.{k}.jsonl")).then_some(k)
}

/// The files of the record's parts in the Gate's folder, in order. A record with no file yet has none.
pub fn part_files(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<(u64, PathBuf)> = fs::read_dir(dir)
        .map(|d| d.flatten().filter_map(|f| part_number(f.file_name().to_str()?).map(|k| (k, f.path()))).collect())
        .unwrap_or_default();
    found.sort();
    found.into_iter().map(|(_, p)| p).collect()
}

/// Every whole entry of every part, in order.
pub fn read_parts(dir: &Path) -> Vec<Value> {
    part_files(dir).iter().flat_map(|p| read_all(p)).collect()
}

/// The fingerprint of a file, worked out as it is read in a stream.
fn sha_of_file(path: &Path) -> io::Result<String> {
    let mut r = stream(path)?.ok_or_else(|| io::Error::from(io::ErrorKind::NotFound))?;
    let mut h = Sha256::new();
    loop {
        let got = r.fill_buf()?;
        if got.is_empty() {
            return Ok(crate::secret::hex(&h.finalize()));
        }
        h.update(got);
        let n = got.len();
        r.consume(n);
    }
}

/// What the audit of the record found wrong, and where.
#[derive(Debug, PartialEq, Eq)]
pub enum Fault {
    /// A part is there and cannot be read.
    Unreadable(String),
    /// The entry with this number is wrong: its link, its number or its layout.
    Entry(u64),
    /// The seal at entry `entry` does not match the part it names, `part`, by its fingerprint, last number or last link.
    Seal { entry: u64, part: String },
    /// The entry with this number names a side file, `file` (a text's fingerprint, or an output file's pointer),
    /// that is missing or is not what the entry says it is.
    SideFile { entry: u64, file: String },
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fault::Unreadable(p) => write!(f, "the log is there and cannot be read ({p})"),
            Fault::Entry(n) => write!(f, "entry {n} is wrong"),
            Fault::Seal { entry, part } => write!(f, "the seal at entry {entry} does not match {part}"),
            Fault::SideFile { entry, file } => write!(f, "entry {entry} names {file}, which is missing or is not what the entry says"),
        }
    }
}

/// The first entry of a part, read as far as its first line.
fn first_entry(path: &Path) -> io::Result<Option<Value>> {
    let Some(mut r) = stream(path)? else { return Ok(None) };
    let mut line = Vec::new();
    r.read_until(b'\n', &mut line)?;
    Ok(serde_json::from_slice::<Value>(&line).ok().map(|v| v["e"].clone()))
}

/// Where a value names a file the entry depends on: a text's side file (its fingerprint and length), or a command's
/// output file (its pointer under `output/` and the hash it gives). Each is `(file as named, path, fingerprint, length)`.
fn named_files(dir: &Path, v: &Value, out: &mut Vec<(String, PathBuf, String, Option<u64>)>) {
    if let Some((hash, len)) = side_pointer(v) {
        out.push((hash.to_string(), side_file_path(dir, hash), hash.to_string(), Some(len)));
        return;
    }
    match v {
        Value::Object(o) => {
            if let (Some(pointer), Some(hash)) = (o.get("output").and_then(Value::as_str), o.get("hash").and_then(Value::as_str)) {
                if pointer.starts_with("output/") && !pointer.contains("..") && !pointer.contains('\\') {
                    out.push((pointer.to_string(), dir.join(pointer), hash.to_string(), None));
                }
            }
            o.values().for_each(|x| named_files(dir, x, out));
        }
        Value::Array(a) => a.iter().for_each(|x| named_files(dir, x, out)),
        _ => {}
    }
}

/// Whether a file is there and is what it is named for: its fingerprint, and its length where the entry gives one.
fn file_is_sound(path: &Path, fingerprint: &str, len: Option<u64>) -> bool {
    len.is_none_or(|l| fs::metadata(path).map(|m| m.len() == l).unwrap_or(false)) && sha_of_file(path).is_ok_and(|h| h == fingerprint)
}

/// The first side file, in the order of the entries of one part, that an entry names and that is missing or is not
/// what the entry says. The part is read as a stream.
fn first_wrong_side_file(dir: &Path, part: &Path) -> io::Result<Option<Fault>> {
    let Some(mut r) = stream(part)? else { return Ok(None) };
    let mut line = Vec::new();
    loop {
        line.clear();
        if r.read_until(b'\n', &mut line)? == 0 {
            return Ok(None);
        }
        let Ok(v) = serde_json::from_slice::<Value>(&line) else { continue };
        let mut named = Vec::new();
        named_files(dir, &v["e"]["body"], &mut named);
        if let Some((file, ..)) = named.into_iter().find(|(_, path, hash, len)| !file_is_sound(path, hash, *len)) {
            return Ok(Some(Fault::SideFile { entry: v["e"]["n"].as_u64().unwrap_or(0), file }));
        }
    }
}

// carries out: ledger:chain-is-over-what-was-written
/// The audit of the Gate's folder (spec 08, R2): every part in order, each link, and each seal against the
/// fingerprint, last number and last link of the part it names. Ok is how many entries and how many parts. Err
/// names the first that is wrong. A seal is checked against its part's fingerprint before the part's own entries
/// are walked, so that a changed byte in a closed part is named at the seal that covers it. Each part is read as a
/// stream, never whole. Once a part's links and seal are right, every side file its entries name is checked against
/// the fingerprint the entry gives (R8): text side files and output files. A missing one is wrong; one no entry
/// names is not looked at.
pub fn audit(dir: &Path) -> Result<(u64, usize), Fault> {
    let parts = part_files(dir);
    let name = |p: &PathBuf| p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string();
    let (mut n, mut chain) = (0u64, String::new());
    for (i, path) in parts.iter().enumerate() {
        let unreadable = |p: &PathBuf| Fault::Unreadable(name(p));
        if i > 0 && first_entry(path).map_err(|_| unreadable(path))?.is_none_or(|e| e["kind"] != crate::names::kinds::SEAL) {
            return Err(Fault::Entry(n + 1));
        }
        let seal = match parts.get(i + 1) {
            Some(p) => first_entry(p).map_err(|_| unreadable(p))?.filter(|e| e["kind"] == crate::names::kinds::SEAL),
            None => None,
        };
        let wrong = |seal: &Value| Fault::Seal { entry: seal["n"].as_u64().unwrap_or(0), part: name(path) };
        if let Some(seal) = &seal {
            if seal["body"]["part"] != name(path).as_str() || seal["body"]["sha256"] != sha_of_file(path).map_err(|_| unreadable(path))?.as_str() {
                return Err(wrong(seal));
            }
        }
        let (m, link, _) = walk_file(path, n, &chain).map_err(|_| unreadable(path))?.map_err(Fault::Entry)?;
        n = m;
        chain = link;
        if let Some(seal) = &seal {
            if seal["body"]["last_n"] != n || seal["body"]["last_link"] != chain.as_str() {
                return Err(wrong(seal));
            }
        }
        if let Some(wrong) = first_wrong_side_file(dir, path).map_err(|_| unreadable(path))? {
            return Err(wrong);
        }
    }
    Ok((n, parts.len()))
}

/// What the index's file holds: its last whole entry, how many bytes are whole entries, and how many there are.
/// None where it cannot be read: a line that is not an entry, or numbers that do not run on from 1. A torn last
/// line is not whole and is not counted, and is no fault.
fn scan_index(path: &Path) -> Option<(Option<IndexEntry>, u64, u64)> {
    let mut r = stream(path).ok()?;
    let (mut last, mut good, mut count) = (None::<IndexEntry>, 0u64, 0u64);
    let Some(r) = r.as_mut() else { return Some((last, good, count)) };
    let mut line = Vec::new();
    loop {
        line.clear();
        if r.read_until(b'\n', &mut line).ok()? == 0 {
            return Some((last, good, count));
        }
        match IndexEntry::from_line(&line).filter(|_| line.ends_with(b"\n")) {
            Some(e) if e.n == count + 1 => {
                good += line.len() as u64;
                count += 1;
                last = Some(e);
            }
            // A torn last line: it is the end of the file, and is not whole.
            _ if !line.ends_with(b"\n") && r.fill_buf().ok()?.is_empty() => return Some((last, good, count)),
            _ => return None,
        }
    }
}

/// The bytes of the line an index entry points at, read from its part and nothing else.
fn read_line(dir: &Path, e: &IndexEntry) -> io::Result<Vec<u8>> {
    let mut f = Counted(File::open(part_path(dir, e.part))?);
    f.0.seek(SeekFrom::Start(e.pos))?;
    let mut line = vec![0u8; e.len as usize];
    f.read_exact(&mut line)?;
    Ok(line)
}

/// The line of the record that an index entry points at, if it is there and is the entry the index says.
fn points_at(dir: &Path, e: &IndexEntry) -> bool {
    let read = || -> io::Result<Vec<u8>> {
        read_line(dir, e)
    };
    read().ok().is_some_and(|line| line.ends_with(b"\n") && IndexEntry::of_line(&line, e.part, e.pos).is_some_and(|got| got == *e))
}

/// Index the record from `at` in part `part`, which holds the entry numbered `next`, to the end, one line at a time.
/// Some is how many entries were written to `out`; None where the record does not run on as expected.
fn index_from(dir: &Path, part: u64, at: u64, next: u64, out: &mut impl Write) -> io::Result<Option<u64>> {
    let (mut next, mut count) = (next, 0u64);
    for path in part_files(dir) {
        let Some(k) = path.file_name().and_then(|n| n.to_str()).and_then(part_number).filter(|k| *k >= part) else { continue };
        let Some(mut r) = stream(&path)? else { continue };
        let mut pos = if k == part { at } else { 0 };
        r.seek(SeekFrom::Start(pos))?;
        let mut line = Vec::new();
        loop {
            line.clear();
            if r.read_until(b'\n', &mut line)? == 0 {
                break;
            }
            match IndexEntry::of_line(&line, k, pos).filter(|e| e.n == next && line.ends_with(b"\n")) {
                Some(e) => out.write_all(e.to_line().as_bytes())?,
                None => return Ok(None),
            }
            pos += line.len() as u64;
            next += 1;
            count += 1;
        }
    }
    Ok(Some(count))
}

/// The index made again from the parts, in one pass, into a file of its own that then takes the place of the index.
fn rebuild_index(dir: &Path, number: u64) -> io::Result<bool> {
    let tmp = dir.join(format!("{INDEX_FILE}.tmp"));
    let mut out = BufWriter::new(File::create(&tmp)?);
    let made = index_from(dir, 1, 0, 1, &mut out)?;
    out.flush()?;
    drop(out);
    if made != Some(number) {
        let _ = fs::remove_file(&tmp);
        return Ok(false);
    }
    fs::rename(&tmp, dir.join(INDEX_FILE))?;
    Ok(true)
}

/// Compare how far the index reaches with the record, which is `number` entries ending in `chain`, and index
/// again from there. An index that does not agree with the record is thrown away and made again.
fn open_index(dir: &Path, number: u64, chain: &str) -> (Option<File>, IndexState) {
    let path = dir.join(INDEX_FILE);
    let appending = || OpenOptions::new().create(true).append(true).open(&path).ok();
    let agrees = |last: &Option<IndexEntry>| last.as_ref().is_none_or(|e| e.n <= number && points_at(dir, e) && (e.n < number || e.link == chain));
    if let Some((last, good, count)) = scan_index(&path).filter(|(last, _, _)| last.is_some() || number == 0).filter(|(last, _, _)| agrees(last)) {
        let cut = fs::metadata(&path).map(|m| m.len() != good).unwrap_or(false);
        if !cut || OpenOptions::new().write(true).open(&path).and_then(|f| f.set_len(good)).is_ok() {
            if count == number {
                return (appending(), IndexState::Whole);
            }
            let from = last.as_ref().map_or((1, 0), |e| (e.part, e.pos + e.len));
            if let Some(mut f) = appending() {
                let mut out = BufWriter::new(&mut f);
                if let Ok(Some(made)) = index_from(dir, from.0, from.1, count + 1, &mut out) {
                    if out.flush().is_ok() && count + made == number {
                        drop(out);
                        return (Some(f), IndexState::CaughtUp(made));
                    }
                }
            }
        }
    }
    match rebuild_index(dir, number) {
        Ok(true) => (appending(), IndexState::Rebuilt),
        _ => (None, IndexState::Unkept),
    }
}

/// Why a part could not be taken in whole: the entry that is wrong, how many bytes before it are whole, and whether
/// it is the last line of the part.
struct Bad {
    n: u64,
    good: u64,
    last: bool,
}

/// Take in one part, read as a stream: each line is checked against the chain and its small fields go into the
/// memory. Ok is how many bytes of the part are whole entries. `last_kind` is the kind of the part's last entry.
fn scan_part(dir: &Path, path: &Path, k: u64, number: &mut u64, chain: &mut String, mem: &mut Memory, last_kind: &mut Option<String>) -> io::Result<Result<u64, Bad>> {
    *last_kind = None;
    let Some(mut r) = stream(path)? else { return Ok(Ok(0)) };
    let (mut pos, mut line) = (0u64, Vec::new());
    loop {
        line.clear();
        if r.read_until(b'\n', &mut line)? == 0 {
            return Ok(Ok(pos));
        }
        let Some(v) = check_line(&line, *number, chain) else {
            let last = r.fill_buf()?.is_empty();
            return Ok(Err(Bad { n: *number + 1, good: pos, last }));
        };
        *chain = v["chain"].as_str().unwrap().to_string();
        *number += 1;
        let e = &v["e"];
        let kind = e["kind"].as_str().unwrap_or("").to_string();
        let at = IndexEntry {
            n: *number, when: e["when"].as_u64().unwrap_or(0), session: e["session"].as_str().unwrap_or("").to_string(), kind: kind.clone(),
            part: k, pos, len: line.len() as u64, link: chain.clone(),
        };
        mem.take_in(&whole(dir, e), at);
        *last_kind = Some(kind);
        pos += line.len() as u64;
    }
}

impl Ledger {
    pub fn open(dir: &Path) -> io::Result<Ledger> {
        fs::create_dir_all(dir)?;
        let mut parts = part_files(dir);
        if parts.is_empty() {
            parts.push(dir.join(FILE));
        }
        let open_part = parts.pop().unwrap();
        let part_of = |p: &Path| p.file_name().and_then(|n| n.to_str()).and_then(part_number).unwrap_or(1);
        let (mut number, mut chain, mut mem, mut last_kind) = (0u64, String::new(), Memory::default(), None);
        // The parts are read as a stream, one line at a time, and never held whole.
        // A closed part must be whole: a broken entry in one is not ours to mend, and stops the start.
        for p in &parts {
            if let Err(bad) = scan_part(dir, p, part_of(p), &mut number, &mut chain, &mut mem, &mut last_kind)? {
                return Err(io::Error::new(io::ErrorKind::InvalidData, format!("entry {} of the log is wrong, in {}, a part that is closed", bad.n, p.file_name().and_then(|n| n.to_str()).unwrap_or(""))));
            }
        }
        let part = part_of(&open_part);
        let (len, dropped) = match scan_part(dir, &open_part, part, &mut number, &mut chain, &mut mem, &mut last_kind)? {
            Ok(good) => (good, false),
            Err(bad) => {
                // 12.8: a broken last entry of the open part is dropped. Anything broken earlier is not ours to mend.
                if !bad.last {
                    return Err(io::Error::new(io::ErrorKind::InvalidData, format!("entry {} of the log is wrong, and it is not the last", bad.n)));
                }
                OpenOptions::new().write(true).open(&open_part)?.set_len(bad.good)?;
                (bad.good, true)
            }
        };
        let last_is_seal = last_kind.as_deref() == Some(crate::names::kinds::SEAL);
        // Opened to write anywhere, not only at the end, so that an entry that did not go in whole can be taken out.
        let mut file = OpenOptions::new().create(true).read(true).write(true).truncate(false).open(&open_part)?;
        file.seek(SeekFrom::Start(len))?;
        let (index, index_state) = open_index(dir, number, &chain);
        // The short lines of the newest entries are made again, from those entries' lines.
        for i in mem.held.len().saturating_sub(SHORT_LINES_HELD)..mem.held.len() {
            if let Some(e) = read_line(dir, &mem.held[i].0).ok().and_then(|l| serde_json::from_slice::<Value>(&l).ok()) {
                mem.keep_short(ShortLine { n: mem.held[i].0.n, brief: short_line(&whole(dir, &e["e"])) });
            }
        }
        let older = parts.is_empty() && len > 0 && !dir.join(MADE_FILE).exists();
        let mut ledger = Ledger { file, number, chain, dir: dir.to_path_buf(), dropped, len, part, part_size: crate::caps::FIRST_PART_SIZE, last_is_seal, failed: false, stop: None, index, index_state, mem };
        if older {
            // R9: the older record, as it now stands, is the first closed part. Nothing in it is written again.
            ledger.close_part_and_seal()?;
        }
        if !dir.join(MADE_FILE).exists() {
            let made = dir.join(format!("{MADE_FILE}.tmp"));
            fs::write(&made, "2
")?;
            fs::rename(&made, dir.join(MADE_FILE))?;
        }
        Ok(ledger)
    }

    /// Open the next part and write the seal of the one that was open as its first entry.
    fn close_part_and_seal(&mut self) -> io::Result<()> {
        let next = OpenOptions::new().create(true).read(true).write(true).truncate(false).open(part_path(&self.dir, self.part + 1))?;
        self.file = next;
        self.part += 1;
        self.len = 0;
        self.seal_closed_part()
    }

    fn seal_closed_part(&mut self) -> io::Result<()> {
        let closed = part_path(&self.dir, self.part - 1);
        let seal = json!({
            "part": closed.file_name().and_then(|n| n.to_str()).unwrap_or(""),
            "last_n": self.number, "last_link": self.chain, "sha256": sha_of_file(&closed)?,
        });
        self.write_entry(crate::names::senders::GATE, crate::names::kinds::SEAL, seal, self.stop == Some(RollStop::TornSeal))?;
        self.last_is_seal = true;
        Ok(())
    }

    /// Set the size a part is closed at. The Gate sets it from the settings when it is made.
    pub fn set_part_size(&mut self, size: u64) {
        self.part_size = size.max(1);
    }

    /// For tests: have the next roll stop at this step, with an error, as a stop of the Gate would. None clears it.
    pub fn stop_roll_at(&mut self, step: Option<RollStop>) {
        self.stop = step;
    }

    fn stops_at(&self, step: RollStop) -> io::Result<()> {
        if self.stop == Some(step) { Err(io::Error::other("the roll was stopped here by a test")) } else { Ok(()) }
    }

    /// The index view of entry `n` (see `index_view`), with its call paired as `all_calls` pairs it. It is held in
    /// memory and reads no byte of any part.
    pub fn index_view(&self, n: u64) -> Option<Value> {
        self.select_views(&Query::all().number(n)).pop()
    }

    /// The index views of the entries a query asks for, in order. No byte of any part is read.
    pub fn select_views(&self, q: &Query) -> Vec<Value> {
        self.mem.find(q).into_iter().map(|i| self.mem.view(i)).collect()
    }

    /// How many entries a query asks for. No byte of any part is read.
    pub fn select_count(&self, q: &Query) -> u64 {
        self.mem.find(q).len() as u64
    }

    /// The whole entries a query asks for, in order. Only those entries' lines are read, each by its part, position
    /// and length.
    pub fn select_entries(&self, q: &Query) -> Vec<Value> {
        self.mem
            .find(q)
            .into_iter()
            .filter_map(|i| read_line(&self.dir, &self.mem.held[i].0).ok())
            .filter_map(|l| serde_json::from_slice::<Value>(&l).ok())
            .map(|v| whole(&self.dir, &v["e"]))
            .collect()
    }

    /// One whole entry, by its number, from its own line.
    pub fn entry(&self, n: u64) -> Option<Value> {
        self.select_entries(&Query::all().number(n)).pop()
    }

    /// The short lines of the newest entries, newest first, at most `SHORT_LINES_HELD` of them. No byte is read.
    pub fn short_lines(&self) -> Vec<ShortLine> {
        self.mem.short.iter().rev().cloned().collect()
    }

    /// What the index takes in memory, in bytes, as worked out from each entry's small fields. It does not grow with
    /// the size of the texts in the record.
    pub fn index_size(&self) -> u64 {
        self.mem.bytes
    }

    /// For tests: the bytes read from parts and side files, as `bytes_read` gives them.
    pub fn bytes_read(&self) -> u64 {
        bytes_read()
    }

    /// Every whole entry of the record, of every part, in order.
    pub fn entries(&self) -> Vec<Value> {
        read_parts(&self.dir)
    }

    // carries out: ledger:keeps-every-entry
    /// 12.4: the entry is on the disk before this returns. Where the open part has reached the part size, the next
    /// part is opened first, and its first entry is the seal of the one that was closed.
    pub fn add(&mut self, session: &str, kind: &str, body: Value) -> io::Result<u64> {
        if self.failed {
            return Err(io::Error::other("an earlier entry could not be written whole, so nothing more is added to the log"));
        }
        if self.len >= self.part_size && !self.last_is_seal {
            self.stops_at(RollStop::BeforeNewPart)?;
            let next = OpenOptions::new().create(true).read(true).write(true).truncate(false).open(part_path(&self.dir, self.part + 1))?;
            self.file = next;
            self.part += 1;
            self.len = 0;
            self.stops_at(RollStop::AfterNewPart)?;
        }
        if self.len == 0 && self.part > 1 {
            self.seal_closed_part()?;
            self.stops_at(RollStop::AfterSeal)?;
        }
        let n = self.write_entry(session, kind, body, false)?;
        self.last_is_seal = kind == crate::names::kinds::SEAL;
        Ok(n)
    }

    /// `tear` is for the stand-in stop: half the line goes in, and the log then takes nothing more, as after a stop.
    fn write_entry(&mut self, session: &str, kind: &str, body: Value, tear: bool) -> io::Result<u64> {
        let when = crate::clock::now_secs();
        let entry = json!({ "n": self.number + 1, "when": when, "session": session, "kind": kind, "body": body });
        // A large text is kept in its side file, written and synced before the entry that names it. What is written
        // into the entry holds the fingerprint in its place; what the Ledger takes in and shows is the entry whole.
        let mut stored = entry.clone();
        lift_texts(&self.dir, &mut stored["body"])?;
        let text = stored.to_string();
        let chain = link(&self.chain, &text);
        let line = json!({ "e": stored, "chain": chain }).to_string() + "\n";
        if tear {
            let _ = self.file.write_all(&line.as_bytes()[..line.len() / 2]).and_then(|_| self.file.sync_all());
            self.failed = true;
            return Err(io::Error::other("the roll was stopped here by a test"));
        }
        if let Err(e) = self.file.write_all(line.as_bytes()).and_then(|_| self.file.sync_all()) {
            // Part of the entry may be in the file. It is taken back out, so the next entry does not follow a
            // broken one. If that cannot be done either, the log takes nothing more.
            let back = self.file.set_len(self.len).and_then(|_| self.file.seek(SeekFrom::Start(self.len)).map(|_| ())).and_then(|_| self.file.sync_all());
            if back.is_err() {
                self.failed = true;
            }
            return Err(e);
        }
        let at = self.len;
        self.len += line.len() as u64;
        self.number += 1;
        self.chain = chain.clone();
        // The index is brought up to date after the entry is on the disk. Where that fails the entry stays.
        let indexed = IndexEntry { n: self.number, when, session: session.to_string(), kind: kind.to_string(), part: self.part, pos: at, len: line.len() as u64, link: chain };
        self.mem.take_in(&entry, indexed.clone());
        self.mem.keep_short(ShortLine { n: self.number, brief: short_line(&entry) });
        self.index_entry(&indexed)?;
        Ok(self.number)
    }

    fn index_entry(&mut self, entry: &IndexEntry) -> io::Result<()> {
        let Some(f) = self.index.as_mut() else { return Ok(()) };
        let line = entry.to_line();
        let seal = entry.kind == crate::names::kinds::SEAL;
        if seal && self.stop == Some(RollStop::BeforeSealIndexed) {
            self.index = None;
            return Err(io::Error::other("the roll was stopped here by a test"));
        }
        if seal && self.stop == Some(RollStop::TornSealIndexed) {
            let _ = f.write_all(&line.as_bytes()[..line.len() / 2]);
            self.index = None;
            return Err(io::Error::other("the roll was stopped here by a test"));
        }
        if f.write_all(line.as_bytes()).is_err() {
            self.index = None;
            self.index_state = IndexState::Unkept;
        }
        Ok(())
    }

    /// 12.6: a command's output is kept whole as a file of its own.
    pub fn keep_output(&self, bytes: &[u8]) -> io::Result<(String, String, usize)> {
        let hash = crate::secret::hex(&Sha256::digest(bytes));
        let dir = self.dir.join("output");
        fs::create_dir_all(&dir)?;
        let name = format!("{}-{}.txt", self.number + 1, &hash[..12]);
        let mut f = File::create(dir.join(&name))?;
        f.write_all(bytes)?;
        f.sync_all()?;
        Ok((format!("output/{name}"), hash, bytes.iter().filter(|b| **b == b'\n').count()))
    }
}

use crate::paths::plain_str as plain;

pub fn number(entries: &[Value], session: &str, kind: &str) -> Option<u64> {
    entries.iter().filter(|e| e["session"] == session && e["kind"] == kind).filter_map(|e| e["n"].as_u64()).last()
}

/// A session that was given a worktree as its root, from the record.
pub struct There {
    pub session: String,
    pub role: String,
    /// The number of its task entry.
    pub task: u64,
    /// Whether its task let it write. This, and not what its role is called, is what makes it the maker of the work.
    pub writes: bool,
}

/// The sessions that were given a worktree as their root, from the record.
pub fn on_root(entries: &[Value], root: &str) -> Vec<There> {
    entries.iter()
        .filter(|e| e["kind"] == crate::names::kinds::TASK && e["body"]["root"].as_str().map(plain) == Some(plain(root)))
        .map(|e| There {
            session: e["session"].as_str().unwrap_or("").to_string(),
            role: e["body"]["role"]["name"].as_str().unwrap_or("").to_string(),
            task: e["n"].as_u64().unwrap_or(0),
            writes: e["body"]["write_set"].as_array().is_some_and(|w| !w.is_empty()),
        })
        .collect()
}

/// The session that was last given leave to write in a worktree. After a fix round that is the resumed one.
pub fn last_writer(entries: &[Value], root: &str) -> Option<String> {
    on_root(entries, root).into_iter().filter(|s| s.writes).max_by_key(|s| s.task).map(|s| s.session)
}

/// The paths that sessions with leave to write wrote in a worktree through the Gate's tools, as they gave them, from the record: each write,
/// edit, move and delete that was carried out.
pub fn written(entries: &[Value], root: &str) -> Vec<String> {
    let builders: Vec<String> = on_root(entries, root).into_iter().filter(|s| s.writes).map(|s| s.session).collect();
    let mut wrote: Vec<String> = Vec::new();
    for c in all_calls(entries).iter().filter(|c| c.done() && builders.contains(&c.session)) {
        let s = |k: &str| c.args[k].as_str().unwrap_or("").to_string();
        let paths = match c.tool.as_str() {
            "write" | "edit" | "delete" => vec![s("path")],
            "move" => vec![s("from"), s("to")],
            _ => Vec::new(),
        };
        for p in paths {
            if !wrote.contains(&p) {
                wrote.push(p);
            }
        }
    }
    wrote
}

#[cfg(test)]
mod faults {
    use super::*;
    use crate::ledger;
    use serde_json::json;
    use std::fs::{self, OpenOptions};
    use std::io::Write;

    fn dir(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("cope-ledger-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn a_last_entry_cut_off_inside_a_character_is_dropped_and_numbering_carries_on() {
        let d = dir("torn");
        {
            let mut l = Ledger::open(&d).unwrap();
            l.add("a", "call", json!({ "tool": "read" })).unwrap();
            l.add("a", "result", json!({})).unwrap();
        }
        // Half of a two-byte character, with no end of line: what a crash in the middle of a write can leave.
        OpenOptions::new().append(true).open(d.join(ledger::FILE)).unwrap().write_all(b"{\"e\":{\"n\":3,\"body\":\"caf\xc3").unwrap();
        let mut l = Ledger::open(&d).unwrap();
        assert!(l.dropped);
        assert_eq!(l.number, 2, "the two whole entries are still counted");
        assert_eq!(l.add("a", "call", json!({})).unwrap(), 3);
        drop(l);
        assert_eq!(ledger::verify(&d.join(ledger::FILE)).map(|(n, _, _)| n), Ok(3));
        let _ = fs::remove_dir_all(&d);
    }

    // shows: ledger:chain-is-over-what-was-written
    #[test]
    fn a_number_that_does_not_read_back_as_itself_does_not_break_the_chain() {
        let d = dir("fractions");
        {
            let mut l = Ledger::open(&d).unwrap();
            // The entry that stopped a project from being opened again, as it was recorded.
            l.add("map-checker-1700", "over what is usual", json!({ "factor": 2.0, "over_by": 14.799999999999997, "time": 57.0, "usual": 21.1 })).unwrap();
            for x in [0.1 + 0.2, 16.799999999999997, 1e-7, 123456789.12345679, 5e-324, 1.7976931348623157e308] {
                l.add("a", "result", json!({ "x": x })).unwrap();
            }
            l.add("a", "result", json!({ "said": "a line\nwith a \"quote\", a \\ and caf\u{e9}" })).unwrap();
        }
        assert_eq!(ledger::verify(&d.join(ledger::FILE)).map(|(n, _, _)| n), Ok(8));
        let mut l = Ledger::open(&d).expect("a log with fractions in it is opened again");
        assert_eq!(l.add("a", "call", json!({})).unwrap(), 9);
        drop(l);
        // An entry changed after it was written is still found, by its number.
        let at = d.join(ledger::FILE);
        let text = fs::read_to_string(&at).unwrap().replacen("\"time\":57.0", "\"time\":58.0", 1);
        fs::write(&at, text).unwrap();
        assert_eq!(ledger::verify(&at), Err(1));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn a_log_that_is_there_and_cannot_be_read_is_not_taken_for_an_empty_one() {
        let d = dir("unreadable");
        fs::create_dir_all(d.join(ledger::FILE)).unwrap(); // a folder where the file should be
        assert_eq!(ledger::verify(&d.join(ledger::FILE)), Err(0));
        assert!(Ledger::open(&d).is_err());
        let _ = fs::remove_dir_all(&d);
    }

    fn entry(n: u64, session: &str, kind: &str, body: serde_json::Value) -> serde_json::Value {
        json!({ "n": n, "when": n * 10, "session": session, "kind": kind, "body": body })
    }

    // shows: ledger:keeps-every-entry
    #[test]
    fn a_result_goes_with_the_call_it_names_when_calls_overlap() {
        let run = |p: &str| json!({ "tool": "run", "args": { "program": p, "args": [] } });
        let log = vec![
            entry(1, "s", "call", run("b")),
            entry(2, "s", "call", run("a")),
            entry(3, "s", "result", json!({ "exit_code": 0, "of": 1 })),
            entry(4, "s", "result", json!({ "exit_code": 7, "of": 2 })),
        ];
        let calls = ledger::calls(&log, "s");
        assert_eq!(calls[0].result.as_ref().unwrap()["exit_code"], 0);
        assert_eq!(calls[1].result.as_ref().unwrap()["exit_code"], 7, "a's own result, not b's");
    }

    #[test]
    fn entries_written_before_results_named_their_call_are_paired_by_order() {
        let log = vec![
            entry(1, "s", "call", json!({ "tool": "run", "args": {} })),
            entry(2, "s", "result", json!({ "exit_code": 1 })),
            entry(3, "s", "call", json!({ "tool": "write", "args": {} })),
            entry(4, "s", "refusal", json!({ "rule": "7.4" })),
            entry(5, "other", "result", json!({ "exit_code": 0 })),
        ];
        let calls = ledger::calls(&log, "s");
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[0].result.as_ref().unwrap()["exit_code"], 1);
        assert!(calls[1].refused && calls[1].result.is_none());
        assert!(!calls[1].done());
    }
}
