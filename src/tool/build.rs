//! Turns a checked program into something that runs: for this machine, as WebAssembly or a page, or for a phone.

use crate::compiler::ast::problem;
use crate::compiler::check::checker;
use crate::compiler::check::screens::layers;
use crate::compiler::output::android;
use crate::compiler::output::build;
use crate::compiler::output::emit;
use crate::compiler::output::wasm;
use crate::compiler::output::controls;
use crate::compiler::output::sign;
use crate::languages::imports::libraries;
use crate::languages::imports::packages;
use crate::languages::js::compiled;
use crate::tool::debug;
use crate::tool::serve;
use crate::{say, Stop};
use super::command::Command;
use build::Workshop;
use crate::compiler::output::Program;
use emit::Emitter;
use libraries::Libraries;
use problem::Problem;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use wasm::Target;

/// What keeps a program from being built where its packages file says it must be, and
/// for phones if it has that layer.
pub fn bars_where_it_must_build(checked: &checker::Checked, libraries: &Libraries, drawn: bool, path: &str) -> Vec<Problem> {
    let mut problems = Vec::new();
    // @spec WASM-006, SYS-031
    let name = checked.world.trees[1].module.as_ref().map_or("", |module| module.name.text.as_str());
    for (_, on) in wasm::TARGETS.iter().filter(|(what, _)| libraries.must_build(name, what)) {
        problems.extend(wasm::bars(checked, libraries, *on, Path::new(path)).iter().map(wasm::Bar::problem));
    }
    for (system, _) in packages::SYSTEMS.iter().filter(|(system, _)| libraries.must_build(name, system)) {
        let not = libraries.not_there(checked, system, Path::new(path));
        problems.extend(not.into_iter().map(|(span, library)| Problem::new(span, format!("{library} is not there on {system}, and packages.lid says that the program must run there"))));
    }
    // @spec PHONE-008
    if problems.is_empty() && drawn && layers::chosen(&checked.world).contains(&"phone") {
        problems = wasm::bars(checked, libraries, Target::Phone, Path::new(path)).iter().map(wasm::Bar::problem).collect();
    }
    problems
}

/// Builds a program as WebAssembly, alone or in a page, and shows the page for `run`.
#[allow(clippy::too_many_arguments)]
pub fn for_wasm(on: Target, command: &Command, checked: &checker::Checked, libraries: &Libraries, workshop: Workshop, code: &Program, compiled: Option<&compiled::Compiled>, path: &str) -> Result<u8, Stop> {
    let built = wasm::compile(&workshop, code, libraries, compiled, on)?;
    if *command == Command::Run {
        let folder = workshop.0.join("page");
        wasm::page(&built, checked, libraries, &folder)?;
        let page = serve::page(&folder)?;
        // The tool ends when it is stopped, and leaves nothing behind.
        drop(workshop);
        let name = checked.world.trees[1].module.as_ref().map_or("it", |module| module.name.text.as_str());
        return Ok(serve::show(page, name, Path::new(path))?);
    }
    let wanted = if on == Target::Page { page_of(path) } else { Path::new(path).with_extension("wasm") };
    if on == Target::Page {
        wasm::page(&built, checked, libraries, &wanted)?;
    } else {
        save(&built, &wanted)?;
    }
    say(&format!("Built {}", wanted.display()));
    return Ok(0);
}

/// Builds a program for this machine, and runs it for `run`.
#[allow(clippy::too_many_arguments)]
pub fn for_this_machine(command: &Command, given: &[String], checked: &checker::Checked, libraries: &Libraries, workshop: Workshop, code: &Program, drawn: bool, path: &str) -> Result<u8, Stop> {
    // @spec NATIVE-042, NATIVE-046
    let asked = matches!(given, [on, native, window, ..] if on == "--on" && native == "native" && window == "window");
    let controls = if cfg!(windows) && drawn && (asked || layers::chosen(&checked.world).contains(&"native window")) { Some(controls::controls()?) } else { None };
    let mut workshop = workshop;
    workshop.1.extend(controls.iter().map(|controls| controls.linked.to_string_lossy().into_owned()));
    // LLVM would let go of values that a debugger may be asked for.
    let how = if matches!(command, Command::Debugged | Command::Debug) || (*command == Command::Run && build::debugged()) { build::Speed::OfTheBuild } else { build::Speed::OfTheProgram };
    let built = workshop.compile("program", code, how)?;
    if *command == Command::Debug {
        if let Some(controls) = &controls {
            controls.beside(&workshop.0, true)?;
        }
        return Ok(debug::debug(&workshop, &built, given)?);
    }
    if *command == Command::Run {
        if let Some(controls) = &controls {
            controls.beside(&workshop.0, true)?;
        }
        // @spec TOOL-007, TERM-003
        let (layer, given) = match given {
            // @spec NATIVE-040
            [on, native, window, rest @ ..] if drawn && on == "--on" && native == "native" && window == "window" => (Some("native window"), rest),
            [on, layer, rest @ ..] if drawn && on == "--on" => (Some(layer.as_str()), rest),
            _ => (None, given),
        };
        return Ok(build::run(workshop, &built, given, layer)?);
    }
    let mut wanted = Path::new(path).with_extension(std::env::consts::EXE_EXTENSION);
    if let Some(controls) = &controls {
        let folder = Path::new(path).with_extension("").with_file_name(format!("{}_window", Path::new(path).file_stem().unwrap_or_default().to_string_lossy()));
        controls.beside(&folder, false)?;
        wanted = folder.join(wanted.file_name().unwrap_or_default());
    }
    if *command == Command::Signed {
        sign::sign(&built, &workshop.0)?;
    }
    let more = libraries.beside(checked, &wanted)?;
    if *command == Command::Signed {
        for helper in libraries.helpers(checked, &wanted) {
            sign::sign(&helper, &workshop.0)?;
        }
    }
    save(&built, &wanted)?;
    let whole = if controls.is_some() { ", which needs the folder it is in" } else { "" };
    say(&format!("Built {}{more}{whole}", wanted.display()));
    code.needs().iter().for_each(|needs| say(needs));
    Ok(0)
}

/// Builds an app for Android, or runs it on the phone that is plugged in.
// @spec PHONE-002, PHONE-004, PHONE-011
pub fn for_phone(command: &Command, given: &[String], checked: &checker::Checked, emitter: &mut Emitter, libraries: &Libraries, workshop: Workshop, path: &Path) -> Result<u8, Stop> {
    let world = &checked.world;
    let name = world.trees[1].module.as_ref().map_or("App", |module| module.name.text.as_str());
    let app = android::app_of(libraries.app(), name);
    let reaches = world.main().is_some_and(|main| main.params.iter().any(|param| world.name(&param.of) == "Network"));
    let whole = android::Whole { app: &app, reaches, folder: path.parent().unwrap_or(Path::new("")) };
    if *command != Command::Run && libraries.app().is_none() {
        let line = format!("app \"com.example.{}\" 1.0.0", name.to_lowercase());
        return Err(format!("An app that is handed out needs an identity of its own, which never changes, and a version.\n  try: in {} beside the program, under packages for {name}, the line {line}", packages::FILE).into());
    }
    android::icon_fits(&whole)?;
    emitter.for_android();
    if *command == Command::Run {
        let wanted = match &given[2..] {
            [] => None,
            [phone, wanted] if phone == "--phone" => Some(wanted.as_str()),
            _ => return Err("An app on a phone is given no words. --phone and a name pick the phone.".to_string().into()),
        };
        let code = emitter.program(&workshop)?;
        return Ok(android::run(workshop, &code, &whole, wanted, path)?);
    }
    let kit = android::Kit::find()?;
    let code = emitter.program(&workshop)?;
    let made = android::apk(&kit, &workshop, &code, &whole, None)?;
    let wanted = path.with_extension("apk");
    save(&made.apk, &wanted)?;
    say(&format!("Built {}", wanted.display()));
    if let Some(bundle) = made.bundle {
        let wanted = path.with_extension("aab");
        save(&bundle, &wanted)?;
        say(&format!("Built {}, which Google Play takes", wanted.display()));
    }
    if let Some(key) = made.new_key {
        say(&format!("It is signed with a new key of yours, {}. Keep a copy: phones take a new version of an app only with the same key.", key.display()));
    }
    Ok(0)
}

/// Puts a finished program where the author expects it.
// @spec TOOL-003
fn save(built: &Path, wanted: &Path) -> Result<(), String> {
    // An older copy may be running, and a running program cannot be written over.
    match fs::remove_file(wanted) {
        Err(why) if why.kind() != ErrorKind::NotFound => Err(why),
        _ => fs::copy(built, wanted).map(|_| ()),
    }
    .map_err(|why| format!("Lidra could not write {}: {why}", wanted.display()))
}

/// The folder that a program is written to as a page.
fn page_of(path: &str) -> PathBuf {
    PathBuf::from(format!("{}_page", path.strip_suffix(".lid").unwrap_or(path)))
}
