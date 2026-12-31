//! `lidra debug --editor`: stands between an editor and a debugger that both speak the Debug
//! Adapter Protocol. Its design is in docs/intent/editors.
//!
//! The program is built by a second `lidra`, which then waits. It removes what it built when
//! this one is gone, however that came about.

use crate::compiler::check::checker::Checked;
use crate::compiler::check::screens::layers;
use crate::compiler::output::build::Workshop;
use crate::shared::data::Data;
use crate::tool::debug;
use crate::Stop;
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

/// Has `lidra debug` build a program, say where it is, and keep it until its input ends.
pub const BUILD: &str = "--editor-build";
/// Has `lidra debug` hold a terminal for a program until a folder is gone.
pub const TERMINAL: &str = "--editor-terminal";

/// The field that tells what was built from anything else that a build prints.
const BUILT: &str = "lidra_built";
/// The file in the workshop that names the terminal.
const TERMINAL_NAME: &str = "lidra_terminal";

/// What the build is told when the debugger has ended.
const ENDED: &str = "ended";

/// How long an editor may take to open a terminal.
const OPENING: Duration = Duration::from_secs(20);
/// How long the last lines of a program may take after its end.
const LAST_LINES: Duration = Duration::from_millis(200);
/// How long a debugger may take to end.
const ENDING: Duration = Duration::from_secs(3);

const TOO_OLD: &str = "An editor needs GDB 14 or later, or LLDB 18 or later with lldb-dap.";

/// What the editor or the debugger said, or what happened to a program that this started.
enum News {
    Editor(Option<Data>),
    Debugger(Option<Data>),
    /// What GDB said of the program's end, once the last that it printed had time to come.
    Ended(Data),
    /// Something the build says to people.
    Said(String),
    /// What was built, or nothing if the build ended without it.
    Built(Option<Data>),
    /// The name of the terminal, or nothing if none opened.
    Terminal(Option<String>),
}

/// A debugger that speaks the protocol, and how to start it.
struct Found {
    program: PathBuf,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Lldb,
    /// GDB from version 16, which starts a program when the editor has sent its breakpoints.
    Gdb,
    /// GDB 14 and 15, which start one at once.
    HastyGdb,
}

struct Debugger {
    child: Child,
    to: Option<ChildStdin>,
    kind: Kind,
}

/// A request that the editor sent and the debugger is to answer.
struct Asked {
    seq: String,
    command: String,
}

struct Session {
    news: Sender<News>,
    to_editor: std::io::Stdout,
    /// Counts what the editor and the debugger are sent.
    sent: usize,
    /// What the editor said of itself.
    editor: Data,
    debugger: Option<Debugger>,
    /// Why there is no debugger.
    missing: Option<String>,
    /// The editor's requests that the debugger has yet to answer, by the numbers it knows.
    asked: HashMap<String, Asked>,
    /// The debugger's requests that the editor has yet to answer, by the numbers it knows.
    asked_back: HashMap<String, String>,
    /// This one's own requests to the debugger.
    own: HashSet<String>,
    /// This one's own request to the editor for a terminal.
    own_back: Option<String>,
    build: Option<Child>,
    /// What the build has said.
    said: String,
    built: Option<Data>,
    /// The editor's `launch`, until the debugger gets it.
    launch: Option<Data>,
    launched: bool,
    /// The debugger's `initialized`, until it knows the program.
    initialized: Option<Data>,
    /// Whether the debugger knows the program.
    knows_program: bool,
    /// Whether the editor has the debugger's `initialized`.
    ready: bool,
    terminated: bool,
}

/// Speaks with an editor until it ends the session.
// @spec EDITOR-001
pub fn serve() -> Result<u8, Stop> {
    let (news, heard) = channel();
    let mut session = Session {
        news: news.clone(),
        to_editor: std::io::stdout(),
        sent: 0,
        editor: Data::Null,
        debugger: None,
        missing: None,
        asked: HashMap::new(),
        asked_back: HashMap::new(),
        own: HashSet::new(),
        own_back: None,
        build: None,
        said: String::new(),
        built: None,
        launch: None,
        launched: false,
        initialized: None,
        knows_program: false,
        ready: false,
        terminated: false,
    };
    listen(std::io::stdin(), news, News::Editor);
    while let Ok(what) = heard.recv() {
        match what {
            News::Editor(None) => break,
            News::Editor(Some(message)) if text(&message, "command") == "disconnect" && text(&message, "type") == "request" => {
                session.disconnect(&message, &heard);
                break;
            }
            News::Editor(Some(message)) => session.from_editor(message),
            News::Debugger(Some(message)) => session.from_debugger(message),
            News::Debugger(None) => session.debugger_is_gone(),
            News::Ended(message) => {
                session.tell_editor(message);
            }
            News::Said(what) => {
                session.said += &what;
                session.output("stderr", &what);
            }
            News::Built(built) => session.is_built(built),
            News::Terminal(name) => session.has_terminal(name),
        }
    }
    session.end();
    Ok(0)
}

impl Session {
    fn next(&mut self) -> String {
        self.sent += 1;
        self.sent.to_string()
    }

    fn tell_editor(&mut self, message: Data) -> String {
        let seq = self.next();
        // An editor that is gone is noticed where it is listened to.
        let _ = write(&mut self.to_editor, &with(message, "seq", number(&seq)));
        seq
    }

    fn tell_debugger(&mut self, message: Data) -> String {
        let seq = self.next();
        if let Some(to) = self.debugger.as_mut().and_then(|debugger| debugger.to.as_mut()) {
            let _ = write(to, &with(message, "seq", number(&seq)));
        }
        seq
    }

    /// Writes to the editor's debug console.
    fn output(&mut self, category: &str, what: &str) {
        let body = Data::fields([("category", Data::words(category)), ("output", Data::words(what))]);
        self.event("output", body);
    }

    fn event(&mut self, name: &str, body: Data) {
        self.tell_editor(Data::fields([("type", Data::words("event")), ("event", Data::words(name)), ("body", body)]));
    }

    fn answer(&mut self, request: &Data, body: Data) {
        self.tell_editor(Data::fields([
            ("type", Data::words("response")),
            ("request_seq", number(&digits(request, "seq"))),
            ("success", Data::Flag(true)),
            ("command", Data::words(text(request, "command"))),
            ("body", body),
        ]));
    }

    fn refuse(&mut self, seq: &str, command: &str, why: &str) {
        let error = Data::fields([
            ("id", number("1")),
            // Braces would name something to put in.
            ("format", Data::words(why.replace(['{', '}'], "'"))),
            ("showUser", Data::Flag(true)),
        ]);
        self.tell_editor(Data::fields([
            ("type", Data::words("response")),
            ("request_seq", number(seq)),
            ("success", Data::Flag(false)),
            ("command", Data::words(command)),
            ("message", Data::words(why)),
            ("body", Data::fields([("error", error)])),
        ]));
    }

    fn can(&self, what: &str) -> bool {
        self.editor.get(what) == Some(&Data::Flag(true))
    }

    fn is(&self, kind: Kind) -> bool {
        self.debugger.as_ref().is_some_and(|debugger| debugger.kind == kind)
    }

    fn from_editor(&mut self, message: Data) {
        if text(&message, "type") == "response" {
            return self.editor_answers(message);
        }
        match text(&message, "command") {
            "initialize" => self.start(message),
            "launch" => self.launch(message),
            "attach" => {
                let why = "Lidra cannot join a program that already runs. Use a launch request, whose program is a .lid file.";
                self.refuse(&digits(&message, "seq"), "attach", why);
            }
            "configurationDone" => {
                // What GDB is asked while it starts a program waits until that one stops. So it
                // is asked to only now, and an older one after all else.
                let mut both: Vec<Data> = self.launch.take_if(|_| self.knows_program).into_iter().chain([message]).collect();
                if self.is(Kind::HastyGdb) {
                    both.reverse();
                }
                both.into_iter().for_each(|message| self.pass_on(message));
            }
            _ => self.pass_on(message),
        }
    }

    /// Hands a request of the editor's to the debugger.
    fn pass_on(&mut self, message: Data) {
        let command = text(&message, "command").to_string();
        let seq = digits(&message, "seq");
        if self.debugger.is_none() {
            return match command.as_str() {
                "configurationDone" | "setExceptionBreakpoints" => self.answer(&message, Data::Fields(vec![])),
                _ => self.refuse(&seq, &command, "There is no debugger to ask."),
            };
        }
        let mut arguments = message.get("arguments").cloned().unwrap_or(Data::Fields(vec![]));
        // LLDB answers these with the address, and not with Lidra's words.
        if self.is(Kind::Lldb) && command == "evaluate" && text(&arguments, "context") == "hover" {
            arguments = with(arguments, "context", Data::words("watch"));
        }
        // `main` and each task have a thread of their own, and wait for each other.
        if arguments.get("singleThread").is_some() {
            arguments = with(arguments, "singleThread", Data::Flag(false));
        }
        if command == "cancel" {
            let meant = digits(&arguments, "requestId");
            if let Some((known, _)) = self.asked.iter().find(|(_, asked)| asked.seq == meant) {
                arguments = with(arguments, "requestId", number(known));
            }
        }
        let known = self.tell_debugger(with(message, "arguments", arguments));
        self.asked.insert(known, Asked { seq, command });
    }

    fn editor_answers(&mut self, message: Data) {
        let seq = digits(&message, "request_seq");
        if self.own_back.as_deref() == Some(&seq) {
            self.own_back = None;
            if message.get("success") != Some(&Data::Flag(true)) {
                self.has_terminal(None);
            }
        } else if let Some(known) = self.asked_back.remove(&seq) {
            self.tell_debugger(with(message, "request_seq", number(&known)));
        }
    }

    // @spec EDITOR-010
    fn start(&mut self, message: Data) {
        self.editor = message.get("arguments").cloned().unwrap_or(Data::Null);
        match find().and_then(|found| self.start_debugger(&found)) {
            Ok(()) => self.pass_on(message),
            Err(why) => {
                self.missing = Some(why);
                self.answer(&message, Data::fields([("supportsConfigurationDoneRequest", Data::Flag(true))]));
            }
        }
    }

    fn start_debugger(&mut self, found: &Found) -> Result<(), String> {
        let mut command = Command::new(&found.program);
        if found.kind != Kind::Lldb {
            // It would ask whether to fetch what the system's own libraries look like.
            command.args(["-q", "-iex", "set debuginfod enabled off", "-i=dap"]);
        }
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut child = command.spawn().map_err(|why| format!("Lidra could not start {}: {why}", found.program.display()))?;
        if let Some(from) = child.stdout.take() {
            listen(from, self.news.clone(), News::Debugger);
        }
        let to = child.stdin.take();
        self.debugger = Some(Debugger { child, to, kind: found.kind });
        Ok(())
    }

    // @spec EDITOR-002, EDITOR-004, EDITOR-011
    fn launch(&mut self, message: Data) {
        let seq = digits(&message, "seq");
        if self.launch.is_some() || self.launched || self.built.is_some() {
            return self.refuse(&seq, "launch", "This session has a program already.");
        }
        if let Some(why) = self.missing.clone() {
            self.output("stderr", &format!("{why}\n"));
            return self.refuse(&seq, "launch", first_line(&why));
        }
        let arguments = message.get("arguments").cloned().unwrap_or(Data::Null);
        let program = text(&arguments, "program");
        if !program.ends_with(".lid") {
            let named = if program.is_empty() { "The launch request names no program".into() } else { format!("Lidra cannot debug {program}") };
            return self.refuse(&seq, "launch", &format!("{named}. Its program is to be a .lid file."));
        }
        let program = Path::new(text(&arguments, "cwd")).join(program);
        let program = std::path::absolute(&program).unwrap_or(program);
        match self.start_build(&program) {
            Ok(()) => {
                // The first build of all may take a while.
                let name = program.file_name().unwrap_or_default().to_string_lossy();
                self.output("console", &format!("Lidra builds {name}\n"));
                self.launch = Some(message);
            }
            Err(why) => self.refuse(&seq, "launch", &why),
        }
    }

    fn start_build(&mut self, program: &Path) -> Result<(), String> {
        let (Some(folder), Some(name)) = (program.parent(), program.file_name()) else {
            return Err(format!("Lidra cannot debug {}.", program.display()));
        };
        if !program.is_file() {
            return Err(format!("There is no file {}.", program.display()));
        }
        // Started beside the file, it names files in its messages as anybody there would.
        let mut command = Command::new(own_path()?);
        command.args(["debug", BUILD]).arg(name).current_dir(folder);
        command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = command.spawn().map_err(|why| format!("Lidra could not start itself: {why}"))?;
        if let (Some(to), Some(debugger)) = (&mut child.stdin, &self.debugger) {
            // It ends the debugger if this one is killed.
            let _ = writeln!(to, "{}", debugger.child.id());
        }
        let (out, err) = (child.stdout.take(), child.stderr.take());
        self.build = Some(child);
        let (news, told) = (self.news.clone(), self.news.clone());
        let saying = std::thread::spawn(move || lines_of(err, |line| told.send(News::Said(line)).is_ok()));
        std::thread::spawn(move || {
            lines_of(out, |line| {
                let built = Data::read(&line).filter(|said| said.get(BUILT).is_some());
                news.send(built.map_or(News::Said(line), |built| News::Built(Some(built)))).is_ok()
            });
            // What went wrong is told whole before the launch fails.
            let _ = saying.join();
            let _ = news.send(News::Built(None));
        });
        Ok(())
    }

    /// Goes on with a launch once the program is built, or ends it.
    // @spec EDITOR-003
    fn is_built(&mut self, built: Option<Data>) {
        if self.built.is_some() {
            return;
        }
        let Some(built) = built else {
            let said = std::mem::take(&mut self.said);
            let mut lines = said.lines().filter(|line| !line.trim().is_empty());
            let why = lines.clone().find(|line| !line.contains("warning: ")).or(lines.next());
            let why = why.unwrap_or("Lidra could not build the program.").to_string();
            return self.launch_fails(&why);
        };
        let asks = built.get("asks") == Some(&Data::Flag(true));
        let wants_terminal = (asks || self.draws_in_terminal(&built)) && self.has_terminals();
        self.built = Some(built);
        if self.debugger.is_none() {
            return self.launch_fails("The debugger ended before the program was built.");
        }
        if self.is(Kind::Lldb) {
            self.launch_in_lldb(wants_terminal);
        } else if wants_terminal {
            self.ask_for_terminal();
        } else {
            self.prepare_gdb(None);
        }
    }

    /// Whether the app opens in the terminal: where `LIDRA_ON` says, or else where the app does.
    // @spec EDITOR-030
    fn draws_in_terminal(&self, built: &Data) -> bool {
        let opens_on = text(built, "opens_on");
        if opens_on.is_empty() {
            return false;
        }
        let given = self.variables().into_iter().rev().find(|(name, _)| name == "LIDRA_ON").map(|(_, on)| on);
        let asked = given.or_else(|| std::env::var("LIDRA_ON").ok()).filter(|on| !on.is_empty());
        matches!(asked.as_deref().unwrap_or(opens_on), "terminal" | "lines")
    }

    // @spec EDITOR-030
    fn has_terminals(&self) -> bool {
        cfg!(unix) && self.can("supportsRunInTerminalRequest")
    }

    fn launch_fails(&mut self, why: &str) {
        if let Some(launch) = self.launch.take() {
            self.refuse(&digits(&launch, "seq"), "launch", why);
        }
    }

    /// What the editor gave with its `launch`.
    fn launch_arguments(&self) -> Data {
        self.launch.as_ref().and_then(|launch| launch.get("arguments")).cloned().unwrap_or(Data::Null)
    }

    fn of_built(&self, name: &str) -> String {
        self.built.as_ref().map_or("", |built| text(built, name)).to_string()
    }

    /// The first line of `main`, if the editor wants to stop there.
    // @spec EDITOR-005
    fn first_stop(&self) -> Option<(String, String)> {
        let wanted = self.launch_arguments().get("stopOnEntry") == Some(&Data::Flag(true));
        let line = self.built.as_ref().map(|built| digits(built, "line"));
        line.filter(|_| wanted).map(|line| (self.of_built("file"), line))
    }

    /// The `launch` that a debugger gets: what the editor gave for the program, and these.
    fn launch_with(&mut self, fields: Vec<(&str, Data)>) -> Option<Data> {
        let given = self.launch_arguments();
        let kept = ["args", "cwd"].iter().filter_map(|name| Some((name.to_string(), given.get(name)?.clone())));
        let mut arguments: Vec<(String, Data)> = kept.collect();
        arguments.extend(fields.into_iter().map(|(name, value)| (name.to_string(), value)));
        Some(with(self.launch.take()?, "arguments", Data::Fields(arguments)))
    }

    /// The variables that the editor gave for the program.
    fn variables(&self) -> Vec<(String, String)> {
        let given = self.launch_arguments();
        match given.get("env") {
            Some(Data::Fields(fields)) => fields.iter().filter_map(|(name, value)| Some((name.clone(), as_text(value)?))).collect(),
            // Some editors write them as `NAME=value`.
            Some(Data::Items(items)) => {
                let pairs = items.iter().filter_map(|item| item.text()?.split_once('='));
                pairs.map(|(name, value)| (name.to_string(), value.to_string())).collect()
            }
            _ => vec![],
        }
    }

    // @spec EDITOR-020, EDITOR-030, EDITOR-031
    fn launch_in_lldb(&mut self, in_terminal: bool) {
        let mut before = Vec::new();
        if let Some((file, line)) = self.first_stop() {
            before.push(Data::words(format!("breakpoint set --one-shot true --file {} --line {line}", quoted(&file))));
        }
        if cfg!(unix) && !in_terminal {
            // A program that asks would wait for good.
            before.push(Data::words("settings set target.input-path /dev/null"));
        }
        let views = Data::words(format!("command script import {}", quoted(&self.of_built("views"))));
        let variables = self.variables().iter().map(|(name, value)| Data::words(format!("{name}={value}"))).collect();
        let launch = self.launch_with(vec![
            ("program", Data::words(self.of_built("program"))),
            ("env", Data::Items(variables)),
            ("initCommands", Data::Items(vec![views])),
            ("preRunCommands", Data::Items(before)),
            ("runInTerminal", Data::Flag(in_terminal)),
        ]);
        self.knows_program = true;
        if let Some(launch) = launch {
            self.pass_on(launch);
        }
        self.let_editor_go_on();
    }

    /// Has the editor open a terminal that stays for as long as the program is there.
    fn ask_for_terminal(&mut self) {
        let workshop = self.of_built("workshop");
        let Ok(own) = own_path() else { return self.prepare_gdb(None) };
        let args = [own.to_string_lossy().into_owned(), "debug".into(), TERMINAL.into(), workshop.clone()];
        let arguments = Data::fields([
            ("kind", Data::words("integrated")),
            ("title", Data::words("Lidra")),
            ("cwd", Data::words(workshop.clone())),
            ("args", Data::Items(args.into_iter().map(Data::words).collect())),
        ]);
        let request = Data::fields([("type", Data::words("request")), ("command", Data::words("runInTerminal")), ("arguments", arguments)]);
        self.own_back = Some(self.tell_editor(request));
        let (news, name) = (self.news.clone(), Path::new(&workshop).join(TERMINAL_NAME));
        std::thread::spawn(move || {
            let until = Instant::now() + OPENING;
            while Instant::now() < until {
                if let Ok(name) = std::fs::read_to_string(&name) {
                    let _ = news.send(News::Terminal(Some(name)));
                    return;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            let _ = news.send(News::Terminal(None));
        });
    }

    fn has_terminal(&mut self, name: Option<String>) {
        // The editor may say that it cannot, and time then runs out too.
        if self.launch.is_some() && !self.knows_program && self.own.is_empty() {
            self.prepare_gdb(name);
        }
    }

    /// Tells GDB of the program before the editor's breakpoints, which it could not place.
    // @spec EDITOR-020, EDITOR-030
    fn prepare_gdb(&mut self, terminal: Option<String>) {
        let mut commands = vec![
            format!("source {}", slashes(&self.of_built("views"))),
            format!("file {}", quoted(&self.of_built("program"))),
        ];
        if let Some((file, line)) = self.first_stop() {
            commands.push(format!("tbreak {}:{line}", quoted(&file)));
        }
        commands.extend(terminal.map(|name| format!("set inferior-tty {name}")));
        for command in commands {
            let arguments = Data::fields([("expression", Data::words(command)), ("context", Data::words("repl"))]);
            let request = Data::fields([("type", Data::words("request")), ("command", Data::words("evaluate")), ("arguments", arguments)]);
            let seq = self.tell_debugger(request);
            self.own.insert(seq);
        }
    }

    fn gdb_is_prepared(&mut self) {
        // What it is given takes the place of all that it has.
        let mut variables: Vec<(String, Data)> = std::env::vars_os().map(|(name, value)| (name.to_string_lossy().into_owned(), Data::words(value.to_string_lossy()))).collect();
        for (name, value) in self.variables() {
            variables.retain(|(known, _)| *known != name);
            variables.push((name, Data::words(value)));
        }
        self.launch = self.launch_with(vec![("env", Data::Fields(variables))]);
        self.knows_program = true;
        self.let_editor_go_on();
    }

    /// Has the editor send its breakpoints, once the debugger can place them.
    fn let_editor_go_on(&mut self) {
        if let Some(event) = self.initialized.take_if(|_| self.knows_program) {
            self.ready = true;
            self.tell_editor(event);
        }
    }

    fn from_debugger(&mut self, message: Data) {
        match text(&message, "type") {
            "response" => self.debugger_answers(message),
            "request" => {
                let known = digits(&message, "seq");
                let seq = self.tell_editor(message);
                self.asked_back.insert(seq, known);
            }
            _ => match text(&message, "event") {
                "initialized" => {
                    self.initialized = Some(message);
                    self.let_editor_go_on();
                }
                // Until the program runs, a debugger only tells of how it gets ready.
                "output" if !(self.ready && self.launched) || self.is_the_debuggers_own(&message) => {}
                "terminated" if self.terminated => {}
                name => {
                    self.terminated |= name == "terminated";
                    if matches!(name, "exited" | "terminated") && !self.is(Kind::Lldb) {
                        self.tell_later(message);
                    } else {
                        self.tell_editor(message);
                    }
                }
            },
        }
    }

    /// Some debuggers write lines of their own among what a program prints: GDB `Breakpoint 2 at
    /// 0x2c84: file a.lid, line 7.` for each breakpoint that an editor sets, and LLDB 20 `Process
    /// 71 exited with status = 0 (0x00000000)`.
    fn is_the_debuggers_own(&self, message: &Data) -> bool {
        let Some(body) = message.get("body") else { return false };
        let line = text(body, "output");
        let is_number = |word: &str| word.parse::<u32>().is_ok();
        if self.is(Kind::Lldb) {
            let end = line.strip_prefix("Process ").and_then(|rest| rest.split_once(" exited with status = "));
            return text(body, "category") == "console" && end.is_some_and(|(process, _)| is_number(process));
        }
        let rest = line.strip_prefix("Breakpoint ").and_then(|rest| rest.split_once(" at 0x"));
        rest.is_some_and(|(at, rest)| is_number(at) && rest.contains(": file ") && rest.contains(", line "))
    }

    /// GDB tells of the end by one way and of what the program printed by another, so that the
    /// last lines may come after it. An editor that has heard of the end takes no more.
    // @spec EDITOR-031
    fn tell_later(&self, message: Data) {
        let news = self.news.clone();
        std::thread::spawn(move || {
            std::thread::sleep(LAST_LINES);
            let _ = news.send(News::Ended(message));
        });
    }

    // @spec EDITOR-021, EDITOR-024
    fn debugger_answers(&mut self, message: Data) {
        let known = digits(&message, "request_seq");
        let went_well = message.get("success") == Some(&Data::Flag(true));
        if self.own.remove(&known) {
            if !went_well {
                let why = text(&message, "message").to_string();
                self.launch_fails(&format!("GDB could not open the program: {why}"));
            } else if self.own.is_empty() && self.launch.is_some() {
                self.gdb_is_prepared();
            }
            return;
        }
        let Some(asked) = self.asked.remove(&known) else { return };
        self.launched |= asked.command == "launch" && went_well;
        let mut message = with(message, "request_seq", number(&asked.seq));
        if let Some(body) = message.get("body").cloned().filter(|_| went_well) {
            message = with(message, "body", as_lidra(&asked.command, body));
        }
        self.tell_editor(message);
    }

    fn debugger_is_gone(&mut self) {
        self.debugger_ends();
        self.launch_fails("The debugger ended before the program started.");
        for (_, asked) in std::mem::take(&mut self.asked) {
            self.refuse(&asked.seq, &asked.command, "The debugger has ended.");
        }
        if !std::mem::replace(&mut self.terminated, true) {
            self.event("terminated", Data::Fields(vec![]));
        }
    }

    /// Has the debugger end the program and itself, and tells the editor when that is done.
    // @spec EDITOR-032
    fn disconnect(&mut self, message: &Data, heard: &Receiver<News>) {
        if self.debugger.is_some() {
            let arguments = Data::fields([("terminateDebuggee", Data::Flag(true))]);
            let known = self.tell_debugger(with(message.clone(), "arguments", arguments));
            let until = Instant::now() + ENDING;
            loop {
                match heard.recv_timeout(until.saturating_duration_since(Instant::now())) {
                    Ok(News::Debugger(Some(said))) if text(&said, "type") == "response" && digits(&said, "request_seq") == known => {
                        // It ends when nobody speaks to it, and may have more to say until then.
                        self.debugger.iter_mut().for_each(|debugger| debugger.to = None);
                    }
                    Ok(News::Debugger(Some(said))) => self.from_debugger(said),
                    Ok(News::Ended(message)) => {
                        self.tell_editor(message);
                    }
                    Ok(News::Debugger(None) | News::Editor(None)) | Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => break,
                    Ok(_) => {}
                }
            }
            self.debugger_ends();
        }
        self.answer(message, Data::Fields(vec![]));
    }

    /// Ends the debugger, which ends when nobody speaks to it, or else at once.
    fn debugger_ends(&mut self) {
        let Some(mut debugger) = self.debugger.take() else { return };
        drop(debugger.to.take());
        if !ends_in(&mut debugger.child, ENDING) {
            let _ = debugger.child.kill();
            let _ = debugger.child.wait();
        }
    }

    /// Ends all that this started. The build then removes what it made.
    // @spec EDITOR-032
    fn end(&mut self) {
        self.debugger_ends();
        if let Some(mut build) = self.build.take() {
            if let Some(mut to) = build.stdin.take() {
                let _ = writeln!(to, "{ENDED}");
            }
            // One that still builds sees this when it is done.
            if self.built.is_some() {
                ends_in(&mut build, ENDING);
            }
        }
    }
}

/// What the debugger answered, with values and places as Lidra shows them.
fn as_lidra(command: &str, body: Data) -> Data {
    match command {
        "initialize" => {
            // A restart would run the program as it was before the last change.
            // @spec EDITOR-006
            let Data::Fields(mut fields) = body else { return body };
            // Lidra has no exceptions, and the filters are for those of C++ and Ada.
            let not_for_lidra = ["supportsRestartRequest", "exceptionBreakpointFilters", "supportsSingleThreadExecutionRequests"];
            fields.retain(|(name, _)| !not_for_lidra.contains(&name.as_str()));
            Data::Fields(fields)
        }
        "stackTrace" => each(body, "stackFrames", frame),
        "variables" => each(body, "variables", |value| without_address(with_lidras_type(without_letters(value)), "value")),
        "evaluate" => without_address(with_lidras_type(without_letters(body)), "result"),
        "setVariable" | "setExpression" => without_address(with_lidras_type(body), "value"),
        _ => body,
    }
}

// @spec EDITOR-024
fn frame(mut frame: Data) -> Data {
    let path = frame.get("source").map_or("", |source| text(source, "path"));
    let is_of_runtime = !path.ends_with(".lid");
    if frame.get("column").is_none() {
        frame = with(frame, "column", number("0"));
    }
    if frame.get("line").is_none() {
        frame = with(frame, "line", number("0"));
    }
    if is_of_runtime { with(frame, "presentationHint", Data::words("subtle")) } else { frame }
}

/// To LLDB a text is a row of letters, which it would open.
// @spec EDITOR-022
fn without_letters(value: Data) -> Data {
    if text(&value, "type") == "Text" { with(value, "variablesReference", number("0")) } else { value }
}

/// GDB calls an `Item` a `struct Item *` and LLDB an `Item *`, since it stands somewhere else.
// @spec EDITOR-021
fn with_lidras_type(value: Data) -> Data {
    let written = text(&value, "type");
    let name = ["struct ", "union ", "enum "].iter().find_map(|kind| written.strip_prefix(kind)).unwrap_or(written);
    let name = name.trim_end_matches('*').trim_end();
    if name.is_empty() || name == written { value.clone() } else { with(value.clone(), "type", Data::words(name)) }
}

/// LLDB writes `0x00005555 "Tea"` where Lidra writes `"Tea"`.
// @spec EDITOR-021
fn without_address(value: Data, name: &str) -> Data {
    let written = text(&value, name);
    let rest = written.strip_prefix("0x").and_then(|rest| rest.split_once(' ')).filter(|(address, _)| address.chars().all(|digit| digit.is_ascii_hexdigit()));
    match rest.map(|(_, said)| Data::words(said)) {
        Some(said) => with(value, name, said),
        None => value,
    }
}

fn each(body: Data, name: &str, change: impl Fn(Data) -> Data) -> Data {
    let Some(Data::Items(items)) = body.get(name).cloned() else { return body };
    with(body, name, Data::Items(items.into_iter().map(change).collect()))
}

/// The first debugger that is there and speaks the protocol.
// @spec EDITOR-010, EDITOR-011
fn find() -> Result<Found, String> {
    let named = std::env::var(debug::NAMED).ok();
    let mut is_too_old = false;
    for debugger in named.as_deref().map_or(debug::FIRST.to_vec(), |one| vec![one]) {
        let Some(program) = in_path(debugger) else { continue };
        let found = if debug::is_lldb(debugger) {
            lldb_dap(debugger, &program).map(|program| Found { program, kind: Kind::Lldb })
        } else {
            kind_of_gdb(&program).map(|kind| Found { program, kind })
        };
        match found {
            Some(found) => return Ok(found),
            None => is_too_old = true,
        }
    }
    let installs = format!("  try: {}", debug::INSTALL);
    if is_too_old {
        return Err(format!("{TOO_OLD}\n{installs}"));
    }
    let wanted = named.as_deref().unwrap_or("GDB or LLDB");
    Err(format!("lidra debug starts {wanted}, which is not installed.\n{installs}"))
}

/// Which GDB this is, or nothing if it lacks what speaks the protocol, new in version 14.
fn kind_of_gdb(gdb: &Path) -> Option<Kind> {
    let mut command = Command::new(gdb);
    command.args(["-nx", "-batch", "-ex", "python import gdb.dap.server as own; print(hasattr(own, 'DeferredRequest'))"]);
    let told = command.stdin(Stdio::null()).output().ok().filter(|told| told.status.success())?;
    Some(if String::from_utf8_lossy(&told.stdout).contains("True") { Kind::Gdb } else { Kind::HastyGdb })
}

/// The part of LLDB that speaks the protocol. A system may install it under another name,
/// and always has it beside the real `lldb`.
fn lldb_dap(named: &str, program: &Path) -> Option<PathBuf> {
    if named.contains("lldb-dap") {
        return Some(program.to_path_buf());
    }
    let beside = std::fs::canonicalize(program).ok()?.with_file_name(format!("lldb-dap{}", std::env::consts::EXE_SUFFIX));
    if beside.is_file() {
        return Some(beside);
    }
    if let Some(found) = in_path("lldb-dap") {
        return Some(found);
    }
    let told = Command::new("xcrun").args(["-find", "lldb-dap"]).stdin(Stdio::null()).output().ok()?;
    let told = PathBuf::from(String::from_utf8_lossy(&told.stdout).trim());
    told.is_file().then_some(told)
}

/// Where a program is that is started by its name, or by its path.
fn in_path(name: &str) -> Option<PathBuf> {
    let name = if name.ends_with(std::env::consts::EXE_SUFFIX) { name.to_string() } else { format!("{name}{}", std::env::consts::EXE_SUFFIX) };
    if Path::new(&name).components().count() > 1 {
        return Some(PathBuf::from(name)).filter(|path| path.is_file());
    }
    let folders = std::env::var_os("PATH")?;
    std::env::split_paths(&folders).map(|folder| folder.join(&name)).find(|path| path.is_file())
}

/// Tells of a built program, and keeps it until nobody listens.
// @spec EDITOR-032
pub fn keep(workshop: &Workshop, program: &Path, checked: &Checked) -> Result<u8, String> {
    let views = workshop.0.join("lidra_views.py");
    // @spec EDITOR-022
    let opening = debug::VIEWS.replacen("OPENS = False", "OPENS = True", 1);
    std::fs::write(&views, opening).map_err(|why| format!("Lidra could not write {}: {why}", views.display()))?;
    let world = &checked.world;
    let Some(main) = world.main() else { return Err("There is no main to run.".into()) };
    let takes = |name: &str| main.params.iter().any(|param| world.name(&param.of) == name);
    let opens_on = if takes("Screen") { layers::chosen(world).first().copied().unwrap_or_default() } else { "" };
    let first = main.tree.body.lines.first().map_or(main.tree.name.span, |line| line.span);
    let file = &world.files.0[first.file as usize];
    let path = file.folder.join(Path::new(&file.name).file_name().unwrap_or_default());
    let path = std::path::absolute(&path).unwrap_or(path);
    let told = Data::fields([
        (BUILT, Data::Flag(true)),
        ("workshop", Data::words(workshop.0.to_string_lossy())),
        ("program", Data::words(program.to_string_lossy())),
        ("views", Data::words(views.to_string_lossy())),
        ("asks", Data::Flag(takes("Terminal"))),
        ("opens_on", Data::words(opens_on)),
        ("file", Data::words(path.to_string_lossy())),
        ("line", number(&file.place(first.start as usize).0.to_string())),
    ]);
    // An editor may stop all that it started at once, and somebody has to put things away.
    outlive_a_stop();
    crate::say(&told.write());
    // It is told of the debugger, and that this has ended. Without the second, nobody is left
    // to end it.
    let told = std::io::read_to_string(std::io::stdin()).unwrap_or_default();
    let told: Vec<&str> = told.lines().collect();
    if let [debugger] = told[..] {
        let _ = stopping(debugger).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
    Ok(0)
}

#[cfg(unix)]
fn outlive_a_stop() {
    extern "C" {
        fn signal(number: i32, does: usize) -> usize;
    }
    const SIGHUP: i32 = 1;
    const SIGTERM: i32 = 15;
    const SIG_IGN: usize = 1;
    debug::ignore_ctrl_c();
    for number in [SIGHUP, SIGTERM] {
        // It only notes what is to happen.
        unsafe { signal(number, SIG_IGN) };
    }
}

#[cfg(windows)]
fn outlive_a_stop() {
    debug::ignore_ctrl_c();
}

/// Stops a program by its number, however busy it is.
fn stopping(number: &str) -> Command {
    let mut command = Command::new(if cfg!(windows) { "taskkill" } else { "kill" });
    command.args(if cfg!(windows) { ["/F", "/T", "/PID"].as_slice() } else { &["-KILL"] }).arg(number);
    command
}

/// Names the terminal that this runs in, and holds it for as long as the folder is there.
// @spec EDITOR-030
pub fn hold_terminal(folder: &Path) -> Result<(), String> {
    let name = terminal().ok_or("There is no terminal here.")?;
    debug::ignore_ctrl_c();
    // It takes its name when it is whole, since somebody waits for it.
    let part = folder.join(format!("{TERMINAL_NAME}.part"));
    let told = std::fs::write(&part, name).and_then(|()| std::fs::rename(&part, folder.join(TERMINAL_NAME)));
    told.map_err(|why| format!("Lidra could not write to {}: {why}", folder.display()))?;
    while folder.exists() {
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

#[cfg(unix)]
fn terminal() -> Option<String> {
    extern "C" {
        fn ttyname(file: i32) -> *const std::ffi::c_char;
    }
    // It gives letters of its own that stay until it is asked again, and nothing else asks.
    let name = unsafe { ttyname(0) };
    if name.is_null() {
        return None;
    }
    Some(unsafe { std::ffi::CStr::from_ptr(name) }.to_string_lossy().into_owned())
}

#[cfg(windows)]
fn terminal() -> Option<String> {
    None
}

/// The program that this is.
fn own_path() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|why| format!("Lidra could not find itself: {why}"))
}

/// Tells of each message that comes, and of the end.
fn listen(from: impl Read + Send + 'static, news: Sender<News>, what: fn(Option<Data>) -> News) {
    std::thread::spawn(move || {
        let mut from = BufReader::new(from);
        while let Some(message) = read(&mut from) {
            if news.send(what(Some(message))).is_err() {
                return;
            }
        }
        let _ = news.send(what(None));
    });
}

/// Reads one message: lines about it, an empty line, and as many bytes as they say.
fn read(from: &mut impl BufRead) -> Option<Data> {
    let mut size = 0;
    loop {
        let mut line = String::new();
        if from.read_line(&mut line).ok()? == 0 {
            return None;
        }
        match line.trim_end().split_once(':') {
            Some((name, value)) if name.eq_ignore_ascii_case("content-length") => size = value.trim().parse().ok()?,
            None if line.trim().is_empty() && size > 0 => break,
            _ => {}
        }
    }
    let mut body = Vec::new();
    from.take(size).read_to_end(&mut body).ok()?;
    Data::read(&String::from_utf8_lossy(&body))
}

fn write(to: &mut impl Write, message: &Data) -> std::io::Result<()> {
    let body = message.write();
    write!(to, "Content-Length: {}\r\n\r\n{body}", body.len())?;
    to.flush()
}

/// Gives each line of what a program prints, until nobody wants more.
fn lines_of(from: Option<impl Read>, mut tell: impl FnMut(String) -> bool) {
    let Some(from) = from else { return };
    let mut from = BufReader::new(from);
    let mut line = Vec::new();
    while from.read_until(b'\n', &mut line).is_ok_and(|size| size > 0) {
        if !tell(String::from_utf8_lossy(&line).into_owned()) {
            return;
        }
        line.clear();
    }
}

fn ends_in(child: &mut Child, time: Duration) -> bool {
    let until = Instant::now() + time;
    loop {
        match child.try_wait() {
            Ok(None) if Instant::now() < until => std::thread::sleep(Duration::from_millis(10)),
            Ok(None) => return false,
            _ => return true,
        }
    }
}

fn text<'d>(of: &'d Data, name: &str) -> &'d str {
    of.get(name).and_then(Data::text).unwrap_or_default()
}

/// A number of the message as it was written.
fn digits(of: &Data, name: &str) -> String {
    match of.get(name) {
        Some(Data::Number(digits)) => digits.clone(),
        _ => "0".into(),
    }
}

fn number(digits: &str) -> Data {
    Data::Number(digits.to_string())
}

fn as_text(value: &Data) -> Option<String> {
    match value {
        Data::Words(text) => Some(text.clone()),
        Data::Null => None,
        other => Some(other.write()),
    }
}

/// The same with this field, in the place of one that had its name.
fn with(of: Data, name: &str, value: Data) -> Data {
    let Data::Fields(mut fields) = of else { return Data::Fields(vec![(name.to_string(), value)]) };
    match fields.iter_mut().find(|(known, _)| known == name) {
        Some((_, old)) => *old = value,
        None => fields.push((name.to_string(), value)),
    }
    Data::Fields(fields)
}

fn first_line(of: &str) -> &str {
    of.lines().next().unwrap_or_default()
}

/// A path as both debuggers read it, in quotes, where \ and " have another meaning.
fn quoted(path: &str) -> String {
    format!("\"{}\"", slashes(path).replace('\\', "\\\\").replace('"', "\\\""))
}

fn slashes(path: &str) -> String {
    if cfg!(windows) { path.replace('\\', "/") } else { path.to_string() }
}
