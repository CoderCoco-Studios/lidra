//! Builds the package for each language, and the program that tries it there.

use super::*;

/// What every language's package is made from.
pub(super) struct Making<'a, 'w> {
    pub world: &'a crate::compiler::check::world::World<'w>,
    pub surface: &'a Surface,
    pub consts: &'a [Held],
    pub name: Option<&'a str>,
    pub version: &'a str,
    /// What the names that others see start with.
    pub core: &'a str,
    /// The library itself.
    pub program: Program,
    pub whole: Inside<'a>,
    /// The folder that the package is written to.
    pub home: &'a Path,
    /// The file of values that the trial sends through the library.
    pub values: &'a Path,
    pub workshop: &'a Workshop,
    /// The language as the command names it.
    pub word: &'a str,
    pub start: &'a str,
    pub in_web: bool,
    pub libraries: &'a Libraries,
}

/// The program that tries a package, if its language is installed here, and the name of
/// what runs it.
pub(super) type Tried = (Option<Command>, &'static str);

/// A shared library and one to link in, with their header.
pub(super) fn for_c(making: Making) -> Result<Tried, Stop> {
    let Making { world, surface, consts, version, core, program, whole, home, values, workshop, start, .. } = making;
    let written = c::write(world, surface, &start, &core, &consts, version);
    let at = &workshop.0;
    write(&at.join(format!("{start}.h")), &written.header)?;
    write(&at.join("layer.c"), &written.layer)?;
    let objects = whole.compiled(at, &program, &["layer"], &[])?;
    let native = home.join(system());
    folder(&native)?;
    write(&home.join(format!("{start}.h")), &written.header)?;
    let mut link = Command::new("clang");
    link.arg("-shared").args(cfg!(target_os = "linux").then(|| format!("-Wl,-soname,lib{start}.so,-z,nodelete,-s"))).arg("-o").arg(native.join(format!("lib{start}.{ENDING}"))).args(&objects).args(["-lm", "-lpthread"]);
    done(link)?;
    packed(&objects, &native.join(format!("lib{start}.a")))?;
    write(&at.join("trial.c"), &written.trial)?;
    let mut compile = Command::new("clang");
    compile.args(["-std=c11", "-w", "-D_GNU_SOURCE", "-o"]).arg(at.join("trial")).arg(at.join("trial.c")).arg(at.join("core.o")).args(["-lm", "-lpthread"]);
    done(compile)?;
    let mut trial = Command::new(at.join("trial"));
    trial.arg(&values);
    Ok((Some(trial), "C"))
}

/// A package for Node, or one file of WebAssembly for browsers too.
pub(super) fn for_js(making: Making) -> Result<Tried, Stop> {
    let Making { world, surface, consts, name, version, core, program, whole, home, values, workshop, in_web, libraries, .. } = making;
    folder(&home)?;
    let at = &workshop.0;
    let files = js::write(world, surface, &consts, name, version, &core)?;
    // A library that was for browsers before may need more now, or the other way round.
    for name in js::FILES.iter().filter(|name| files.iter().all(|(written, _)| written != *name)) {
        let _ = fs::remove_file(home.join(name));
    }
    for (name, what) in &files {
        write(&home.join(name), what)?;
    }
    // @spec CALLED-003, CALLED-004
    let built = if !in_web {
        write(&at.join("addon.c"), format!("#define LIDRA_CALL {core}call\n#define LIDRA_MADE \"{core}\"\n{}", include_str!("js/addon.c")))?;
        let objects = whole.compiled(at, &program, &["addon"], &[])?;
        let native = Path::new(&system()).join(js::ADDON);
        folder(&home.join(system()))?;
        let mut link = Command::new("clang");
        link.arg("-shared").args(if cfg!(target_os = "macos") { ["-undefined", "dynamic_lookup"] } else { ["-Wl,-z,nodelete", "-s"] }).arg("-o").arg(home.join(&native)).args(&objects).args(["-lm", "-lpthread"]);
        done(link)?;
        native
    } else {
        let built = crate::compiler::output::wasm::library(workshop, &Program { c: program.c + include_str!("web.c"), ..program }, libraries)?;
        copy(&built, &home.join(js::BUILT))?;
        // One file is enough for every system.
        for folder in systems(&home) {
            let _ = fs::remove_file(folder.join(js::ADDON)).and_then(|()| fs::remove_file(folder.join(MADE))).and_then(|()| fs::remove_dir(&folder));
        }
        js::BUILT.into()
    };
    // The same files, with a way in for the trial.
    let at = at.join("trial");
    folder(&at.join(system()))?;
    copy(&home.join(&built), &at.join(&built))?;
    for (name, what) in &files {
        write(&at.join(name), if *name == "library.js" { what.clone() + &js::tried(world, surface) } else { what.clone() })?;
    }
    write(&at.join("trial.mjs"), include_str!("js/trial.mjs"))?;
    let mut trial = Command::new("node");
    trial.arg(at.join("trial.mjs")).arg(&values);
    let is_there = Command::new("node").arg("--version").output().is_ok();
    Ok((is_there.then_some(trial), "Node"))
}

/// A wheel.
pub(super) fn for_python(making: Making) -> Result<Tried, Stop> {
    let Making { world, surface, consts, name, version, core, program, whole, home, values, workshop, word, .. } = making;
    let name = name.map_or_else(|| names::package(word, &surface.name), String::from);
    let module = python::module(&name);
    // The module stands in the workshop as an installed one would.
    let at = workshop.0.join("trial");
    let inside = at.join(&module);
    folder(&inside)?;
    write(&workshop.0.join("shared.c"), format!("#define LIDRA_CALL {core}call\n{}", include_str!("shared.c")))?;
    let library = format!("library.{ENDING}");
    shared(&whole.compiled(&workshop.0, &program, &["shared"], &[])?, &inside.join(&library))?;
    let mut files: Vec<(String, Vec<u8>)> = python::write(world, surface, &consts, version).into_iter().map(|(name, what)| (name.into(), what.into())).collect();
    files.push((MADE.into(), core.into()));
    for (name, what) in &files {
        write(&inside.join(name), what)?;
    }
    let built = fs::read(inside.join(&library)).map_err(|why| format!("Lidra could not read what it built: {why}"))?;
    let system = wheel::system(&built);
    files.push((library, built));
    files.iter_mut().for_each(|(name, _)| *name = format!("{module}/{name}"));
    let read_me = python::read_me(surface, &name);
    let version = wheel::version(version).unwrap_or_default();
    let (file, bytes) = wheel::wheel(&wheel::About { name: &name, version: &version, summary: &surface.goal, read_me: &read_me, system: &system }, files);
    folder(&home)?;
    for old in wheels(&home).filter(|old| wheel::is_for(old, &system)) {
        let _ = fs::remove_file(home.join(old));
    }
    write(&home.join(file), bytes)?;
    write(&home.join("README.md"), read_me)?;
    write(&at.join("trial.py"), python::tried(world, surface, &module))?;
    let python = if cfg!(windows) { "python" } else { "python3" };
    let mut trial = Command::new(python);
    trial.arg(at.join("trial.py")).arg(&values);
    Ok((Command::new(python).arg("--version").output().is_ok().then_some(trial), "Python"))
}

/// A jar, with its sources beside it.
// @spec CALLED-013
pub(super) fn for_java(making: Making) -> Result<Tried, Stop> {
    let Making { world, surface, consts, name, version, core, program, whole, home, values, workshop, .. } = making;
    let at = &workshop.0;
    let package = name.map_or_else(|| java::package(&names::snake(&surface.name)), java::package);
    let written = java::write(world, surface, &consts, &package, version);
    let sources = at.join("java");
    folder(&sources)?;
    for (name, what) in &written.files {
        write(&sources.join(name), what)?;
    }
    write(&sources.join("Trial.java"), &written.trial)?;
    // The oldest Java that has records and sealed types.
    let mut words = vec!["--release", "17", "-encoding", "UTF-8", "-g", "-parameters", "-Xlint:all,-serial", "-Werror", "-d", "../classes", "Trial.java"];
    words.extend(written.files.iter().map(|(name, _)| name.as_str()));
    let made = crate::languages::java::jdk_tool("javac", &words, &sources)?;
    if !made.status.success() {
        return Err(format!("Java could not build the package. That is a fault in Lidra, not in your file.\n{}{}", String::from_utf8_lossy(&made.stdout), String::from_utf8_lossy(&made.stderr).trim_end()).into());
    }
    let slashed = package.replace('.', "/");
    write(&at.join("java.c"), format!("#define LIDRA_CALL {core}call\n#define LIDRA_CLASS \"{slashed}/Lidra\"\n{}", include_str!("java/java.c")))?;
    let headers = crate::languages::java::found()?.home.join("include");
    let own = headers.join(match std::env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        other => other,
    });
    let native = home.join(system());
    folder(&native)?;
    shared(&whole.compiled(at, &program, &["java"], &[headers, own])?, &native.join("library"))?;
    write(&native.join(MADE), &core)?;

    let classes = at.join("classes").join(&slashed);
    let mut inside: Vec<(String, Vec<u8>)> = vec![("META-INF/MANIFEST.MF".into(), format!("Manifest-Version: 1.0\r\nCreated-By: lidra\r\nAutomatic-Module-Name: {package}\r\n\r\n").into())];
    let own_name = name.and_then(|name| name.split_once(':'));
    if let Some((group, own)) = own_name {
        inside.push((format!("META-INF/maven/{group}/{own}/pom.xml"), java::pom(group, own, version, &surface.goal).into()));
    }
    let mut compiled: Vec<String> = fs::read_dir(&classes).into_iter().flatten().flatten().map(|file| file.file_name().to_string_lossy().into_owned()).filter(|name| name != "Trial.class").collect();
    compiled.sort();
    let read = |path: PathBuf| fs::read(&path).map_err(|why| format!("Lidra could not read {}: {why}", path.display()));
    for name in compiled {
        inside.push((format!("{slashed}/{name}"), read(classes.join(&name))?));
    }
    // One jar runs on every system that has a library of this version.
    let mut systems: Vec<PathBuf> = systems(&home).filter(|folder| fs::read_to_string(folder.join(MADE)).is_ok_and(|made| made == core)).collect();
    systems.sort();
    for folder in systems {
        let system = folder.file_name().unwrap_or_default().to_string_lossy().into_owned();
        inside.push((format!("{slashed}/{system}/library"), read(folder.join("library"))?));
    }
    let jar = format!("{}-{version}", own_name.map_or_else(|| names::dashed(&surface.name), |(_, own)| own.into()));
    for old in fs::read_dir(&home).into_iter().flatten().flatten().map(|file| file.path()).filter(|file| file.extension().is_some_and(|ending| ending == "jar")) {
        let _ = fs::remove_file(old);
    }
    write(&home.join(format!("{jar}.jar")), wheel::zip(&inside))?;
    let sources: Vec<(String, Vec<u8>)> = written.files.into_iter().map(|(name, what)| (format!("{slashed}/{name}"), what.into())).collect();
    write(&home.join(format!("{jar}-sources.jar")), wheel::zip(&sources))?;
    write(&home.join("README.md"), java::read_me(surface, &package, &jar, name, version))?;

    folder(&classes.join(system()))?;
    copy(&native.join("library"), &classes.join(system()).join("library"))?;
    let mut trial = Command::new(crate::languages::java::found()?.home.join("bin").join("java"));
    trial.arg("-cp").arg(at.join("classes")).arg(format!("{package}.Trial")).arg(&values);
    Ok((Some(trial), "Java"))
}

/// A crate.
pub(super) fn for_rust(making: Making) -> Result<Tried, Stop> {
    let Making { world, surface, consts, name, version, core, program, whole, home, values, workshop, word, .. } = making;
    let at = &workshop.0;
    let name = name.map_or_else(|| names::package(word, &surface.name), String::from);
    let made = rust::write(world, surface, &consts, &name, version, &core);
    let native = home.join(system());
    whole.alone(at, &program, &native)?;
    folder(&home.join("src"))?;
    folder(&at.join("trial"))?;
    for (name, what) in &made.files {
        write(&home.join(name), what)?;
        if let Some(name) = name.strip_prefix("src/") {
            write(&at.join("trial").join(name), what)?;
        }
    }
    write(&at.join("trial/main.rs"), &made.trial)?;
    let is_there = Command::new("rustc").arg("--version").output().is_ok_and(|said| said.status.success());
    if is_there {
        let mut compile = Command::new("rustc");
        compile.args(["--edition", "2021", "--cap-lints", "allow", "-o"]).arg(at.join("tried")).arg(at.join("trial/main.rs")).arg("-L").arg(&native).args(["-l", &format!("static={}", library(&core)), "-l", "m", "-l", "pthread"]);
        let said = compile.output().map_err(|why| format!("Lidra could not start rustc: {why}"))?;
        if !said.status.success() {
            return Err(format!("Rust could not build the package. That is a fault in Lidra, not in your file.\n{}", String::from_utf8_lossy(&said.stderr).trim_end()).into());
        }
    }
    let mut trial = Command::new(at.join("tried"));
    trial.arg(&values);
    Ok((is_there.then_some(trial), "Rust"))
}

/// A module.
pub(super) fn for_go(making: Making) -> Result<Tried, Stop> {
    let Making { world, surface, consts, name, version, core, program, whole, home, values, workshop, word, .. } = making;
    let at = &workshop.0;
    let module = name.map_or_else(|| names::package(word, &surface.name), String::from);
    let made = go::write(world, surface, &consts, &module, version, &core);
    let native = home.join(system());
    whole.alone(at, &program, &native)?;
    write(&native.join(MADE), &core)?;
    // What an earlier version wrote for a system goes, unless it still has its library.
    for old in fs::read_dir(&home).into_iter().flatten().flatten().map(|file| file.path()).filter(|file| file.extension().is_some_and(|ending| ending == "go")) {
        let _ = fs::remove_file(old);
    }
    let is_new = |folder: &PathBuf| fs::read_to_string(folder.join(MADE)).is_ok_and(|made| made == core);
    let mut systems: Vec<String> = systems(&home).filter(is_new).filter_map(|folder| Some(folder.file_name()?.to_string_lossy().into_owned())).collect();
    systems.sort();
    for (name, what) in made.files.iter().chain(&go::links(&module, &go::package(&module), library(&core), &systems)) {
        write(&home.join(name), what)?;
    }
    let trial = at.join("trial");
    folder(&trial.join(system()))?;
    for (name, what) in made.trial.iter().chain(&go::links(&module, "main", library(&core), &[system()])) {
        write(&trial.join(name), what)?;
    }
    let archive = format!("lib{}.a", library(&core));
    copy(&native.join(&archive), &trial.join(system()).join(&archive))?;
    let is_there = Command::new("go").arg("version").output().is_ok_and(|said| said.status.success());
    if is_there {
        let words = ["build", "-o", "tried", "."];
        crate::languages::go::modules::go(&trial, &words, &[("CC", "clang"), ("CGO_ENABLED", "1"), ("GOTOOLCHAIN", "local")])?.map_err(|says| format!("Go could not build the package. That is a fault in Lidra, not in your file.\n{says}"))?;
    }
    let mut tried = Command::new(trial.join("tried"));
    tried.arg(&values);
    Ok((is_there.then_some(tried), "Go"))
}
