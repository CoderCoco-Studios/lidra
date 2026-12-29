//! `lidra mcp`: the tool's commands for an AI app, over the Model Context Protocol.
//! Its design is in docs/intent/agents.

use crate::shared::data::Data;
use std::collections::VecDeque;
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// The version in which each request stands alone, and those that start with `initialize`,
/// newest first.
const VERSION: &str = "2026-07-28";
const OLDER: [&str; 3] = ["2025-11-25", "2025-06-18", "2024-11-05"];

/// How many seconds a program may run when a call does not say.
const LIMIT: f64 = 30.0;
/// The most letters of what a program prints that an answer holds.
const MOST: usize = 100_000;

// The protocol's own numbers for what is wrong.
const NOT_JSON: i32 = -32700;
const NOT_A_REQUEST: i32 = -32600;
const NO_METHOD: i32 = -32601;
const WRONG_VALUES: i32 = -32602;
const OTHER_VERSION: i32 = -32022;

/// A tool: its name, what it is for, its inputs, and whether it only reads.
struct Tool {
    name: &'static str,
    why: &'static str,
    inputs: &'static [Input],
    must: &'static [&'static str],
    reads: bool,
}

struct Input {
    name: &'static str,
    kind: Kind,
    why: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Text,
    Texts,
    Number,
}

const FILE: Input = Input { name: "file", kind: Kind::Text, why: "A Lidra file in this folder, such as late_fees.lid" };

// @spec AGENT-002, AGENT-008
const TOOLS: [Tool; 5] = [
    Tool {
        name: "guide",
        why: "Teaches the Lidra language. With no word: one page to read before writing any Lidra. With a word: that type, function, keyword, error or example, such as List, while or word_count, or a type of this folder's programs.",
        inputs: &[Input { name: "word", kind: Kind::Text, why: "What to look up; leave it out for the whole page" }],
        must: &[],
        reads: true,
    },
    Tool {
        name: "intent",
        why: "Shows why a program is as it is: its goals, rules and choices, and the code and tests behind each. Read it before changing a program.",
        inputs: &[FILE],
        must: &["file"],
        reads: true,
    },
    Tool {
        name: "check",
        why: "Checks a program and runs the tests that a change could affect. Gives OK, or each problem with its place and how to fix it. It also puts the file in Lidra's one layout, so read the file again before editing it.",
        inputs: &[FILE],
        must: &["file"],
        reads: false,
    },
    Tool {
        name: "test",
        why: "Does what check does, and fails if a rule has no test. Finish every change with it.",
        inputs: &[FILE],
        must: &["file"],
        reads: false,
    },
    Tool {
        name: "run",
        why: "Runs a program, which can do whatever its main asks for, such as writing files. Gives what it printed, its standard error and its exit code.",
        inputs: &[
            FILE,
            Input { name: "words", kind: Kind::Texts, why: "The words after its name, as on a command line" },
            Input { name: "input", kind: Kind::Text, why: "What it reads from standard input" },
            Input { name: "limit", kind: Kind::Number, why: "After how many seconds to stop it, 30 if left out" },
        ],
        must: &["file"],
        reads: false,
    },
];

/// Answers requests on standard input until it ends.
// @spec AGENT-001
pub fn serve() -> Result<(), String> {
    let folder = std::env::current_dir().and_then(|folder| crate::languages::imports::packages::real_path(&folder)).map_err(|why| format!("Lidra could not find the folder it is in: {why}"))?;
    let (to, lines) = channel();
    std::thread::spawn(move || {
        let mut input = std::io::stdin().lock();
        let mut line = Vec::new();
        while input.read_until(b'\n', &mut line).is_ok_and(|count| count > 0) {
            if to.send(String::from_utf8_lossy(&line).into_owned()).is_err() {
                return;
            }
            line.clear();
        }
    });
    let mut server = Server { folder, lines, waiting: VecDeque::new(), older: false };
    while let Some(line) = server.waiting.pop_front().or_else(|| server.lines.recv().ok()) {
        if let Some(answer) = server.answer(&line) {
            say(&answer);
        }
    }
    Ok(())
}

fn say(answer: &Data) {
    let mut out = std::io::stdout();
    let _ = writeln!(out, "{}", answer.write()).and_then(|()| out.flush());
}

struct Server {
    folder: PathBuf,
    lines: Receiver<String>,
    /// What came while a call was at work.
    waiting: VecDeque<String>,
    /// Whether the client started with `initialize`.
    older: bool,
}

/// What is wrong with a request, as the protocol says it.
struct Wrong(i32, String, Option<Data>);

struct Request {
    id: Option<Data>,
    method: String,
    params: Data,
}

impl Request {
    fn read(line: &str) -> Result<Request, Data> {
        let Some(message) = Data::read(line) else {
            return Err(failed(None, Wrong(NOT_JSON, "This line is not JSON".into(), None)));
        };
        let id = message.get("id").filter(|id| matches!(id, Data::Words(_) | Data::Number(_))).cloned();
        let params = message.get("params").cloned().unwrap_or(Data::Fields(vec![]));
        match (message.get("method").and_then(Data::text), &params) {
            (Some(method), Data::Fields(_)) if id.is_some() || message.get("id").is_none() => Ok(Request { id, method: method.into(), params }),
            _ => Err(failed(id, Wrong(NOT_A_REQUEST, "This is not a request: it needs a method, an id that is a text or a number, and params that are an object".into(), None))),
        }
    }

    fn about(&self, key: &str) -> Option<&Data> {
        self.params.get("_meta")?.get(&format!("io.modelcontextprotocol/{key}"))
    }
}

fn answer(id: Option<Data>, what: &str, said: Data) -> Data {
    let mut fields = vec![("jsonrpc".to_string(), Data::words("2.0"))];
    fields.extend(id.map(|id| ("id".to_string(), id)));
    fields.push((what.into(), said));
    Data::Fields(fields)
}

fn failed(id: Option<Data>, Wrong(code, why, data): Wrong) -> Data {
    let mut fields = vec![("code".to_string(), Data::Number(code.to_string())), ("message".into(), Data::Words(why))];
    fields.extend(data.map(|data| ("data".to_string(), data)));
    answer(id, "error", Data::Fields(fields))
}

fn itself() -> Data {
    Data::fields([("name", Data::words("lidra")), ("version", Data::words(env!("CARGO_PKG_VERSION")))])
}

fn offers() -> Data {
    Data::fields([("tools", Data::Fields(vec![]))])
}

/// What an agent is told first.
fn first_words() -> Data {
    let guide = crate::tool::guide::guide(None).unwrap_or_default();
    let about = guide.split("\n\n").nth(1).unwrap_or_default().replace('\n', " ");
    Data::Words(format!("{about} Call the guide tool with no word before you write any Lidra, intent before you change a program, check after each change, and test at the end."))
}

/// Marks a result as one that a client may keep for an hour.
fn keep(mut result: Data) -> Data {
    if let Data::Fields(fields) = &mut result {
        fields.extend([("ttlMs".to_string(), Data::Number("3600000".into())), ("cacheScope".into(), Data::words("public"))]);
    }
    result
}

impl Server {
    // @spec AGENT-040, AGENT-041, AGENT-042
    fn answer(&mut self, line: &str) -> Option<Data> {
        if line.trim().is_empty() {
            return None;
        }
        let request = match Request::read(line) {
            Ok(request) => request,
            Err(answer) => return Some(answer),
        };
        // What has no id is only told, and has no answer.
        let id = request.id.clone()?;
        if let Some(answer) = self.at_once(&request) {
            return Some(answer);
        }
        let done = match self.call(&request) {
            Ok(done) => done?,
            Err(wrong) => return Some(failed(Some(id), wrong)),
        };
        Some(self.result(&request, done))
    }

    /// A result as the client's version has it.
    fn result(&self, request: &Request, mut result: Data) -> Data {
        if let (Data::Fields(fields), Some(_)) = (&mut result, request.about("protocolVersion")) {
            fields.insert(0, ("resultType".into(), Data::words("complete")));
            fields.push(("_meta".into(), Data::fields([("io.modelcontextprotocol/serverInfo", itself())])));
        }
        answer(request.id.clone(), "result", result)
    }

    /// The answer to all but a call of a tool that is there.
    fn at_once(&mut self, request: &Request) -> Option<Data> {
        let wrong = |code, why: String, data| Some(failed(request.id.clone(), Wrong(code, why, data)));
        let version = request.about("protocolVersion").and_then(Data::text);
        match version {
            None if request.method == "initialize" => {
                self.older = true;
                let asked = request.params.get("protocolVersion").and_then(Data::text);
                let version = OLDER.iter().find(|known| Some(**known) == asked).unwrap_or(&OLDER[0]);
                let result = Data::fields([("protocolVersion", Data::words(*version)), ("capabilities", offers()), ("serverInfo", itself()), ("instructions", first_words())]);
                return Some(answer(request.id.clone(), "result", result));
            }
            None if self.older && request.method == "ping" => return Some(answer(request.id.clone(), "result", Data::Fields(vec![]))),
            None if self.older => {}
            None => return wrong(WRONG_VALUES, format!("Each request says its version in _meta, as io.modelcontextprotocol/protocolVersion. This server has {VERSION}, and older ones after initialize"), None),
            Some(VERSION) if request.about("clientCapabilities").is_none() => {
                return wrong(WRONG_VALUES, "Each request has io.modelcontextprotocol/clientCapabilities in _meta".into(), None);
            }
            Some(VERSION) => {}
            Some(other) => {
                let data = Data::fields([("supported", Data::Items(vec![Data::words(VERSION)])), ("requested", Data::words(other))]);
                return wrong(OTHER_VERSION, "Unsupported protocol version".into(), Some(data));
            }
        }
        match request.method.as_str() {
            "server/discover" if version.is_some() => {
                let result = Data::fields([("supportedVersions", Data::Items(vec![Data::words(VERSION)])), ("capabilities", offers()), ("instructions", first_words())]);
                Some(self.result(request, keep(result)))
            }
            "tools/list" => {
                let list = Data::fields([("tools", Data::Items(TOOLS.iter().map(Tool::shown).collect()))]);
                Some(self.result(request, if version.is_some() { keep(list) } else { list }))
            }
            "tools/call" => {
                let name = request.params.get("name").and_then(Data::text).unwrap_or_default();
                if TOOLS.iter().any(|tool| tool.name == name) { None } else { wrong(WRONG_VALUES, format!("Unknown tool: {name}"), None) }
            }
            other => wrong(NO_METHOD, format!("There is no method {other}"), None),
        }
    }

    /// Calls a tool. Gives nothing if the client took the call back.
    // @spec AGENT-003, AGENT-004
    fn call(&mut self, request: &Request) -> Result<Option<Data>, Wrong> {
        let name = request.params.get("name").and_then(Data::text).unwrap_or_default();
        let Some(tool) = TOOLS.iter().find(|tool| tool.name == name) else { return Err(Wrong(NO_METHOD, String::new(), None)) };
        let empty = Data::Fields(vec![]);
        let values = request.params.get("arguments").unwrap_or(&empty);
        let command = match tool.fits(values).and_then(|()| self.command(tool.name, values)) {
            Ok(command) => command,
            Err(why) => return Ok(Some(told(vec![why], true))),
        };
        let ends = self.run(command, values, request.id.as_ref());
        Ok(match ends {
            Err(why) => Some(told(vec![why], true)),
            Ok(None) => None,
            Ok(Some(end)) => Some(end.told(tool.name == "run")),
        })
    }

    /// The command that does what a tool offers.
    fn command(&self, tool: &str, values: &Data) -> Result<Command, String> {
        let mut command = Command::new(std::env::current_exe().map_err(|why| format!("Lidra could not find itself: {why}"))?);
        command.arg(tool);
        if let Some(words) = values.get("word").and_then(Data::text) {
            command.args(words.split_whitespace());
        }
        if let Some(file) = values.get("file").and_then(Data::text) {
            command.arg(self.inside(file)?);
        }
        if let Some(Data::Items(words)) = values.get("words") {
            command.args(words.iter().filter_map(Data::text));
        }
        Ok(command)
    }

    /// The path of a file in this folder, which starts with the folder itself, so no
    /// name is taken for an option.
    // @spec AGENT-007
    fn inside(&self, file: &str) -> Result<PathBuf, String> {
        let path = self.folder.join(file);
        let there = crate::languages::imports::packages::real_path(&path).or_else(|_| match (path.parent(), path.file_name()) {
            (Some(parent), Some(name)) => crate::languages::imports::packages::real_path(parent).map(|parent| parent.join(name)),
            _ => crate::languages::imports::packages::real_path(path),
        });
        match there {
            Ok(there) if there.starts_with(&self.folder) => Ok(Path::new(".").join(there.strip_prefix(&self.folder).unwrap_or(&there))),
            _ => Err(format!("{file} is outside the folder that Lidra was started in, or in a folder that is not there.")),
        }
    }

    /// Runs a command to its end, and answers what else is asked meanwhile. Gives nothing
    /// if the client took the call back.
    // @spec AGENT-005, AGENT-006, AGENT-009
    fn run(&mut self, mut command: Command, values: &Data, id: Option<&Data>) -> Result<Option<End>, String> {
        let limit = match values.get("limit") {
            Some(Data::Number(digits)) => digits.parse().ok().filter(|limit| (0.0..1e9).contains(limit)).ok_or("limit is a number of seconds from 0 up.")?,
            _ => LIMIT,
        };
        let input = values.get("input").and_then(Data::text).unwrap_or_default().to_string();
        let mark = std::env::temp_dir().join(format!("lidra-started-{}-{}", std::process::id(), std::time::UNIX_EPOCH.elapsed().map_or(0, |time| time.as_nanos())));
        command.env(crate::shared::names::STARTED, &mark).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let mut child = command.spawn().map_err(|why| format!("Lidra could not start itself: {why}"))?;
        if let Some(mut to) = child.stdin.take() {
            // The program may never read it, and is not waited for.
            std::thread::spawn(move || to.write_all(input.as_bytes()));
        }
        let (printed, complained) = (gather(child.stdout.take()), gather(child.stderr.take()));
        let mut started: Option<Instant> = None;
        let mut end = End { printed: String::new(), complained: String::new(), code: None, started: false, limit };
        let mut open = true;
        loop {
            if let Some(status) = child.try_wait().map_err(|why| format!("Lidra could not wait for the program: {why}"))? {
                end.code = Some(status.code().unwrap_or(1));
                // What it started and left running would keep its output open.
                stop(&mut child);
                break;
            }
            if started.is_none() && mark.exists() {
                started = Some(Instant::now());
            }
            if started.is_some_and(|started| started.elapsed().as_secs_f64() > limit) {
                stop(&mut child);
                break;
            }
            let line = if open {
                self.lines.recv_timeout(Duration::from_millis(10))
            } else {
                std::thread::sleep(Duration::from_millis(10));
                continue;
            };
            match line {
                Ok(line) if takes_back(&line, id) => {
                    stop(&mut child);
                    let _ = std::fs::remove_file(&mark);
                    return Ok(None);
                }
                Ok(line) => match Request::read(&line) {
                    Ok(request) if request.id.is_some() => match self.at_once(&request) {
                        Some(answer) => say(&answer),
                        None => self.waiting.push_back(line),
                    },
                    // One that waits may be taken back too.
                    Ok(_) => self.waiting.retain(|waiting| !Request::read(waiting).is_ok_and(|waiting| takes_back(&line, waiting.id.as_ref()))),
                    Err(_) if line.trim().is_empty() => {}
                    Err(answer) => say(&answer),
                },
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => open = false,
            }
        }
        end.started = mark.exists();
        let _ = std::fs::remove_file(&mark);
        (end.printed, end.complained) = (printed.join().unwrap_or_default(), complained.join().unwrap_or_default());
        Ok(Some(end))
    }
}

/// Whether a line takes back the request with this id.
fn takes_back(line: &str, id: Option<&Data>) -> bool {
    Data::read(line).is_some_and(|line| {
        line.get("method").and_then(Data::text) == Some("notifications/cancelled") && id.is_some() && line.get("params").and_then(|params| params.get("requestId")) == id
    })
}

/// Reads all that a program writes, and keeps the first part of it.
fn gather(from: Option<impl Read + Send + 'static>) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let mut kept = Vec::new();
        let mut count = 0;
        let mut part = [0; 1 << 16];
        let Some(mut from) = from else { return String::new() };
        while let Ok(size @ 1..) = from.read(&mut part) {
            count += size;
            kept.extend_from_slice(&part[..size.min(MOST - kept.len())]);
        }
        let mut text = String::from_utf8_lossy(&kept).trim_end().to_string();
        if count > kept.len() {
            text += &format!("\n... and {} more bytes, which are left out here", count - kept.len());
        }
        text
    })
}

/// Stops a program and all that it started.
fn stop(child: &mut Child) {
    let group = child.id().to_string();
    let _ = if cfg!(windows) { Command::new("taskkill").args(["/T", "/F", "/PID", &group]).output() } else { Command::new("kill").args(["-KILL", "--", &format!("-{group}")]).output() };
    let _ = child.kill();
    let _ = child.wait();
}

/// How a command ended.
struct End {
    printed: String,
    complained: String,
    /// Nothing when it was stopped at its limit.
    code: Option<i32>,
    /// Whether the program itself started, after it was checked and built.
    started: bool,
    limit: f64,
}

impl End {
    fn told(self, run: bool) -> Data {
        let wrong = self.code != Some(0);
        if !run || !self.started {
            let said = [self.printed, self.complained].into_iter().filter(|said| !said.is_empty()).collect::<Vec<_>>().join("\n");
            return told(vec![said], wrong);
        }
        let mut said = vec![self.printed];
        if !self.complained.is_empty() {
            said.push(format!("Standard error:\n{}", self.complained));
        }
        said.push(match self.code {
            Some(code) => format!("Exit code {code}"),
            None => format!("It was still running after {} seconds, so it was stopped.", self.limit),
        });
        told(said, wrong)
    }
}

fn told(said: Vec<String>, wrong: bool) -> Data {
    let said = said.into_iter().map(|said| Data::fields([("type", Data::words("text")), ("text", Data::Words(said))]));
    Data::fields([("content", Data::Items(said.collect())), ("isError", Data::Flag(wrong))])
}

impl Tool {
    fn shown(&self) -> Data {
        let inputs = self.inputs.iter().map(|input| {
            let mut shape = match input.kind {
                Kind::Text => vec![("type".to_string(), Data::words("string"))],
                Kind::Number => vec![("type".to_string(), Data::words("number"))],
                Kind::Texts => vec![("type".to_string(), Data::words("array")), ("items".into(), Data::fields([("type", Data::words("string"))]))],
            };
            shape.push(("description".into(), Data::words(input.why)));
            (input.name.to_string(), Data::Fields(shape))
        });
        let shape = Data::fields([
            ("type", Data::words("object")),
            ("properties", Data::Fields(inputs.collect())),
            ("required", Data::Items(self.must.iter().map(|name| Data::words(*name)).collect())),
            ("additionalProperties", Data::Flag(false)),
        ]);
        let marks = if self.reads { Data::fields([("readOnlyHint", Data::Flag(true)), ("openWorldHint", Data::Flag(false))]) } else { Data::fields([("readOnlyHint", Data::Flag(false))]) };
        Data::fields([("name", Data::words(self.name)), ("description", Data::words(self.why)), ("inputSchema", shape), ("annotations", marks)])
    }

    /// Whether these are the tool's inputs, and what is wrong if not.
    fn fits(&self, values: &Data) -> Result<(), String> {
        let Data::Fields(fields) = values else { return Err(format!("{} takes its inputs as an object.", self.name)) };
        for (name, value) in fields {
            let Some(input) = self.inputs.iter().find(|input| input.name == name) else {
                let known: Vec<&str> = self.inputs.iter().map(|input| input.name).collect();
                return Err(format!("{} has no input called {name}. It has {}.", self.name, known.join(", ")));
            };
            let (fits, what) = match input.kind {
                Kind::Text => (value.text().is_some(), "a text"),
                Kind::Number => (matches!(value, Data::Number(_)), "a number"),
                Kind::Texts => (matches!(value, Data::Items(items) if items.iter().all(|item| item.text().is_some())), "a list of texts"),
            };
            if !fits {
                return Err(format!("{name} is {what}, not {}.", value.write()));
            }
        }
        match self.must.iter().find(|name| values.get(name).is_none()) {
            Some(name) => Err(format!("{} needs {name}.", self.name)),
            None => Ok(()),
        }
    }
}
