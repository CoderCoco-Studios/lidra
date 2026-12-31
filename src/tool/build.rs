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
use crate::tool::editor;
use crate::tool::serve;
use crate::Stop;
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

/// Something built and not yet beside the program. This puts it there, and tells of it.
pub type Made<'a> = Box<dyn FnOnce() -> Result<String, Stop> + 'a>;

/// What `lidra build` makes with no flag: each kind that this computer can build, where
/// `None` is a program for it, and the systems that the rest is built on.
// @spec PKG-040, PKG-043
pub fn listed(libraries: &Libraries, name: &str) -> (Vec<Option<Target>>, Vec<&'static str>) {
    let builds = libraries.builds(name);
    let has = |what: &str| builds.iter().any(|known| known == what);
    let mut kinds = Vec::new();
    if builds.is_empty() || has("native") || has(packages::HERE) {
        kinds.push(None);
    }
    kinds.extend(KINDS.iter().filter(|(what, _)| has(what)).map(|(_, on)| Some(*on)));
    (kinds, packages::SYSTEMS.iter().map(|(system, _)| *system).filter(|system| *system != packages::HERE && has(system)).collect())
}

/// Every kind beside a native program, as the project's file calls it.
const KINDS: [(&str, Target); 3] = [wasm::TARGETS[0], wasm::TARGETS[1], ("android", Target::Phone)];

/// What keeps a program from being one of the kinds that its project's file lists.
// @spec PKG-046
pub fn bars_of(on: Target, checked: &checker::Checked, libraries: &Libraries, path: &str) -> Vec<Problem> {
    let mut problems: Vec<Problem> = wasm::bars(checked, libraries, on, Path::new(path)).iter().map(wasm::Bar::problem).collect();
    let module = checked.world.trees[1].module.as_ref();
    if let (Target::Phone, None, Some(module)) = (on, libraries.app(), module) {
        let (what, advice) = without_identity(&module.name.text);
        problems.push(Problem::new(module.span, what).note(advice));
    }
    problems
}

/// What is said of an app for phones whose project's file does not name it.
// @spec PHONE-011
fn without_identity(name: &str) -> (&'static str, String) {
    let line = format!("app \"com.example.{}\" 1.0.0", name.to_lowercase());
    ("An app that is handed out needs an identity of its own, which never changes, and a version.", format!("try: in {} beside the program, under project {name}, the line {line}", packages::FILE))
}

/// What keeps a program from being built where its project's file says it must be, and
/// for phones if it has that layer.
pub fn bars_where_it_must_build(checked: &checker::Checked, libraries: &Libraries, drawn: bool, path: &str) -> Vec<Problem> {
    let mut problems = Vec::new();
    // @spec WASM-006, SYS-031
    let name = checked.world.trees[1].module.as_ref().map_or("", |module| module.name.text.as_str());
    for on in listed(libraries, name).0.into_iter().flatten() {
        problems.extend(bars_of(on, checked, libraries, path));
    }
    for (system, _) in packages::SYSTEMS.iter().filter(|(system, _)| libraries.builds(name).iter().any(|what| what == system)) {
        let not = libraries.not_there(checked, system, Path::new(path));
        problems.extend(not.into_iter().map(|(span, library)| Problem::new(span, format!("{library} is not there on {system}, and project.lid says that the program must run there"))));
    }
    // @spec PHONE-008
    if problems.is_empty() && drawn && layers::chosen(&checked.world).contains(&"phone") {
        problems = wasm::bars(checked, libraries, Target::Phone, Path::new(path)).iter().map(wasm::Bar::problem).collect();
    }
    problems
}

/// Builds a program into a page, and shows it until the tool is stopped.
pub fn shown(checked: &checker::Checked, libraries: &Libraries, workshop: Workshop, code: &Program, path: &str) -> Result<u8, Stop> {
    let built = wasm::compile(&workshop, code, libraries, None, Target::Page)?;
    let folder = workshop.0.join("page");
    wasm::page(&built, checked, libraries, &folder)?;
    let page = serve::page(&folder)?;
    // The tool ends when it is stopped, and leaves nothing behind.
    drop(workshop);
    let name = checked.world.trees[1].module.as_ref().map_or("it", |module| module.name.text.as_str());
    Ok(serve::show(page, name, Path::new(path))?)
}

/// Builds one kind of what `lidra build` makes, in a folder of its own.
// @spec PKG-042
pub fn made<'a>(on: Option<Target>, command: &'a Command, checked: &'a checker::Checked, libraries: &'a Libraries, purposes: &[Option<String>], drawn: bool, path: &'a str) -> Result<Made<'a>, Stop> {
    let workshop = Workshop::new(libraries.linked())?;
    let mut emitter = Emitter::new(&checked.world, purposes, libraries);
    match on {
        Some(Target::Phone) => made_for_phones(checked, &mut emitter, libraries, workshop, Path::new(path)),
        Some(on) => {
            let compiled = for_wasm(on, checked, libraries, &mut emitter)?;
            let code = program(&mut emitter, &workshop)?;
            made_as_wasm(on, checked, libraries, workshop, &code, compiled.as_ref(), path)
        }
        None => {
            // @spec LLVM-032
            emitter.shows = (*command == Command::Debugged).then_some(build::Speed::OfTheBuild);
            let code = program(&mut emitter, &workshop)?;
            made_for_this_machine(command, checked, libraries, workshop, &code, drawn, path)
        }
    }
}

/// Has the emitter write WebAssembly, and compiles the JavaScript libraries that go in it.
// @spec WEBJS-013
pub fn for_wasm(on: Target, checked: &checker::Checked, libraries: &Libraries, emitter: &mut Emitter) -> Result<Option<compiled::Compiled>, Stop> {
    if on == Target::Page {
        emitter.for_page();
        return Ok(None);
    }
    emitter.for_wasm();
    let compiled = libraries.scripts(checked, false).map(|scripts| compiled::compiled(&scripts)).transpose()?;
    if compiled.is_some() {
        emitter.compiled();
    }
    Ok(compiled)
}

/// The code of the whole program.
pub fn program(emitter: &mut Emitter, workshop: &Workshop) -> Result<Program, Stop> {
    let code = emitter.program(workshop)?;
    if let Some(kept) = std::env::var_os("LIDRA_KEEP") {
        fs::write(&kept, &code.llvm).map_err(|why| format!("Lidra could not write {}: {why}", Path::new(&kept).display()))?;
    }
    Ok(code)
}

/// Builds a program as WebAssembly, alone or in a page.
fn made_as_wasm<'a>(on: Target, checked: &'a checker::Checked, libraries: &'a Libraries, workshop: Workshop, code: &Program, compiled: Option<&compiled::Compiled>, path: &'a str) -> Result<Made<'a>, Stop> {
    let built = wasm::compile(&workshop, code, libraries, compiled, on)?;
    if on == Target::Page {
        // What cannot be a part of the page shows here, before anything is beside the program.
        wasm::page(&built, checked, libraries, &workshop.0.join("page"))?;
    }
    Ok(Box::new(move || {
        let _until_copied = workshop;
        let wanted = if on == Target::Page { page_of(path) } else { Path::new(path).with_extension("wasm") };
        if on == Target::Page {
            wasm::page(&built, checked, libraries, &wanted)?;
        } else {
            save(&built, &wanted)?;
        }
        Ok(format!("Built {}", wanted.display()))
    }))
}

/// A program for this machine, still where it was built.
struct Here {
    workshop: Workshop,
    built: PathBuf,
    controls: Option<controls::Controls>,
}

fn for_this_machine(command: &Command, given: &[String], checked: &checker::Checked, mut workshop: Workshop, code: &Program, drawn: bool) -> Result<Here, Stop> {
    // @spec NATIVE-042, NATIVE-046
    let asked = matches!(given, [on, native, window, ..] if on == "--on" && native == "native" && window == "window");
    let controls = if cfg!(windows) && drawn && (asked || layers::chosen(&checked.world).contains(&"native window")) { Some(controls::controls()?) } else { None };
    workshop.1.extend(controls.iter().map(|controls| controls.linked.to_string_lossy().into_owned()));
    // LLVM would let go of values that a debugger may be asked for.
    let how = if matches!(command, Command::Debugged | Command::Debug | Command::DebugInEditor) || (*command == Command::Run && build::debugged()) { build::Speed::OfTheBuild } else { build::Speed::OfTheProgram };
    let built = workshop.compile("program", code, how)?;
    Ok(Here { workshop, built, controls })
}

/// Builds a program for this machine and runs it, for `debug` in a debugger.
pub fn run(command: &Command, given: &[String], checked: &checker::Checked, workshop: Workshop, code: &Program, drawn: bool) -> Result<u8, Stop> {
    let Here { workshop, built, controls } = for_this_machine(command, given, checked, workshop, code, drawn)?;
    if let Some(controls) = &controls {
        controls.beside(&workshop.0, true)?;
    }
    if *command == Command::Debug {
        return Ok(debug::debug(&workshop, &built, given)?);
    }
    if *command == Command::DebugInEditor {
        return Ok(editor::keep(&workshop, &built, checked)?);
    }
    // @spec TOOL-007, TERM-003
    let (layer, given) = match given {
        // @spec NATIVE-040
        [on, native, window, rest @ ..] if drawn && on == "--on" && native == "native" && window == "window" => (Some("native window"), rest),
        [on, layer, rest @ ..] if drawn && on == "--on" => (Some(layer.as_str()), rest),
        _ => (None, given),
    };
    Ok(build::run(workshop, &built, given, layer)?)
}

/// Builds a program for this machine, signed for `--sign`.
fn made_for_this_machine<'a>(command: &'a Command, checked: &'a checker::Checked, libraries: &'a Libraries, workshop: Workshop, code: &Program, drawn: bool, path: &'a str) -> Result<Made<'a>, Stop> {
    let Here { workshop, built, controls } = for_this_machine(command, &[], checked, workshop, code, drawn)?;
    if *command == Command::Signed {
        sign::sign(&built, &workshop.0)?;
    }
    let needs = code.needs().map(|needs| format!("\n{needs}")).unwrap_or_default();
    Ok(Box::new(move || {
        let mut wanted = Path::new(path).with_extension(std::env::consts::EXE_EXTENSION);
        if let Some(controls) = &controls {
            let folder = Path::new(path).with_extension("").with_file_name(format!("{}_window", Path::new(path).file_stem().unwrap_or_default().to_string_lossy()));
            controls.beside(&folder, false)?;
            wanted = folder.join(wanted.file_name().unwrap_or_default());
        }
        let more = libraries.beside(checked, &wanted)?;
        if *command == Command::Signed {
            for helper in libraries.helpers(checked, &wanted) {
                sign::sign(&helper, &workshop.0)?;
            }
        }
        save(&built, &wanted)?;
        let whole = if controls.is_some() { ", which needs the folder it is in" } else { "" };
        Ok(format!("Built {}{more}{whole}{needs}", wanted.display()))
    }))
}

/// An app for phones, as its program and its project's file describe it.
fn app_of(checked: &checker::Checked, libraries: &Libraries) -> (packages::App, bool) {
    let world = &checked.world;
    let name = world.trees[1].module.as_ref().map_or("App", |module| module.name.text.as_str());
    let reaches = world.main().is_some_and(|main| main.params.iter().any(|param| world.name(&param.of) == "Network"));
    (android::app_of(libraries.app(), name), reaches)
}

/// Runs an app on the phone that is plugged in.
// @spec PHONE-004
pub fn run_on_phone(given: &[String], checked: &checker::Checked, emitter: &mut Emitter, libraries: &Libraries, workshop: Workshop, path: &Path) -> Result<u8, Stop> {
    let (app, reaches) = app_of(checked, libraries);
    let whole = android::Whole { app: &app, reaches, folder: path.parent().unwrap_or(Path::new("")) };
    android::icon_fits(&whole)?;
    emitter.for_android();
    let wanted = match &given[2..] {
        [] => None,
        [phone, wanted] if phone == "--phone" => Some(wanted.as_str()),
        _ => return Err("An app on a phone is given no words. --phone and a name pick the phone.".to_string().into()),
    };
    let code = emitter.program(&workshop)?;
    Ok(android::run(workshop, &code, &whole, wanted, path)?)
}

/// Builds an app for Android to hand out.
// @spec PHONE-002, PHONE-011
fn made_for_phones<'a>(checked: &checker::Checked, emitter: &mut Emitter, libraries: &Libraries, workshop: Workshop, path: &'a Path) -> Result<Made<'a>, Stop> {
    let (app, reaches) = app_of(checked, libraries);
    if libraries.app().is_none() {
        let (what, advice) = without_identity(checked.world.trees[1].module.as_ref().map_or("App", |module| module.name.text.as_str()));
        return Err(format!("{what}\n  {advice}").into());
    }
    let whole = android::Whole { app: &app, reaches, folder: path.parent().unwrap_or(Path::new("")) };
    android::icon_fits(&whole)?;
    emitter.for_android();
    let kit = android::Kit::find()?;
    let code = emitter.program(&workshop)?;
    let made = android::apk(&kit, &workshop, &code, &whole, None)?;
    Ok(Box::new(move || {
        let _until_copied = workshop;
        let wanted = path.with_extension("apk");
        save(&made.apk, &wanted)?;
        let mut says = format!("Built {}", wanted.display());
        if let Some(bundle) = &made.bundle {
            let wanted = path.with_extension("aab");
            save(bundle, &wanted)?;
            says += &format!("\nBuilt {}, which Google Play takes", wanted.display());
        }
        if let Some(key) = &made.new_key {
            says += &format!("\nIt is signed with a new key of yours, {}. Keep a copy: phones take a new version of an app only with the same key.", key.display());
        }
        Ok(says)
    }))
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
