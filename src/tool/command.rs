//! Which command was typed after `lidra`, and what it runs.

use crate::compiler::ast::problem;
use crate::compiler::ast::source;
use crate::compiler::ast::tree;
use crate::compiler::check::checker;
use crate::compiler::check::intent;
use crate::compiler::check::screens::layers;
use crate::compiler::check::tests::places;
use crate::compiler::check::typed;
use crate::compiler::check::types::parts;
use crate::compiler::check::world;
use crate::compiler::output::build;
use crate::compiler::output::emit;
use crate::compiler::output::wasm;
use crate::languages::c::clang;
use crate::languages::called;
use crate::languages::imports::libraries;
use crate::languages::imports::lidra::packs;
use crate::languages::imports::packages;
use crate::languages::imports::unsure;
use crate::tool::add;
use crate::tool::breaks;
use crate::tool::changed;
use crate::tool::cover;
use crate::tool::editor;
use crate::tool::mcp;
use crate::tool::options;
use crate::tool::prove;
use crate::tool::publish;
use crate::tool::recordings;
use crate::tool::report;
use crate::tool::saved;
use crate::tool::speed;
use crate::tool::upgrade;
use crate::tool::watch;
use crate::{say, Stop, LIBRARY, TESTS};
use super::build::{self as builds, bars_where_it_must_build};
use super::load::{load, name_of, purposes};
use build::Workshop;
use emit::Emitter;
use libraries::Libraries;
use options::Options;
use problem::{show, Problem};
use source::{File, Files, Span};
use std::fs;
use std::io::Write;
use std::path::Path;
use wasm::Target;

const COMMANDS: &str = "\
lidra check file.lid   checks the file and runs the tests a change could affect
                         (--all runs every test)
lidra test file.lid    does the same, and fails if a rule has no test
                         (--all runs every test, and words after the file only the
                         tests of that rule, or with those words on their first line)
    --watch              runs again what each saved change affects, until stopped
    --race               looks for races: many new orders of a test's tasks
                         (--orders 100000 says how many), and libraries watched
    --wasm               runs them as WebAssembly too, and says which differ
    --order 3            tries only that order of a test's tasks
    --tries 100000       tries that many values, and new ones, for each `for any`
    --limit 60.seconds   stops a test after that long, not after 10 seconds
    --save name          writes that saved result anew
    --junit report.xml   writes a report that build servers read
    --lines 90           fails if tests run less than that share of the lines
    --branches 80        the same for branches: each way that a line can go
lidra cover file.lid   runs the tests, then lists what they never run, code that
                         keeps a rule first
    --changed            only lines that differ from the main branch
    --break              breaks one line at a time that keeps a rule or changed, in a
                         copy, and lists those that no test notices (--all: any line)
    --page               writes it as a page too, with the code
    --lcov file          writes it in the format that editors and build servers read
lidra run file.lid     checks the file, then runs the program, which is given any
                         words after the file's name (--on terminal, page,
                         window, phone, lines or web picks where an app runs, right
                         after that name, and --phone name after phone says which)
lidra debug file.lid   runs the program in GDB or LLDB, which then stops at its lines
                         and shows its values; words after the name are for it
lidra debug --editor   does the same for VS Code, Zed, Neovim and other editors, which
                         start it themselves
lidra build file.lid   checks the file, then writes beside it what the builds line in
                         project.lid lists, or a program for this computer
    --native             writes only a program for this computer
    --sign               the same, signed with your certificate for macOS or Windows
    --debug              the same, with the lines and names that a debugger shows,
                         which run and test always keep
    --page               writes a folder that any web host can show as a page
    --wasm               writes one .wasm file for the command line of any system
    --android            writes an app that Android phones install
lidra export file.lid js
                         writes a package with what the file exports, for another
                         language: c, js, python, java, rust or go
lidra draw file.lid    shows the app's first screen in rows of characters
                         (--columns 80 and --rows 24 say how large)
lidra intent file.lid  checks the file, then shows its goals, rules and choices,
                         and the code and tests behind them
lidra speed file.lid   times each speed in it, beside its last time here
lidra record file.lid name
                         runs the tests that use the recording of that name with
                         the real service, and keeps what it says in recordings
lidra add js name        adds a package of another language to project.lid, in its
                         newest version (or the one written after its name)
lidra add c name 1.2 from address
                         adds a C library from its source: an https address or a
                         folder (or only: from system)
lidra add rust name features more
                         adds a Rust package with its optional part of that name
lidra add lidra ann/colors
                         adds a package written in Lidra, from github.com/ann/colors
                         (or, with from after it, from a folder or an address)
lidra find words         lists packages written in Lidra on GitHub that fit
lidra remove js name     takes it out again
lidra update             lists newer versions, and with js name takes the newest
lidra publish            checks the package of this folder, and shows what a new
                         version changes for others. It sends nothing
    --now                publishes that version, which nobody can undo
    --withdraw 1.3.0 \"why\"
                         writes that nobody should take that version any more
lidra typings            lists what the typings of libraries are not sure about, and
                         with js name what may settle it
lidra mcp                offers guide, intent, check, test and run to an AI app that
                         starts it in this folder and speaks MCP
lidra guide              teaches Lidra in one page
lidra guide js name      shows what a library offers, or one function of it with
                         that function's name after it
lidra guide lidra name   shows what a package written in Lidra offers
lidra guide word         shows a type, element, error or example, such as List,
                         Button or word_count
lidra guide tests        shows how to mock services, and what no test runs
lidra guide packages     shows how to use and make a package written in Lidra
lidra guide typings      shows how to settle what typings are not sure about
lidra version            prints the version of Lidra
lidra upgrade            puts the newest version in this one's place";

#[derive(PartialEq)]
pub enum Command {
    Check(Options),
    Test(Options),
    Cover(Options),
    Run,
    /// As what the project's file lists.
    BuildListed,
    /// As WebAssembly or for phones, or else as a native program.
    Build(Option<Target>),
    /// For another language to call.
    Export(called::Language),
    /// As a native program that carries its author's name.
    Signed,
    /// A build that a debugger can show.
    Debugged,
    /// The same, run in a debugger.
    Debug,
    /// The same, kept for a debugger that an editor asks for.
    DebugInEditor,
    Intent,
    Draw { columns: u32, rows: u32 },
    Record,
    Speed,
}

// @spec TOOL-004, TOOL-040, TOOL-041, TOOL-042
pub fn lidra(args: &[String]) -> Result<u8, Stop> {
    if let Some(code) = without_a_program(args)? {
        return Ok(code);
    }
    let (command, path, given) = understand(args)?;
    if let Command::Test(Options { watch: true, .. }) = command {
        watch::watch(path, args);
    }
    // @spec TEST-002
    if let Some(start) = path.strip_suffix(TESTS) {
        let word = args[0].as_str();
        return Err(format!("{} holds the tests of {}.lid, which are run with it: lidra {word} {start}.lid", name_of(path), name_of(start)).into());
    }
    let mut files = Files::default();
    files.0.push(File::new("core.lid".into(), LIBRARY.into()));
    let (mut trees, mut libraries) = load(path, &mut files, matches!(command, Command::Check(_)), matches!(command, Command::Test(Options { race: true, .. })), clang::For {
        fast: matches!(command, Command::BuildListed | Command::Build(_) | Command::Speed),
        wasm: matches!(&command, Command::Check(_) | Command::Export(_) | Command::Build(Some(_)) | Command::Test(Options { wasm: true, .. })) || command == Command::Run && given.starts_with(&["--on".into(), "web".into()]),
        listed: command == Command::BuildListed,
    })?;
    if command == Command::Run {
        let name = trees[1].module.as_ref().map_or("", |module| module.name.text.as_str());
        let asked = given.first().is_some_and(|on| on == "--on") || std::env::var_os("LIDRA_ON").is_some_and(|on| !on.is_empty());
        // @spec PKG-047
        if !asked && libraries.builds(name) == ["page"] {
            layers::ask_for(&mut trees, &["--on".into(), "page".into()]);
        } else {
            layers::ask_for(&mut trees, given);
        }
    }
    // @spec PUB-013
    if std::env::var_os(packs::ONLY_SEALED).is_some() && !libraries.all_sealed(&trees) {
        return Ok(0);
    }
    let purposes = purposes(&files, &trees);
    let stop_if_any = |problems: Vec<Problem>| {
        if problems.is_empty() { Ok(()) } else { Err(Stop::Problems(show(&files, problems, &purposes))) }
    };

    let (mut checked, mut problems) = checker::check(&files, &trees);
    problems.extend(missing_main(&command, &checked.world));
    if command != Command::Record {
        problems.extend(std::mem::take(&mut checked.unrecorded));
    }
    if problems.is_empty() {
        problems = libraries.missing(&checked);
        problems.extend(libraries.look_at_page(&checked));
        problems.extend(packs::problems_of_offer(&checked.world, libraries.packages()));
    }
    if problems.is_empty() {
        problems = libraries.settle(&checked)?;
    }
    let screen = typed::Type::Made(checked.world.known.screen, vec![]);
    let drawn = checked.world.main().is_some_and(|main| main.params.iter().any(|param| param.of == screen));
    // @spec WASM-003
    let on = match (&command, given) {
        (Command::Build(on), _) => *on,
        (Command::Run, [on, web, ..]) if drawn && on == "--on" && web == "web" => Some(Target::Page),
        (Command::Run, [on, phone, ..]) if drawn && on == "--on" && phone == "phone" => Some(Target::Phone),
        _ => None,
    };
    if let (true, Some(on)) = (problems.is_empty(), on) {
        problems = wasm::bars(&checked, &libraries, on, Path::new(path)).iter().map(wasm::Bar::problem).collect();
    }
    if problems.is_empty() && matches!(command, Command::Check(_) | Command::Test(_)) {
        problems = bars_where_it_must_build(&checked, &libraries, drawn, path);
    }
    let program = checked.world.trees[1].module.as_ref().map_or("", |module| module.name.text.as_str());
    let (kinds, elsewhere) = match command {
        Command::BuildListed => builds::listed(&libraries, program),
        Command::Build(on) => (vec![on], vec![]),
        // @spec PKG-048
        Command::Signed | Command::Debugged => (vec![None], vec![]),
        _ => (vec![], vec![]),
    };
    if problems.is_empty() && command == Command::BuildListed {
        // @spec PKG-044
        if kinds.is_empty() {
            return Err(Stop::Problems(format!("{} lists only {}, and this is {}, so there is nothing to build here.\n  try: lidra build {path} --native\n", packages::FILE, packs::and(&elsewhere), packages::HERE)));
        }
        problems = kinds.iter().flatten().flat_map(|on| builds::bars_of(*on, &checked, &libraries, path)).collect();
    }
    let mut surface = None;
    // @spec CALLED-008
    let promised = matches!(command, Command::Check(_) | Command::Test(_)) && !libraries.exports(program).1.is_empty();
    if problems.is_empty() && (promised || matches!(command, Command::Export(_))) {
        match called::Surface::of(&checked, &libraries) {
            Ok(offered) => {
                let only = if let Command::Export(language) = &command { Some(*language) } else { None };
                problems = called::bars(&checked, &offered, only, &libraries, program);
                surface = Some(offered);
            }
            Err(barred) => problems = barred,
        }
    }
    stop_if_any(problems)?;

    let workshop = Workshop::new(libraries.linked())?;
    let mut emitter = Emitter::new(&checked.world, &purposes, &libraries);
    let usual = Options::default();
    let options = if let Command::Check(options) | Command::Test(options) | Command::Cover(options) = &command { options } else { &usual };
    if let Some(code) = without_tests(&command, options, drawn, &checked, &mut emitter, &workshop, &purposes, path, given)? {
        return Ok(code);
    }
    // @spec LLVM-030
    emitter.shows = Some(build::Speed::OfTheBuild);
    let mut tested = prove::test(&checked, &mut emitter, &workshop, Path::new(path), &libraries, options)?;
    let not_reached = places::rules_not_reached(&checked, emitter.counted(), &tested.seen);
    let mut without = intent::rules_without_a_test(&checked);
    without.extend(not_reached.iter().cloned());
    let is_test = matches!(command, Command::Test(_));
    let unproved: Vec<Problem> = without.iter().filter(|_| is_test && options.words.is_none()).map(|(span, what)| Problem::new(*span, what)).collect();
    if let Some(file) = &options.junit {
        let report = report::junit(&checked, &tested, &unproved, &purposes);
        fs::write(file, report).map_err(|why| format!("Lidra could not write {file}: {why}"))?;
    }
    tested.problems.extend(unproved);
    if matches!(command, Command::Check(_)) {
        tested.warnings.extend(parts::alike(&checked));
        tested.warnings.extend(libraries.slow_sorts(&checked));
        tested.warnings.extend(layers::lost(&checked));
    }
    eprint!("{}", show(&files, std::mem::take(&mut tested.warnings), &purposes));
    stop_if_any(std::mem::take(&mut tested.problems))?;

    match command {
        Command::Cover(_) => return covered(options, path, &files, &trees, &checked, &emitter, &tested, &libraries, &purposes, &not_reached),
        Command::Check(_) | Command::Test(_) => {
            if options.lines.is_some() || options.branches.is_some() {
                let cover = cover::Cover::new(&checked, emitter.counted(), &tested, None);
                if let Some(said) = cover.below(options.lines, options.branches) {
                    return Err(Stop::Problems(said));
                }
            }
            let mut as_wasm = String::new();
            if options.wasm {
                let (problems, line) = prove::as_wasm(&checked, &mut emitter, &workshop, &libraries, &tested, options)?;
                stop_if_any(problems)?;
                as_wasm = line;
            }
            say(&[intent::summary(&checked, tested.ran, tested.left_out), intent::skipped(&checked), intent::not_proved(&checked, &not_reached), layers::over_pictures(&checked), layers::summary(&checked), layers::unsent(&checked), libraries.summary(&checked), libraries.races(), if matches!(command, Command::Check(_)) { wasm::summary(&checked, &libraries, Path::new(path)) } else { as_wasm }, surface.as_ref().map_or(String::new(), |surface| surface.summary(&checked.world, libraries.exports(program).1))].concat());
            return Ok(0);
        }
        Command::Intent => {
            say(&(intent::intent(&checked, &tested.every, &places::missed(&checked, emitter.counted(), &tested.seen)) + &libraries.intent(&checked, &files)));
            return Ok(0);
        }
        Command::Run | Command::BuildListed | Command::Build(_) | Command::Signed | Command::Debugged | Command::Debug | Command::DebugInEditor | Command::Export(_) | Command::Draw { .. } | Command::Record | Command::Speed => {}
    }
    let warnings = without.iter().map(|(span, what)| Problem::new(*span, format!("warning: {what}"))).collect();
    eprint!("{}", show(&files, warnings, &purposes));
    // @spec PKG-040, PKG-042, PKG-043
    if !kinds.is_empty() {
        let made = kinds.iter().map(|on| builds::made(*on, &command, &checked, &libraries, &purposes, drawn, path)).collect::<Result<Vec<_>, _>>()?;
        for put in made {
            say(&put()?);
        }
        if !elsewhere.is_empty() {
            say(&format!("Still to be built: {}. Run lidra build {path} there.", packs::and(&elsewhere)));
        }
        return Ok(0);
    }
    // @spec CALLED-001
    if let (Command::Export(language), Some(surface)) = (&command, &surface) {
        say(&called::export(&checked, &libraries, &mut emitter, &workshop, surface, *language, called::About::of(&libraries, program, *language), Path::new(path))?);
        return Ok(0);
    }
    if on == Some(Target::Phone) {
        return builds::run_on_phone(given, &checked, &mut emitter, &libraries, workshop, Path::new(path));
    }
    if on.is_some() {
        builds::for_wasm(Target::Page, &checked, &libraries, &mut emitter)?;
        emitter.shows = None;
        let code = builds::program(&mut emitter, &workshop)?;
        return builds::shown(&checked, &libraries, workshop, &code, path);
    }
    // @spec LLVM-032
    let quick = matches!(command, Command::Debug | Command::DebugInEditor) || build::debugged();
    emitter.shows = Some(if quick { build::Speed::OfTheBuild } else { build::Speed::OfTheProgram });
    let code = builds::program(&mut emitter, &workshop)?;
    builds::run(&command, given, &checked, workshop, &code, drawn)
}

/// Does what runs no tests: draws a screen, saves a result, measures speed or makes a
/// recording. Gives nothing if the command is none of these.
#[allow(clippy::too_many_arguments)]
fn without_tests(command: &Command, options: &Options, drawn: bool, checked: &checker::Checked, emitter: &mut Emitter, workshop: &Workshop, purposes: &[Option<String>], path: &str, given: &[String]) -> Result<Option<u8>, Stop> {
    // @spec TERM-071
    if let Command::Draw { columns, rows } = command {
        if !drawn {
            return Err("This program has no Screen, so there is nothing to draw.".to_string().into());
        }
        let built = workshop.compile("drawing", &emitter.drawing(*columns, *rows), build::Speed::OfTheBuild)?;
        say(&build::output(&built)?);
        return Ok(Some(0));
    }
    if let Some(name) = &options.save {
        say(&saved::save(checked, emitter, workshop, purposes, name)?);
        return Ok(Some(0));
    }
    if *command == Command::Speed {
        say(&speed::speed(checked, emitter, workshop, purposes, Path::new(path))?);
        return Ok(Some(0));
    }
    if *command == Command::Record {
        say(&recordings::record(checked, emitter, workshop, purposes, &given[0])?);
        return Ok(Some(0));
    }
    Ok(None)
}

/// Says how much of a program its tests cover, or what breaks no test.
#[allow(clippy::too_many_arguments)]
fn covered(options: &Options, path: &str, files: &Files, trees: &[tree::File], checked: &checker::Checked, emitter: &Emitter, tested: &prove::Tested, libraries: &Libraries, purposes: &[Option<String>], not_reached: &[(Span, String)]) -> Result<u8, Stop> {
    let files_counted: std::collections::BTreeSet<usize> = emitter.counted().iter().map(|of| checked.world.functions[of.function].file).collect();
    let changed = if options.changed { Some(changed::Changed::of(Path::new(path), files, files_counted.iter().copied())?) } else { None };
    let cover = cover::Cover::new(checked, emitter.counted(), tested, changed.as_ref());
    if options.breaks {
        // Without Git nothing is known to have changed.
        let recent = if options.changed || options.all { None } else { changed::Changed::of(Path::new(path), files, files_counted.into_iter()).ok() };
        say(&breaks::breaks(&cover, tested, trees, libraries, purposes, recent.as_ref(), options.all)?);
        return Ok(0);
    }
    let not_proved = intent::not_proved(checked, not_reached);
    say(&format!("{}{}{not_proved}", cover.report(), if not_proved.is_empty() { "" } else { "\n" }));
    let beside = |name: &str| Path::new(path).with_file_name(name).to_string_lossy().into_owned();
    if let Some(file) = &options.lcov {
        fs::write(file, cover.lcov(beside)).map_err(|why| format!("Lidra could not write {file}: {why}"))?;
    }
    if options.page {
        let page = Path::new(path).with_extension("cover.html");
        fs::write(&page, cover.page()).map_err(|why| format!("Lidra could not write {}: {why}", page.display()))?;
        say(&format!("\nWrote {}", page.display()));
    }
    Ok(0)
}

/// Does what needs no program: the guide, MCP, typings, packages and publishing. Gives
/// nothing if the command is none of these.
fn without_a_program(args: &[String]) -> Result<Option<u8>, Stop> {
    // @spec IMP-008
    if let [guide, language, name, more @ ..] = args {
        if guide == "guide" && language == packages::LIDRA && more.len() < 2 {
            say(packs::guide(name, more.first().map(String::as_str))?.trim_end());
            return Ok(Some(0));
        }
        if guide == "guide" && packages::is_language(language) && more.len() < 2 {
            say(add::guide(language, name, more.first().map(String::as_str))?.trim_end());
            return Ok(Some(0));
        }
    }
    if let [guide, word @ ..] = args {
        if guide == "guide" && word.len() < 2 {
            let told = crate::tool::guide::told(word.first().map(String::as_str))?;
            let _ = write!(std::io::stdout(), "{told}");
            return Ok(Some(0));
        }
    }
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["version" | "--version"] => {
            say(&upgrade::version());
            return Ok(Some(0));
        }
        ["upgrade"] => {
            say(&upgrade::upgrade()?);
            return Ok(Some(0));
        }
        _ => {}
    }
    if let [mcp] = args {
        if mcp == "mcp" {
            mcp::serve()?;
            return Ok(Some(0));
        }
    }
    // @spec EDITOR-001
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["debug", "--editor", ..] => return editor::serve().map(Some),
        ["debug", editor::TERMINAL, folder] => {
            editor::hold_terminal(Path::new(folder))?;
            return Ok(Some(0));
        }
        _ => {}
    }
    // @spec TYPING-031
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["typings"] => {
            say(&unsure::all()?);
            return Ok(Some(0));
        }
        ["typings", language, name] => {
            say(&unsure::one(language, name)?);
            return Ok(Some(0));
        }
        _ => {}
    }
    if let Some((command, words)) = args.split_first().filter(|(command, _)| add::COMMANDS.contains(&command.as_str())) {
        let words: Vec<&str> = words.iter().map(String::as_str).collect();
        let done = add::run(command, &words, COMMANDS)?;
        say(&done.says);
        return done.test.map_or(Ok(Some(0)), |program| lidra(&["test".into(), program]).map(Some));
    }
    if let Some((_, words)) = args.split_first().filter(|(command, _)| *command == "publish") {
        say(&publish::run(&words.iter().map(String::as_str).collect::<Vec<_>>(), COMMANDS)?);
        return Ok(Some(0));
    }
    if let Some((_, words)) = args.split_first().filter(|(command, words)| *command == "find" && !words.is_empty()) {
        say(&publish::find(words)?);
        return Ok(Some(0));
    }
    Ok(None)
}

// @spec TOOL-022, TOOL-032
fn understand(args: &[String]) -> Result<(Command, &str, &[String]), Stop> {
    // @spec TOOL-007
    match args {
        [debug, build, file] if debug == "debug" && build == editor::BUILD => return Ok((Command::DebugInEditor, file, &[])),
        [debug, file, given @ ..] if debug == "debug" && !file.starts_with("--") => return Ok((Command::Debug, file, given)),
        [run, file, given @ ..] if run == "run" && !file.starts_with("--") => return Ok((Command::Run, file, given)),
        [draw, file, sizes @ ..] if draw == "draw" && !file.starts_with("--") => {
            let (mut columns, mut rows) = (80, 24);
            for pair in sizes.chunks(2) {
                match (pair[0].as_str(), pair.get(1).and_then(|size| size.parse().ok()).filter(|size| (1..=1000).contains(size))) {
                    ("--columns", Some(size)) => columns = size,
                    ("--rows", Some(size)) => rows = size,
                    _ => return Err(COMMANDS.to_string().into()),
                }
            }
            return Ok((Command::Draw { columns, rows }, file, &[]));
        }
        [speed, file] if speed == "speed" => return Ok((Command::Speed, file, &[])),
        [record, file, name @ ..] if record == "record" && name.len() == 1 => return Ok((Command::Record, file, name)),
        _ => {}
    }
    if let Some(word @ ("check" | "test" | "cover")) = args.first().map(String::as_str) {
        let Some((file, options)) = Options::read(word, &args[1..])? else { return Err(COMMANDS.to_string().into()) };
        let command = match word {
            "test" => Command::Test(options),
            "cover" => Command::Cover(options),
            _ => Command::Check(options),
        };
        return Ok((command, file, &[]));
    }
    let (options, words): (Vec<&str>, Vec<&str>) = args.iter().map(String::as_str).partition(|arg| arg.starts_with("--"));
    match words.as_slice() {
        ["build", file] if options.is_empty() => Ok((Command::BuildListed, file, &[])),
        // @spec PKG-041
        ["build", file] if options == ["--native"] => Ok((Command::Build(None), file, &[])),
        ["build", file] if options == ["--sign"] => Ok((Command::Signed, file, &[])),
        ["build", file] if options == ["--debug"] => Ok((Command::Debugged, file, &[])),
        ["build", file] if options == ["--wasm"] => Ok((Command::Build(Some(Target::CommandLine)), file, &[])),
        ["build", file] if options == ["--page"] => Ok((Command::Build(Some(Target::Page)), file, &[])),
        ["build", file] if options == ["--android"] => Ok((Command::Build(Some(Target::Phone)), file, &[])),
        // @spec CALLED-014
        // @spec LINUX-040
        ["export", ..] if crate::compiler::output::llvm::inside::has_musl() => Err("lidra export does not work on a Linux with musl yet, such as Alpine. It does on one with glibc.".to_string().into()),
        ["export", ..] if cfg!(windows) => Err("lidra export does not work on Windows yet. It does on Linux.".to_string().into()),
        ["export", file, language] if options.is_empty() => Ok((Command::Export(called::language(language)?), file, &[])),
        ["intent", file] if options.is_empty() => Ok((Command::Intent, file, &[])),
        _ => Err(COMMANDS.to_string().into()),
    }
}

// @spec TOOL-005
fn missing_main(command: &Command, world: &world::World) -> Option<Problem> {
    let needs_main = matches!(command, Command::Run | Command::BuildListed | Command::Build(_) | Command::Signed | Command::Debugged | Command::Debug | Command::DebugInEditor | Command::Draw { .. });
    if !needs_main || world.functions.iter().any(|function| function.name == "main" && function.file > 0) {
        return None;
    }
    let span = world.trees[1].module.as_ref().map_or(Span::new(1, 0, 0), |module| module.span);
    Some(Problem::new(span, "there is no main to run").note("try: fn main(terminal: system.Terminal) { ... }"))
}
