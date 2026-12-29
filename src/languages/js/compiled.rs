//! Compiles JavaScript libraries into programs for the command line that are WebAssembly,
//! with Porffor and Clang. No JavaScript engine goes in.
//! docs/intent/webjs/webjs-design.md

use crate::languages::imports::packages;
use crate::shared::fingerprint::fingerprint;
use crate::compiler::ast::source::Span;
use crate::languages::imports::typer::fetched;
use crate::compiler::output::wasm::{self, EMULATED, JUMPS};
use crate::languages::js::webjs::{self, write, Scripts};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The version of Porffor that is used, 0.0.0-alpha.29, and where it is.
const PORFFOR: (&str, &str) = ("https://github.com/CanadaHonk/porffor", "224be45c7bc88b3f1d282f75b5854ae4bda69230");

/// What puts libraries together and starts them.
const COMPILE: &str = include_str!("../../library/native/wasm/compile.mjs");
/// What a library finds as it starts, and what runs its calls.
const BEFORE: &str = include_str!("../../library/native/wasm/before.js");
const RUNS: &str = concat!(include_str!("helper/shared.mjs"), include_str!("../../library/native/wasm/bytes.js"), include_str!("../../library/native/wasm/compiled.mjs"));
/// The C before and after what Porffor makes.
const HEAD: &str = include_str!("../../library/native/wasm/compiled.h");
const TAIL: &str = include_str!("../../library/native/wasm/compiled.c");
/// A program that starts the libraries and says how that went.
const STARTS: &str = "#include <stdint.h>\n#include <stdio.h>\nconst char *lidra_js_start(int64_t *);\nint main(void) {\n  int64_t size;\n  const char *said = lidra_js_start(&size);\n  if (said) fwrite(said, 1, size, stdout);\n  return !said;\n}\n";

/// The JavaScript libraries of a program, compiled together.
pub struct Compiled {
    folder: PathBuf,
    /// What each that cannot be used needs, in a few words that follow its name.
    lacks: BTreeMap<String, String>,
}

/// Compiles the libraries and starts them, once for each version of them.
// @spec WEBJS-013, WEBJS-040
pub fn compiled(scripts: &Scripts) -> Result<Compiled, String> {
    let names: Vec<&str> = scripts.all.iter().map(|script| script.name.as_str()).collect();
    let own = [COMPILE, webjs::NEEDS.1, BEFORE, RUNS, HEAD, TAIL, include_str!("compiled.rs"), wasm::HOST].concat();
    let print = &fingerprint(format!("{}\0{}\0{}{}{own}", scripts.home.display(), names.join("\0"), webjs::ESBUILD, PORFFOR.1))[..16];
    let folder = packages::cache().join("compiled").join(print);
    if !folder.exists() {
        let half = folder.with_extension(format!("half-{}", std::process::id()));
        let work = Work { folder: &half, esbuild: webjs::esbuild()?, porffor: porffor()?, home: &scripts.home };
        let made = work.all(&names);
        // Another Lidra may have been quicker.
        if made.is_err() || fs::rename(&half, &folder).is_err() {
            let _ = fs::remove_dir_all(&half);
        }
        made?;
    }
    let said = fs::read_to_string(folder.join("lacks.txt")).map_err(|why| format!("Lidra could not read {}: {why}", folder.display()))?;
    let lacks = said.lines().filter_map(|line| line.split_once('\t')).map(|(name, what)| (name.to_string(), what.to_string())).collect();
    Ok(Compiled { folder, lacks })
}

/// The file with Porffor's compiler, which is fetched once.
fn porffor() -> Result<PathBuf, String> {
    let (address, commit) = PORFFOR;
    let folder = packages::cache().join("tools").join(format!("porffor-{}", &fingerprint([commit, webjs::ESBUILD, COMPILE].concat())[..12]));
    fetched(&folder, "Porffor, to compile JavaScript libraries", |half| {
        let from = half.join("source");
        fs::create_dir_all(&from).map_err(|why| format!("Lidra could not make {}: {why}", from.display()))?;
        for words in [&["init", "-q"][..], &["fetch", "-q", "--depth", "1", address, commit], &["checkout", "-q", "FETCH_HEAD"]] {
            crate::languages::imports::lidra::gits::git(&from, words, None)?.map_err(|says| format!("Lidra could not fetch Porffor from {address}:\n{says}"))?;
        }
        write(&half.join("compile.mjs"), COMPILE)?;
        write(&half.join(webjs::NEEDS.0), webjs::NEEDS.1)?;
        node(half, &["compile.mjs", "compiler"], &[&webjs::esbuild()?, &from, &half.join("porffor.mjs")])?;
        let _ = fs::remove_dir_all(&from);
        Ok(())
    })?;
    Ok(folder.join("porffor.mjs"))
}

fn node(folder: &Path, words: &[&str], paths: &[&Path]) -> Result<String, String> {
    packages::tool(Command::new("node").arg("--no-warnings").args(words).args(paths).current_dir(folder), "node")
}

/// How to have Clang make an object of some C that Porffor made, or of what is beside it.
fn object(folder: &Path, from: &str, speed: &str) -> Command {
    let mut command = wasm::clang();
    command.args(["-w", speed, "-c", "-DLIDRA_ALONE", "-I", "."]).args(JUMPS).args(EMULATED.map(|what| format!("-D_WASI_EMULATED_{what}")));
    command.arg(from).current_dir(folder);
    command
}

/// How much of Clang's work goes into making the libraries small and quick: a little to
/// find out whether they start, and all of it for a program.
const TRIED: (&str, &str) = ("-O0", "tried.o");
const BUILT: (&str, &str) = ("-Oz", "built.o");

/// The making of the libraries in a folder.
struct Work<'w> {
    folder: &'w Path,
    esbuild: PathBuf,
    porffor: PathBuf,
    home: &'w Path,
}

impl Work<'_> {
    fn read(&self, name: &str) -> Result<String, String> {
        fs::read_to_string(self.folder.join(name)).map_err(|why| format!("Lidra could not read {name} in {}: {why}", self.folder.display()))
    }

    /// Finds the libraries that work, and leaves those together in the folder.
    fn all(&self, names: &[&str]) -> Result<(), String> {
        fs::create_dir_all(self.folder).map_err(|why| format!("Lidra could not make {}: {why}", self.folder.display()))?;
        wasm::headers(self.folder)?;
        for (name, code) in [("compile.mjs", COMPILE), webjs::NEEDS, ("before.js", BEFORE), ("runs.mjs", RUNS), ("compiled.h", HEAD), ("starts.c", STARTS), ("jumps.c", wasm::SETJMP)] {
            write(&self.folder.join(name), code)?;
        }
        // Where Clang cannot do these, that is no library's fault.
        for name in ["starts.c", "jumps.c"] {
            wasm::done(object(self.folder, name, "-O0"), "a part of Lidra")?;
        }
        let mut lacks: BTreeMap<&str, String> = BTreeMap::new();
        loop {
            let left: Vec<&str> = names.iter().copied().filter(|name| !lacks.contains_key(name)).collect();
            if left.is_empty() {
                break;
            }
            let before = lacks.len();
            match self.tried(&left)? {
                Ok(said) => lacks.extend(said.into_iter().filter_map(|(name, what)| Some((*left.iter().find(|known| **known == name)?, what))).filter(|(_, what)| !what.is_empty())),
                Err(why) if left.len() == 1 => drop(lacks.insert(left[0], why)),
                // To find out which it is, each is tried alone.
                Err(why) => {
                    for name in &left {
                        match self.tried(&[name])? {
                            Err(why) => drop(lacks.insert(name, why)),
                            Ok(said) => lacks.extend(said.into_iter().filter(|(_, what)| !what.is_empty()).map(|(_, what)| (*name, what))),
                        }
                    }
                    if lacks.len() == before {
                        lacks.extend(left.iter().map(|name| (*name, format!("works alone, and not beside the other libraries: {why}"))));
                    }
                }
            }
            if lacks.len() == before {
                break;
            }
        }
        write(&self.folder.join("lacks.txt"), lacks.iter().map(|(name, what)| format!("{name}\t{what}\n")).collect::<String>())
    }

    /// Compiles these together and starts them. Gives what each says is missing, if
    /// anything, or why they are not compiled.
    fn tried(&self, names: &[&str]) -> Result<Result<Vec<(String, String)>, String>, String> {
        let _ = fs::remove_file(self.folder.join("lacks.txt"));
        let mut words = vec!["compile.mjs", "together"];
        let (esbuild, home) = (self.esbuild.to_string_lossy(), self.home.to_string_lossy());
        words.extend([&*esbuild, &*home]);
        words.extend(names);
        node(self.folder, &words, &[])?;
        if self.folder.join("lacks.txt").exists() {
            return Ok(Err(self.read("lacks.txt")?));
        }
        let cannot = |why: &str| Ok(Err(format!("cannot be compiled: {}", first(why))));
        if let Err(why) = node(self.folder, &[&*self.porffor.to_string_lossy(), "c", "libraries.mjs", "-o", "libraries.c"], &[]) {
            return cannot(&why);
        }
        write(&self.folder.join("libraries.c"), whole(&self.read("libraries.c")?)?)?;
        let mut command = object(self.folder, "libraries.c", TRIED.0);
        command.args(["-o", TRIED.1]);
        if let Err(why) = wasm::done(command, "a library") {
            return cannot(&why);
        }
        let mut link = wasm::clang();
        link.args(["starts.o", "jumps.o", TRIED.1, "-o", "starts.wasm", "-Wl,--strip-debug,--stack-first,-z,stack-size=33554432"]).args(linked()).current_dir(self.folder);
        if let Err(why) = wasm::done(link, "a library") {
            return cannot(&why);
        }
        node(self.folder, &["compile.mjs", "starts"], &[])?;
        let said = self.read("lacks.txt")?;
        // The libraries speak in lines of a name and what is missing, and what ends them does not.
        Ok(if said.contains('\t') { Ok(said.lines().filter_map(|line| line.split_once('\t')).map(|(name, what)| (name.to_string(), what.to_string())).collect()) } else { Err(said) })
    }
}

/// The line that says what is wrong, of what a tool says.
fn first(why: &str) -> String {
    let line = ["undefined symbol", "error:", "Error:"].iter().find_map(|sign| why.lines().find(|line| line.contains(sign))).or(why.lines().last()).unwrap_or_default();
    line.rsplit_once("rror: ").map_or(line, |(_, what)| what).trim().chars().take(160).collect()
}

/// What a program is linked with beside the object.
fn linked() -> Vec<String> {
    EMULATED.iter().map(|what| format!("-lwasi-emulated-{}", what.to_lowercase().replace('_', "-"))).chain(["-lm".into()]).collect()
}

/// Puts what Lidra needs around the C that Porffor made.
fn whole(code: &str) -> Result<String, String> {
    // What a call to one of the functions in `compiled.mjs` looks like. The first of what each
    // is given are what JavaScript calls `new.target` and `this`, where it has them.
    let call = |name: &str, given: usize| {
        // Such as `PORF_CC jsval p_1paph0_lidraTake_m1paph0(jsval, jsval, jsval);`.
        let declared = code.lines().filter_map(|line| line.strip_prefix("PORF_CC jsval p_")?.strip_suffix(");")?.split_once('('));
        let (whole, types) = declared.into_iter().find(|(whole, _)| whole.split('_').any(|part| part == name)).ok_or_else(|| unknown(name))?;
        let count = if types == "void" { 0 } else { types.split(',').count() };
        let own = std::iter::repeat_n("JV_UNDEFINED", count.saturating_sub(given)).map(String::from);
        Ok::<_, String>(format!("(void)p_{whole}({})", own.chain((0..given).map(|at| format!("it{at}"))).collect::<Vec<_>>().join(", ")))
    };
    let mut made = format!("#include \"compiled.h\"\n{code}");
    for (from, to) in [
        ("\nstatic void porf_gc_collect(int minor) {\n", "\nstatic void porf_gc_collect(int minor) {\n  if (!lidra_js_between) { lidra_js_full = true; return; }\n"),
        ("\nint main(int argc, char** argv) {\n", "\nstatic int lidra_js_main(int argc, char** argv) {\n"),
        // Two values in place of the address of a pair make functions with `try` half as large.
        ("#if defined(__clang__) && defined(__aarch64__)\n#define PORF_CC", "#if defined(__clang__)\n#define PORF_CC"),
        ("#define PORF_ARENA_RESERVE (1ull << 26)\n", "#define PORF_ARENA_RESERVE (1ull << 28)\n"),
    ] {
        if !made.contains(from) {
            return Err(unknown(from));
        }
        made = made.replacen(from, to, 1);
    }
    made = kept(&made);
    made = made.replace("\"porffor: out of memory", "\"a JavaScript library ran out of memory").replace("\"porffor: ", "\"a JavaScript library could not go on: ");
    made += &format!("\n#define lidra_js_take(it0) {}\n#define lidra_js_drop(it0, it1) {}\n#define lidra_js_gone_one() {}\n#define lidra_js_turn() {}\n", call("lidraTake", 1)?, call("lidraDrop", 2)?, call("lidraGone", 0)?, call("lidraTurn", 0)?);
    Ok(made + TAIL)
}

/// Has Clang leave functions as they are that change a `volatile` value between `setjmp` and
/// `longjmp`. From some version before 23 on, it forgets such a change where the value is
/// two values to it, as `PORF_CC` has it.
// @spec WEBJS-010
fn kept(code: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    let mut top = 0;
    for line in code.lines() {
        if line.starts_with("PORF_CC ") && line.ends_with('{') {
            top = lines.len();
        } else if line.starts_with("  volatile jsval ") && lines[top].starts_with("PORF_CC ") {
            lines[top].insert_str(0, "__attribute__((optnone, noinline)) ");
        }
        lines.push(line.into());
    }
    lines.join("\n") + "\n"
}

fn unknown(what: &str) -> String {
    format!("Porffor made C that Lidra does not know: it has no {}. That is a fault in Lidra, not in your file.", what.trim())
}

impl Compiled {
    /// What Clang puts into a program that calls the libraries.
    // @spec WEBJS-013
    pub fn parts(&self) -> Result<Vec<String>, String> {
        let built = self.folder.join(BUILT.1);
        if !built.exists() {
            let half = self.folder.join(format!("{}-{}", std::process::id(), BUILT.1));
            let mut command = object(&self.folder, "libraries.c", BUILT.0);
            command.arg("-o").arg(&half);
            wasm::done(command, "the JavaScript libraries")?;
            fs::rename(&half, &built).map_err(|why| format!("Lidra could not write {}: {why}", built.display()))?;
        }
        Ok([built.to_string_lossy().into_owned()].into_iter().chain(linked()).collect())
    }
}

/// What keeps libraries out of a program for the command line: where, in a few words, and whole.
// @spec WEBJS-040, WEBJS-021
pub fn bars(scripts: &Scripts) -> Vec<(Span, String, String)> {
    let compiled = match compiled(scripts) {
        Ok(compiled) => compiled,
        Err(why) => return vec![(scripts.all[0].span, "Lidra could not compile its libraries".into(), format!("Lidra could not compile the libraries for a .wasm file: {why}"))],
    };
    let bar = |script: &webjs::Script| {
        let (name, span) = (&script.name, script.span);
        if let Some(what) = compiled.lacks.get(name) {
            let more = if what.starts_with("needs") && !what.contains("which") { ", which a .wasm file does not have" } else { "" };
            return Some((span, format!("{name} {what}"), format!("{name} {what}{more}")));
        }
        let (kind, does, what) = [("Files", "reach files", "files"), ("Programs", "run programs", "other programs"), ("Network", "reach the network", "the network")].into_iter().find(|(kind, ..)| script.access.iter().any(|known| known == kind))?;
        Some((span, format!("{name} may {does}"), format!("the import of {name} says access {kind}, and a library in a .wasm file has no way to {what}")))
    };
    scripts.all.iter().filter_map(bar).collect()
}
