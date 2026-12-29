//! Builds the C that calls a library, inside the program or as a helper beside it.

use super::*;

/// Builds the C that calls a library, once for each version of it and its typings.
/// Problems are of the typings' lines.
// @spec CLIB-021, CLIB-022, CLIB-026, LIB-001, LIB-005, LIB-010, LIB-011
pub fn build(library: &Library, found: &Found, typings: &Typings, errors: &[String], direct: bool, together: bool, access: String, how: For) -> Result<Result<Built, Vec<Problem>>, String> {
    let bridge = Bridge { typings, header: &found.header, errors }.text(&found.include);
    let glued = typings.shapes.iter().any(|shape| shape.params.iter().any(|param| param.given.is_some()));
    let mut whole = format!("{bridge}\0{}\0{}\0{}\0{}", if glued { GLUED_HELPER } else { HELPER }, found.header.print, found.flags.join(" "), found.links.join(" "));
    if let Some(locked) = &found.locked {
        whole += &locked.print;
        whole.extend(found.sources.iter().map(|source| format!("\0{}", source.display())));
    }
    for source in found.sources.iter().filter(|_| found.locked.is_none()) {
        whole += &header::expanded(&format!("#include {:?}\n", header::written(source)), &found.flags)?;
    }
    let print = fingerprint(whole)[..24].to_string();
    let entry = format!("lidra{print}");
    let kept = |name: &str| packages::cache().join("c").join(format!("{name}-{print}"));
    let strict = ["-Wno-everything", "-Werror=incompatible-pointer-types", "-Werror=int-conversion", "-Werror=implicit-function-declaration"];
    let compile = |from: &Path, to: &Path, how: &[&str]| {
        let mut command = Command::new("clang");
        command.args(["-std=gnu11", "-O2", "-fPIC", "-c", "-o"]).arg(to).arg(from).args(how).args(&found.flags);
        command
    };
    // The library's own machine code has the last word on whether the shapes fit.
    let bridge_at = kept("bridge");
    let fits = seal::filled(&bridge_at, |half| {
        let source = half.join("bridge.c");
        write(&source, &bridge)?;
        let named = [format!("-Dlidra_entry={entry}"), format!("-Dlidra_ask={entry}_ask")];
        match seal::all_at_once(vec![compile(&source, &half.join("0.o"), &[&strict[..], &[&named[0], &named[1]]].concat())])? {
            Ok(()) => Ok(Ok(())),
            Err(says) => problems_of(library, &found.header, typings, &says).map(Err),
        }
    })?;
    if let Err(problems) = fits {
        return Ok(Err(problems));
    }
    let of_c = |to: &Path| seal::of_c(&bridge, &found.sources, &found.flags, to);
    let source = seal::Source { name: &library.name, print: &print, make: &of_c, fast: how.fast };
    // @spec WASM-040
    let inside = match &found.closed {
        _ if !how.wasm => None,
        Some(why) => Some(Err(why.clone())),
        None if direct => Some(seal::direct(&print, &bridge, &entry, &found.sources, &found.flags)?.map(|linked| Inside::Direct(entry.clone(), linked))),
        None => Some(seal::whole(&source)?.map(Inside::Sealed)),
    };
    let done = |place: Place, linked: Vec<String>| Ok(Ok(Built { library: library.clone(), print: print.clone(), place, linked, together, access, watch: None, glued, inside }));
    let why = match &found.closed {
        _ if direct => String::new(),
        Some(why) => why.clone(),
        None if together => "its import says together, and a sealed library makes one call at a time".into(),
        None => match seal::seal(&source)? {
            Ok(sealed) => return done(Place::Sealed(sealed.entry), sealed.linked),
            Err(why) => why,
        },
    };
    let home = kept("native");
    let objects = |home: &Path| (0..found.sources.len()).map(|at| home.join(format!("{}.o", at + 1))).collect::<Vec<_>>();
    seal::filled(&home, |half| {
        let own = objects(half);
        let commands = found.sources.iter().zip(&own).map(|(from, to)| compile(from, to, &seal::LENIENT)).collect();
        seal::all_at_once(commands)?.map_err(|says| format!("Clang could not build {}:\n{says}", library.name))?;
        let parts: Vec<PathBuf> = [bridge_at.join("0.o")].into_iter().chain(own).collect();
        link_helper(half, &entry, &parts, &found.links, &library.name, glued)?;
        Ok(Ok::<(), ()>(()))
    })?
    .expect("what goes wrong here is told above");
    if !direct {
        return done(Place::Helper(home.join(HELPER_NAME), why), vec![]);
    }
    let linked = [bridge_at.join("0.o")].into_iter().chain(objects(&home)).map(|path| path.display().to_string());
    done(Place::Direct(entry.clone()), linked.chain(found.links.iter().cloned()).collect())
}

/// Makes the program that runs a library beside the main one, from the library's parts.
pub fn link_helper(half: &Path, entry: &str, parts: &[PathBuf], links: &[String], name: &str, glued: bool) -> Result<(), String> {
    let source = half.join("helper.c");
    write(&source, &helper(glued))?;
    let mut link = Command::new("clang");
    link.args(["-std=gnu11", "-O2", "-w", &format!("-Dlidra_entry={entry}"), &format!("-Dlidra_ask={entry}_ask"), "-o"]).arg(half.join(HELPER_NAME)).arg(&source).args(parts).args(links).arg("-lpthread");
    if cfg!(windows) {
        // Clang's own DLLs are not there on another machine.
        link.arg("-static");
    }
    seal::all_at_once(vec![link])?.map_err(|says| format!("Clang could not link {name}:\n{says}"))
}

pub(super) fn write(to: &Path, text: &str) -> Result<(), String> {
    fs::write(to, text).map_err(|why| format!("Lidra could not write {}: {why}", to.display()))
}

/// The C of the program that runs a library beside the main one.
pub(super) fn helper(glued: bool) -> String {
    let own = if glued { GLUED_HELPER } else { HELPER };
    format!("#include <stdint.h>\n#include <stdlib.h>\n#include <stdio.h>\n#include <stdbool.h>\nvoid lidra_entry(const char *, char **, int64_t *);\n{own}")
}

/// Builds the helper in which a library is watched for data races. One with source is
/// built with its compiler's detector, and any other is run by Valgrind. Each writes what
/// it finds in the folder that `LIDRA_WATCHED` names.
// @spec RACE-020, RACE-021, RACE-022
pub fn watch(built: &Built, found: &Found) -> Result<Watch, String> {
    let entry = [format!("-Dlidra_entry=lidra{}", built.print), format!("-Dlidra_ask=lidra{}_ask", built.print)];
    let bridge = packages::cache().join("c").join(format!("bridge-{}", built.print)).join("bridge.c");
    // Starts one helper that has nothing to do, and so ends at once.
    let starts = |helper: &Path| Command::new(helper).arg("1").env("LIDRA_WATCHED", std::env::temp_dir()).output().is_ok_and(|done| done.status.success());
    let run = |home: &Path, script: &str| -> Result<(), String> {
        let path = home.join("run");
        write(&path, &format!("#!/bin/sh\nhere=$(dirname \"$0\")\n{script}\n"))?;
        #[cfg(unix)]
        fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o755)).map_err(|why| format!("Lidra could not write {}: {why}", path.display()))?;
        Ok(())
    };
    let print = fingerprint(format!("{}\0{}", built.print, helper(built.glued)))[..24].to_string();
    let home = |by: &str| packages::cache().join("c").join(format!("{by}-{print}"));
    if cfg!(windows) {
        return Ok(Watch::No("Lidra cannot do that on Windows yet".into()));
    }
    if found.closed.is_none() {
        for compiler in ["clang", "gcc"] {
            let home = home(&format!("watched-{compiler}"));
            let made = seal::filled(&home, |half| {
                let source = half.join("helper.c");
                write(&source, &helper(built.glued))?;
                let object = |from: &Path, to: &str, how: &[&str]| {
                    let mut command = Command::new(compiler);
                    command.args(["-std=gnu11", "-O1", "-g", "-fPIC", "-w", "-c", "-o"]).arg(half.join(to)).arg(from).args(&entry).args(how).args(&found.flags);
                    command
                };
                let watched = ["-fsanitize=thread"];
                let mut commands = vec![object(&source, "helper.o", &["-DLIDRA_WATCH"]), object(&bridge, "0.o", &watched)];
                commands.extend(found.sources.iter().enumerate().map(|(at, from)| object(from, &format!("{}.o", at + 1), &watched)));
                let count = commands.len() - 1;
                let Ok(Ok(())) = seal::all_at_once(commands) else { return Ok(Err(())) };
                let mut link = Command::new(compiler);
                link.args(watched).arg("-o").arg(half.join(HELPER_NAME)).arg(half.join("helper.o")).args((0..count).map(|at| half.join(format!("{at}.o")))).args(&found.links).arg("-lpthread");
                let Ok(Ok(())) = seal::all_at_once(vec![link]) else { return Ok(Err(())) };
                run(half, &format!("TSAN_OPTIONS=\"exitcode=0 log_path='$LIDRA_WATCHED/{}'\" exec \"$here/helper\" \"$@\"", built.print))?;
                Ok(Ok(()))
            })?;
            if made.is_ok() && starts(&home.join("run")) {
                return Ok(Watch::Detector(home.join("run")));
            }
        }
        return Ok(Watch::No("neither Clang nor GCC could build it with ThreadSanitizer. Install that: sudo apt install gcc".into()));
    }
    if !cfg!(target_os = "linux") {
        return Ok(Watch::No("it has no source here, and Lidra can watch such a library only on Linux".into()));
    }
    let valgrind = std::env::var("LIDRA_VALGRIND").unwrap_or_else(|_| "valgrind".into());
    if !Command::new(&valgrind).arg("--version").output().is_ok_and(|done| done.status.success()) {
        return Ok(Watch::No("Valgrind is missing. Install it: sudo apt install valgrind".into()));
    }
    let home = home("watched-valgrind");
    seal::filled(&home, |half| {
        let source = half.join("helper.c");
        write(&source, &helper(built.glued))?;
        let mut link = Command::new("clang");
        link.args(["-std=gnu11", "-O1", "-g", "-w", "-DLIDRA_WATCH"]).args(&entry).arg("-o").arg(half.join(HELPER_NAME)).arg(&source).arg(bridge.with_file_name("0.o")).args(&found.links).arg("-lpthread");
        seal::all_at_once(vec![link])?.map_err(|says| format!("Clang could not link {}:\n{says}", built.library.name))?;
        run(half, &format!("exec \"${{LIDRA_VALGRIND:-valgrind}}\" -q --tool=helgrind --log-file=\"$LIDRA_WATCHED/{}.%p\" \"$here/helper\" \"$@\"", built.print))?;
        Ok(Ok::<(), ()>(()))
    })?
    .expect("what goes wrong here is told above");
    Ok(if starts(&home.join("run")) { Watch::Valgrind(home.join("run")) } else { Watch::No("Valgrind could not start it".into()) })
}

/// What Clang says about the shapes, at their lines.
pub(super) fn problems_of(library: &Library, header: &Header, typings: &Typings, says: &str) -> Result<Vec<Problem>, String> {
    let mut problems: Vec<Problem> = Vec::new();
    let mut seen = BTreeSet::new();
    for line in says.lines() {
        let Some((place, what)) = line.strip_prefix("lidra-shape:").and_then(|rest| rest.split_once(": error: ")) else { continue };
        let Some(at) = place.split(':').next().and_then(|line| line.parse::<usize>().ok()).filter(|at| seen.insert(*at)) else { continue };
        let Some(shape) = at.checked_sub(1).and_then(|at| typings.shapes.get(at)) else { continue };
        let missing = what.strip_prefix("use of undeclared identifier '").and_then(|rest| rest.split_once('\''));
        let mut problem = Problem::new(shape.span, missing.map_or(format!("this line does not fit the header: {what}"), |(name, _)| format!("{} has no {name}", library.name)));
        if let Some(function) = header.function(shape.theirs.as_ref().unwrap_or(&shape.name.text)) {
            problem = problem.note(format!("in C: {}", function.written()));
        }
        problems.push(problem);
    }
    if problems.is_empty() { Err(format!("Clang could not build the C that calls {}:\n{says}", library.name)) } else { Ok(problems) }
}
