//! LLVM and its linker inside the tool, which starts itself again to use them. With the
//! runtimes that it holds, it builds a program where no compiler is installed.

use super::ready::{once, write};
use crate::shared::fingerprint::fingerprint;
use crate::shared::names::cache;
use std::path::{Path, PathBuf};
use std::process::Command;

/// What the tool is told when it starts itself to use LLVM.
pub const COMMAND: &str = "llvm-inside";

/// A runtime that was built before the tool.
pub struct Held {
    /// What it was made from, as a fingerprint.
    pub key: &'static str,
    /// What it has, and what each program fills in.
    pub names: &'static str,
    pub object: &'static [u8],
    /// Its small functions, and the heads of the rest.
    pub small: &'static str,
    /// How a program for WebAssembly or Windows is linked with it, a word to a line.
    pub link: &'static str,
}

/// The runtimes, and the files that programs are linked with.
const HELD: (&[Held], &[(&str, &[u8])]) = include!(concat!(env!("OUT_DIR"), "/held.rs"));

/// The runtime that these texts tell from others, if the tool holds it.
pub fn held(key: &str) -> Option<&'static Held> {
    HELD.0.iter().find(|held| held.key == key)
}

/// Something that the tool holds, as a file, since the linker takes nothing else.
fn as_file(name: &str, holds: &[u8]) -> Result<PathBuf, String> {
    kept(name, |path| std::fs::write(path, holds).map_err(|why| cannot_write(path, &why)))
}

fn cannot_write(path: &Path, why: &std::io::Error) -> String {
    format!("Lidra could not write {}: {why}", path.display())
}

/// A file that is made once for the whole machine.
fn kept(name: &str, make: impl FnOnce(&Path) -> Result<(), String>) -> Result<PathBuf, String> {
    let folder = cache().join("runtime").join("inside");
    let path = folder.join(name);
    once(&folder, || path.exists(), || {
        // Whoever sees it sees all of it.
        let begun = folder.join(format!("{name}.part"));
        make(&begun)?;
        std::fs::rename(&begun, &path).map_err(|why| cannot_write(&path, &why))
    })?;
    Ok(path)
}

#[cfg(lidra_llvm)]
mod back {
    use std::ffi::{c_char, c_int, CString};
    extern "C" {
        fn lidra_machine_code(program: *const c_char, to: *const c_char, speed: c_int) -> c_int;
        fn lidra_link(count: c_int, words: *const *const c_char) -> c_int;
    }

    fn for_c(word: &str) -> CString {
        CString::new(word).expect("a path has no zero in it")
    }

    pub fn machine_code(program: &str, to: &str, speed: i32) -> i32 {
        let (program, to) = (for_c(program), for_c(to));
        // Both last until it is over.
        unsafe { lidra_machine_code(program.as_ptr(), to.as_ptr(), speed) }
    }

    pub fn link(words: &[String]) -> i32 {
        let words: Vec<CString> = words.iter().map(|word| for_c(word)).collect();
        let all: Vec<*const c_char> = words.iter().map(|word| word.as_ptr()).collect();
        unsafe { lidra_link(all.len() as c_int, all.as_ptr()) }
    }
}

/// The work of the process that uses LLVM, whose exit code this gives.
pub fn work(words: &[String]) -> u8 {
    if let [what, to] = words {
        if what == "hold" {
            return hold(Path::new(to)).map_or_else(|why| { eprintln!("{why}"); 1 }, |()| 0);
        }
    }
    #[cfg(lidra_llvm)]
    let done = match words {
        [what, program, to, how] if what == "code" => back::machine_code(program, to, how.parse().unwrap_or(0)),
        [what, speed, count, words @ ..] if what == "build" => build_here(speed.parse().unwrap_or(0), words.split_at(count.parse().unwrap_or(0))),
        [what, words @ ..] if what == "link" => back::link(words),
        _ => 1,
    };
    #[cfg(not(lidra_llvm))]
    let done = 1;
    u8::from(done != 0)
}

/// Turns the pieces of a program into machine code side by side, and links them.
#[cfg(lidra_llvm)]
fn build_here(speed: i32, (pieces, words): (&[String], &[String])) -> i32 {
    let done = std::thread::scope(|scope| {
        let begun: Vec<_> = pieces.iter().map(|piece| scope.spawn(move || back::machine_code(piece, word(&Path::new(piece).with_extension("o")), speed))).collect();
        begun.into_iter().map(|one| one.join().unwrap_or(1)).fold(0, i32::max)
    });
    if done == 0 { back::link(words) } else { done }
}

/// Has Clang build every runtime that a program can need, into a folder. A tool that is then
/// built with `LIDRA_HOLDS` naming the folder holds them.
fn hold(to: &Path) -> Result<(), String> {
    const SAMPLES: [(&str, &str); 2] = [("hello.lid", include_str!("../../../../examples/hello.lid")), ("calculator_screen.lid", include_str!("../../../../examples/calculator_screen.lid"))];
    let cannot = |what: &Path, why: std::io::Error| format!("Lidra could not write {}: {why}", what.display());
    let to = std::path::absolute(to).map_err(|why| cannot(to, why))?;
    let work = to.join("work");
    std::fs::create_dir_all(&work).map_err(|why| cannot(&work, why))?;
    for (name, code) in SAMPLES {
        std::fs::write(work.join(name), code).map_err(|why| cannot(&work.join(name), why))?;
    }
    let own = std::env::current_exe().map_err(|why| format!("Lidra could not find itself: {why}"))?;
    let each = &|words: &[&str]| {
        let done = Command::new(&own).args(words).current_dir(&work).env(super::ready::HOLD, &to).env("LIDRA_CACHE", work.join("cache")).output().map_err(|why| format!("Lidra could not start itself: {why}"))?;
        if done.status.success() { Ok(()) } else { Err(format!("lidra {} failed:\n{}", words.join(" "), String::from_utf8_lossy(&done.stderr))) }
    };
    let all = [&["test", "hello.lid"][..], &["build", "hello.lid"], &["test", "hello.lid", "--wasm"], &["build", "hello.lid", "--wasm"], &["build", "calculator_screen.lid", "--page"]];
    std::thread::scope(|scope| {
        let begun = all.map(|words| scope.spawn(move || each(words)));
        begun.into_iter().try_for_each(|one| one.join().unwrap_or_else(|_| Err("Lidra could not build a runtime".into())))
    })?;
    std::fs::remove_dir_all(&work).map_err(|why| cannot(&work, why))
}

/// Starts the tool again for this work.
// @spec LLVM-003
fn start(words: &[&str]) -> Result<(), String> {
    let own = std::env::current_exe().map_err(|why| format!("Lidra could not find itself: {why}"))?;
    let done = Command::new(own).arg(COMMAND).args(words).output().map_err(|why| format!("Lidra could not start itself: {why}"))?;
    if done.status.success() {
        return Ok(());
    }
    let said = String::from_utf8_lossy(&done.stderr).into_owned() + &String::from_utf8_lossy(&done.stdout);
    let said = if said.trim().is_empty() { format!("LLVM ended without an answer ({})", done.status) } else { said };
    Err(format!("Lidra could not build this. That is a fault in Lidra, not in your file.\n{}", said.trim_end()))
}

fn word(path: &Path) -> &str {
    path.to_str().expect("Lidra names its own files")
}

/// Turns a program in LLVM's form into machine code beside it.
pub fn machine_code(program: &Path, speed: i32) -> Result<PathBuf, String> {
    let object = program.with_extension("o");
    start(&["code", word(program), word(&object), &speed.to_string()])?;
    Ok(object)
}

/// The names in Linux's own libraries that programs use, each with its library and the
/// version of it that has them.
const LINUX: &str = include_str!("linux.txt");

/// A stand-in for one of Linux's own libraries, which has its names and no code. What runs
/// the program finds the real one.
// @spec LLVM-001, LLVM-004
fn stand_in(library: &str, name: &str) -> Result<PathBuf, String> {
    let key = fingerprint(format!("{LINUX}{}", std::env::consts::ARCH));
    kept(&format!("{key}-{name}"), |path| {
        let mut versions: std::collections::BTreeMap<String, Vec<&str>> = Default::default();
        let mut code = format!("target triple = \"{}-unknown-linux-gnu\"\n", std::env::consts::ARCH);
        for line in LINUX.lines() {
            let parts: Vec<&str> = line.split(' ').collect();
            let [of, own, version, rest @ ..] = parts.as_slice() else { continue };
            if *of != library {
                continue;
            }
            code += &if rest.is_empty() { format!("define void @{own}() {{\n  ret void\n}}\n") } else { format!("@{own} = global ptr null\n") };
            // Linux on ARM starts at 2.17.
            let number = |version: &str| -> Vec<u32> { version.split('.').filter_map(|part| part.parse().ok()).collect() };
            let version = if cfg!(target_arch = "aarch64") && number(version) < number("2.17") { "2.17" } else { version };
            versions.entry(version.into()).or_default().push(own);
        }
        let script: String = versions.iter().map(|(version, names)| format!("GLIBC_{version} {{ global: {}; }};\n", names.join("; "))).collect();
        let (from, told) = (path.with_extension("ll"), path.with_extension("versions"));
        write(&from, &code)?;
        write(&told, &script)?;
        let object = machine_code(&from, 0)?;
        start(&["link", "ld.lld", "-shared", "-soname", name, "--version-script", word(&told), "-o", word(path), word(&object)])?;
        let _ = [from, told, object].map(std::fs::remove_file);
        Ok(())
    })
}

/// Builds a program from the pieces of what it does in LLVM's form and the runtime that the tool holds.
/// The higher `speed`, from 0 to 2, the longer that takes and the shorter the program runs.
/// The linker is given these `more` words.
// @spec LLVM-001, LLVM-012, LLVM-021
pub fn build(pieces: &[PathBuf], held: &Held, program: &Path, speed: i32, more: &[String]) -> Result<(), String> {
    let objects: Vec<PathBuf> = pieces.iter().map(|piece| piece.with_extension("o")).collect();
    let runtime = as_file(&format!("{}-runtime.o", fingerprint(held.object)), held.object)?;
    if held.link.is_empty() {
        return start_build(pieces, speed, &[&on_linux(&objects, &runtime, program)?, more].concat());
    }
    let linker = if program.extension().is_some_and(|ending| ending == "wasm") { "wasm-ld" } else { "ld.lld" };
    let mut words = vec![linker.to_string()];
    for said in held.link.lines() {
        words.push(match said {
            "BUILT" => word(program).into(),
            "PROGRAM" => {
                words.extend(objects.iter().map(|object| word(object).to_string()));
                continue;
            }
            "RUNTIME" => word(&runtime).into(),
            _ => match said.strip_prefix("FILE ").and_then(|name| HELD.1.iter().find(|(own, _)| *own == name)) {
                Some((name, holds)) => word(&as_file(name, holds)?).into(),
                None => said.into(),
            },
        });
    }
    words.extend_from_slice(more);
    start_build(pieces, speed, &words)
}

/// Has one process turn the pieces into machine code and link them with these words.
fn start_build(pieces: &[PathBuf], speed: i32, link: &[String]) -> Result<(), String> {
    let (speed, count) = (speed.to_string(), pieces.len().to_string());
    let words = ["build", &speed, &count].into_iter().chain(pieces.iter().map(|piece| word(piece))).chain(link.iter().map(String::as_str));
    start(&words.collect::<Vec<_>>())
}

/// How the pieces are linked on Linux.
fn on_linux(objects: &[PathBuf], runtime: &Path, program: &Path) -> Result<Vec<String>, String> {
    let (c, m) = (stand_in("c", "libc.so.6")?, stand_in("m", "libm.so.6")?);
    let starts = if cfg!(target_arch = "aarch64") { "/lib/ld-linux-aarch64.so.1" } else { "/lib64/ld-linux-x86-64.so.2" };
    let words = ["ld.lld", "-pie", "--gc-sections", "--as-needed", "--eh-frame-hdr", "-z", "relro", "-z", "now", "--dynamic-linker", starts, "-o", word(program)];
    Ok(words.into_iter().chain(objects.iter().map(|object| word(object))).chain([word(runtime), word(&c), word(&m)]).map(String::from).collect())
}
