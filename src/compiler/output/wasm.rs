//! Builds a program as WebAssembly, and says why one cannot be.

use crate::compiler::output::build::Workshop;
use crate::compiler::output::Program;
use crate::compiler::check::checker::Checked;
use crate::languages::js::compiled::{self, Compiled};
use crate::languages::imports::libraries::Libraries;
use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::source::Span;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// What WebAssembly is built for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Target {
    /// One file, for hosts with a command line.
    CommandLine,
    /// A folder that a web host gives out, or the tests of a program.
    Page,
    /// An app that a phone installs, which is machine code and not WebAssembly.
    Phone,
}

/// What `lidra check` calls each, and `project.lid` too.
pub const TARGETS: [(&str, Target); 2] = [("page", Target::Page), ("wasm", Target::CommandLine)];

pub const HOST: &str = include_str!("../../library/native/wasm/host.h");
pub const TASKS: &str = include_str!("../../library/native/wasm/tasks.h");
pub const SETJMP: &str = include_str!("../../library/native/wasm/setjmp.c");

/// How `setjmp` works there: as an exception that the host catches.
pub const JUMPS: [&str; 3] = ["-mexception-handling", "-mllvm", "-wasm-enable-sjlj"];

/// What WebAssembly's C library leaves to those who ask for it.
pub const EMULATED: [&str; 4] = ["SIGNAL", "MMAN", "PROCESS_CLOCKS", "GETPID"];

/// Clang for WebAssembly: the WASI SDK's, where there is one, and else the usual one.
pub fn clang() -> Command {
    let own = std::env::var_os("WASI_SDK_PATH").map(|home| PathBuf::from(home).join("bin/clang"));
    let mut command = Command::new(own.unwrap_or_else(|| "clang".into()));
    command.arg("--target=wasm32-wasi");
    command
}

/// How to get what builds WebAssembly.
// @spec WASM-007
fn install() -> &'static str {
    if cfg!(target_os = "macos") || cfg!(windows) {
        "install the WASI SDK, and set WASI_SDK_PATH to its folder"
    } else {
        "sudo apt install lld wasi-libc libclang-rt-dev-wasm32, or set WASI_SDK_PATH to the folder of a WASI SDK"
    }
}

/// Runs Clang, and says what it says or what is missing.
pub fn done(mut command: Command, about: &str) -> Result<(), String> {
    let missing = |more: String| format!("what builds WebAssembly is not all here{more}\n  try: {}", install());
    let done = command.output().map_err(|_| missing(String::new()))?;
    if done.status.success() {
        return Ok(());
    }
    let says = String::from_utf8_lossy(&done.stderr);
    let first = says.lines().find(|line| line.contains("error:")).unwrap_or_default();
    if ["file not found", "cannot open", "unable to execute", "No such file", "unable to create target"].iter().any(|sign| first.contains(sign)) {
        return Err(missing(format!(": {}", first.split_once("error: ").map_or(first, |(_, what)| what))));
    }
    Err(format!("Clang could not build {about} for WebAssembly. That is a fault in Lidra or its setup, not in your file.\n{}", says.trim_end()))
}

/// The files of a page that are the same for every program.
const PAGE: [(&str, &str); 7] = [
    ("page.js", include_str!("../../library/native/screens/page/page.js")),
    ("page.css", include_str!("../../library/native/screens/page/page.css")),
    ("frame.html", include_str!("../../library/native/screens/page/frame.html")),
    ("host.js", include_str!("../../library/native/wasm/host.js")),
    ("worker.js", include_str!("../../library/native/wasm/worker.js")),
    ("files.js", include_str!("../../library/native/wasm/files.js")),
    ("zones.js", include_str!("../../library/native/wasm/zones.js")),
];
pub const TURNS: &str = include_str!("../../library/native/wasm/turns.js");

fn write(path: &Path, what: impl AsRef<[u8]>) -> Result<(), String> {
    fs::write(path, what).map_err(|why| format!("Lidra could not write {}: {why}", path.display()))
}

/// Writes what C for WebAssembly includes in place of its system's own.
pub fn headers(folder: &Path) -> Result<(), String> {
    write(&folder.join("host.h"), HOST)?;
    write(&folder.join("tasks.h"), TASKS)?;
    // The WASI SDK has headers of these names too.
    write(&folder.join("pthread.h"), "#include \"host.h\"\n")?;
    write(&folder.join("setjmp.h"), "#include \"host.h\"\n")
}

/// Compiles C for WebAssembly, and gives the program's path. For the command line it has
/// one task, and in a page as many as it likes.
// @spec WASM-001
pub fn compile(workshop: &Workshop, code: &Program, libraries: &Libraries, compiled: Option<&Compiled>, on: Target) -> Result<PathBuf, String> {
    let alone = on == Target::CommandLine;
    let mut inside = libraries.inside(on)?;
    if let Some(compiled) = compiled {
        inside.extend(compiled.parts()?);
    }
    linked(workshop, code, alone, (!alone).then_some("-Wl,--export=__stack_pointer").as_slice(), inside)
}

/// Compiles the C of a library that JavaScript calls, and gives the file's path.
// @spec CALLED-003
pub fn library(workshop: &Workshop, code: &Program, libraries: &Libraries) -> Result<PathBuf, String> {
    linked(workshop, code, true, &["-mexec-model=reactor", "-Wl,--export=malloc,--export=free"], libraries.inside(Target::CommandLine)?)
}

/// What the host calls in a page's program whose libraries run functions of it.
const FOR_LIBRARIES: [&str; 2] = ["lidra_lent", "lidra_unlent"];

fn linked(workshop: &Workshop, code: &Program, alone: bool, how: &[&str], inside: Vec<String>) -> Result<PathBuf, String> {
    let folder = &workshop.0;
    let with = |speed: &str| {
        let mut command = clang();
        command.args(["-std=c11", speed, "-w", "-ffp-contract=off", "-fno-math-errno", "-D_WASI_EMULATED_SIGNAL"]).args(JUMPS).args(alone.then_some("-DLIDRA_ALONE")).arg("-I").arg(folder);
        command
    };
    let built = |from: &Path, speed: &str| {
        let mut command = with(speed);
        let to = from.with_extension("o");
        command.arg("-c").arg("-o").arg(&to).arg(from);
        done(command, if speed == "-O0" { "a part of Lidra" } else { "this" })?;
        Ok::<_, String>(to)
    };
    let compile = |name: &str, code: &str, speed: &str| {
        let from = folder.join(name);
        write(&from, code)?;
        built(&from, speed)
    };
    // Libraries of C, Rust and Go are for Clang.
    let program = folder.join("program.wasm");
    let reached = if code.lends { &FOR_LIBRARIES[..] } else { &[] };
    if inside.is_empty() && code.link_inside(&folder.join("wasm.c"), &program, reached)? {
        return Ok(program);
    }
    headers(folder)?;
    let mut parts = code.source(&folder.join("wasm.c"), with("-O2"), &|command| done(command, "this"))?;
    parts[0] = built(&parts[0], "-O2")?;
    parts.push(compile("setjmp.c", SETJMP, "-O0")?);
    if !alone {
        parts.push(compile("tasks.c", include_str!("../../library/native/wasm/tasks.c"), "-O2")?);
    }
    let mut link = clang();
    // Node 22 now and then ends with a fault of its own where the memory starts above 64 MB.
    link.args(["-Wl,--strip-debug,--stack-first,-z,stack-size=33554432", "-o"]).arg(&program).args(&parts).args(how).args(["-lm", "-lwasi-emulated-signal", "-lc-printscan-long-double"]);
    link.args(reached.iter().map(|name| format!("-Wl,--export={name}")));
    let inside_is_empty = inside.is_empty();
    if !inside_is_empty {
        link.args(inside).args(EMULATED.map(|what| format!("-lwasi-emulated-{}", what.to_lowercase().replace('_', "-"))));
    }
    if let (Some(ready), true) = (&code.ready, inside_is_empty) {
        ready.hold_link(&link, &parts, &program)?;
    }
    done(link, "this")?;
    Ok(program)
}

/// How to run tests in Node, and whether it lets tasks wait there.
// @spec WASM-012
pub fn node(workshop: &Workshop) -> Result<(Vec<String>, bool), String> {
    write(&workshop.0.join("turns.js"), TURNS)?;
    write(&workshop.0.join("package.json"), "{\"private\": true, \"type\": \"module\"}")?;
    let host = workshop.0.join("tests.mjs");
    write(&host, include_str!("../../library/native/wasm/tests.mjs"))?;
    // Node 24 can suspend a call when asked to, and later ones do by themselves.
    let asks = "--experimental-wasm-jspi";
    let can = |more: &[&str]| Command::new("node").args(more).args(["-p", "'Suspending' in WebAssembly"]).output().ok().filter(|done| done.status.success()).map(|done| done.stdout.starts_with(b"true"));
    let usual = can(&[]).ok_or("--wasm runs the tests in Node, and there is none here.\n  try: install Node 22 or later from nodejs.org")?;
    let asked = !usual && can(&[asks]) == Some(true);
    // Node 22 ends with a fault of its own where it collects memory in a quick call to its system.
    let words = ["node", "--no-warnings", "--no-turbo-fast-api-calls"].into_iter().chain(asked.then_some(asks)).map(String::from);
    Ok((words.chain([host.display().to_string()]).collect(), usual || asked))
}

/// Writes the folder of a page: its own files, the program, and what the program packs.
// @spec WASM-002, WASM-020, WASM-027
pub fn page(program: &Path, checked: &Checked, libraries: &Libraries, folder: &Path) -> Result<(), String> {
    let world = &checked.world;
    let make = |folder: &Path| fs::create_dir_all(folder).map_err(|why| format!("Lidra could not make {}: {why}", folder.display()));
    make(folder)?;
    let name = world.trees[1].module.as_ref().map_or("Lidra", |module| module.name.text.as_str());
    let reaches = world.main().is_some_and(|main| main.params.iter().any(|param| world.name(&param.of) == "Network"));
    let mut index = include_str!("../../library/native/wasm/index.html").to_string();
    if libraries.on_page().is_some() {
        // What runs on the page may reach what it likes, and bring no other code.
        // @spec WEBJS-030
        let from = index.find("default-src").unwrap_or_default();
        let to = from + index[from..].find('"').unwrap_or_default();
        index.replace_range(from..to, "default-src 'self' http: https: data: blob:; script-src 'self' 'wasm-unsafe-eval'; worker-src 'self' blob:; style-src 'self' 'unsafe-inline' http: https:; connect-src 'self' http: https: ws: wss: data: blob:; base-uri 'none'; form-action 'none'");
    }
    write(&folder.join("index.html"), index.replace("NAME", name).replace("REACHES", if reaches { " http: https:" } else { "" }))?;
    for (name, code) in PAGE.iter().chain(&[("turns.js", TURNS)]) {
        write(&folder.join(name), crate::compiler::output::emit::without_remarks(code))?;
    }
    fs::copy(program, folder.join("program.wasm")).map_err(|why| format!("Lidra could not write in {}: {why}", folder.display()))?;
    crate::languages::js::webjs::into_page(libraries.scripts(checked, false), libraries.on_page(), folder)?;
    // What an earlier build packed may be packed no more.
    let packed = folder.join("file");
    for old in fs::read_dir(&packed).into_iter().flatten().flatten() {
        let _ = fs::remove_file(old.path());
    }
    for (at, path) in world.packed.iter().enumerate().filter(|(at, _)| world.holds_packed(*at)) {
        make(&packed)?;
        let ending = path.extension().unwrap_or_default().to_string_lossy();
        write(&packed.join(format!("{at}.{ending}")), fs::read(path).unwrap_or_default())?;
    }
    Ok(())
}

/// Something that keeps a program from being built so.
pub struct Bar {
    span: Span,
    /// What it is, in a few words.
    short: String,
    /// The whole of it, and what to do.
    says: String,
    try_: Option<String>,
}

impl Bar {
    pub fn problem(&self) -> Problem {
        let problem = Problem::new(self.span, &self.says);
        match &self.try_ {
            Some(what) => problem.note(what),
            None => problem,
        }
    }
}

/// What stands in the way of building a program so, each at its line.
// @spec WASM-004, WASM-005
pub fn bars(checked: &Checked, libraries: &Libraries, on: Target, path: &Path) -> Vec<Bar> {
    let world = &checked.world;
    let mut found = Vec::new();
    let mut bar = |span: Span, short: &str, says: String, try_: Option<String>| found.push(Bar { span, short: short.into(), says, try_ });
    let phone = on == Target::Phone;
    let (what, alone) = match on {
        Target::Page => ("a web page", false),
        Target::Phone => ("an app on a phone", false),
        Target::CommandLine => ("a .wasm file for the command line", true),
    };
    let params = world.main().into_iter().flat_map(|main| main.params.iter().zip(&main.tree.params));
    let mut drawn = false;
    for (param, written) in params {
        let span = written.name.span;
        match world.name(&param.of).as_str() {
            "Screen" if alone => bar(span, "it has a Screen", format!("{what} has no Screen"), Some(format!("try: lidra build {} --page", path.display()))),
            "Screen" => drawn = true,
            "Network" if alone => bar(span, "it reaches the network", format!("{what} cannot reach the network yet"), None),
            "Programs" => bar(span, "it starts other programs", format!("{what} cannot start other programs"), None),
            "Agents" => bar(span, "it serves agents", format!("{what} cannot serve agents"), None),
            _ => {}
        }
    }
    if let (false, false, Some(main)) = (alone, drawn, world.main()) {
        bar(main.tree.name.span, "it has no Screen", format!("{what} shows a Screen, and this program has none"), (!phone).then(|| format!("try: lidra build {} --wasm", path.display())));
    }
    // @spec PHONE-007
    if phone && drawn && !crate::compiler::check::screens::layers::chosen(world).contains(&"phone") {
        bar(world.trees[1].module.as_ref().map_or(Span::default(), |module| module.span), "it does not list phone", "this app does not say that it runs on a phone".into(), Some("try: add phone to its layers, after on".into()));
    } else if on == Target::Page && drawn && !crate::compiler::check::screens::layers::chosen(world).contains(&"page") {
        let (short, says) = if crate::compiler::check::screens::layers::chosen(world) == ["terminal"] { ("it draws in the terminal alone", "this app says that it runs on the terminal alone") } else { ("it does not list page", "this app does not say that it runs on a page") };
        bar(world.trees[1].module.as_ref().map_or(Span::default(), |module| module.span), short, says.into(), Some("try: add page to its layers".into()));
    }
    for id in world.reached() {
        for (span, met) in &world.functions[id].meets {
            match world.functions[*met].name.as_str() {
                "make_queue" if alone => bar(*span, "it has a Queue", format!("in {what}, tasks run one after another, so a Queue would never be read"), None),
                "Network.connect" if phone => bar(*span, "it holds a line open", format!("{what} cannot hold a line open yet"), None),
                "Network.serve" => bar(*span, "it answers requests", format!("nobody can send requests to {what}"), None),
                _ => {}
            }
        }
    }
    // @spec PHONE-008
    for (span, name) in libraries.in_machine_code(checked).into_iter().filter(|_| phone) {
        bar(span, &format!("{name} is not built for phones"), format!("{name} is in machine code, which Lidra does not build for phones yet"), None);
    }
    for (span, name, why) in libraries.left_outside(checked).into_iter().filter(|_| !phone) {
        let (why, more) = why.split_once("\n  ").map_or((why.as_str(), None), |(why, more)| (why, Some(more.to_string())));
        bar(span, &format!("{name} cannot be sealed"), format!("{name} cannot be a part of {what}, since {why}"), more);
    }
    for (span, name) in libraries.in_javascript(checked).into_iter().filter(|_| phone) {
        bar(span, &format!("{name} is a JavaScript library"), format!("{name} is a JavaScript library, and {what} has nothing to run it"), None);
    }
    for (span, name, needs) in libraries.with_engines(checked).into_iter().filter(|(_, _, needs)| *needs != "Node") {
        bar(span, &format!("{name} needs {needs}"), format!("{name} needs {needs}, which {what} does not have"), None);
    }
    // To look at libraries takes a moment, so it is done where nothing else is in the way.
    // @spec WEBJS-001, WEBJS-040
    if let (true, Some(scripts)) = (found.is_empty(), libraries.scripts(checked, false)) {
        let bars = if alone { compiled::bars(&scripts) } else { crate::languages::js::webjs::bars(&scripts) };
        found.extend(bars.into_iter().map(|(span, short, says)| Bar { span, short, says, try_: None }));
    }
    found
}

/// What a program can be built as, and what stands in the way of the rest.
// @spec WASM-004, SYS-030
pub fn summary(checked: &Checked, libraries: &Libraries, path: &Path) -> String {
    let Some(main) = checked.world.main() else { return String::new() };
    let files = checked.world.files;
    let missing: Vec<_> = crate::shared::names::SYSTEMS.iter().map(|(system, _)| (*system, libraries.not_there(checked, system, path))).collect();
    let mut line = "\nnative: yes.".to_string();
    let mut advice = String::new();
    if missing.iter().any(|(_, not)| !not.is_empty()) {
        let fine: Vec<&str> = missing.iter().filter(|(_, not)| not.is_empty()).map(|(system, _)| *system).collect();
        line = format!("\nnative: {}.", fine.join(", "));
    }
    for (system, not) in &missing {
        let Some((span, name)) = not.first() else { continue };
        let more = if not.len() > 1 { format!(" and {} more", not.len() - 1) } else { String::new() };
        line += &format!(" not {system}: {name} is not there ({}:{}){more}.", files.of(*span).name, files.line(*span));
    }
    let drawn = main.params.iter().any(|param| checked.world.name(&param.of) == "Screen");
    for (name, on) in TARGETS.into_iter().chain(drawn.then_some(("phone", Target::Phone))) {
        let bars = bars(checked, libraries, on, path);
        let Some(first) = bars.first() else {
            line += &format!(" {name}: yes.");
            // @spec WEBJS-043
            let untested = if on == Target::CommandLine { libraries.untested_scripts(checked) } else { vec![] };
            if !untested.is_empty() {
                advice = format!("\nNo test calls {}, and not every call of a compiled library works.\n  try: add a test that calls it, and run lidra test {} --wasm", untested.join(" or "), path.display());
            }
            continue;
        };
        // What `main` is given is plain to see.
        let line_of = |span: Span| (span.file, files.line(span));
        let at = if line_of(first.span) != line_of(main.tree.name.span) { format!(" ({}:{})", files.of(first.span).name, files.line(first.span)) } else { String::new() };
        let more = if bars.len() > 1 { format!(" and {} more", bars.len() - 1) } else { String::new() };
        line += &format!(" {name}: no, {}{at}{more}.", first.short);
    }
    line + &advice
}
