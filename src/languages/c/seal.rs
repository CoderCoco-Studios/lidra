//! Compiles a C library to WebAssembly and that back to C, so that it can be part of
//! a program and still reach nothing of it.

use crate::languages::imports::packages;
pub use crate::shared::names::filled;
use crate::shared::fingerprint::fingerprint;
use crate::compiler::output::wasm::{self, clang, Target, EMULATED};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const TICK: &str = include_str!("helper/tick.h");
const HEAD: &str = include_str!("helper/sealed.h");
const HOST: &str = include_str!("helper/sealed.c");
const ON_WINDOWS: &str = include_str!("helper/sealed_on_windows.h");
const GLUE: &str = include_str!("helper/glue.c");

/// How both WASM's own runtime and what `wasm2c` makes are built.
const RUNTIME: [&str; 4] = ["-O2", "-w", "-DWASM_RT_TRAP_HANDLER=lidra_trapped", "-DWASM_RT_SKIP_SIGNAL_RECOVERY=1"];

/// How both check each address, where nothing can notice a wrong one from outside: on
/// Windows, and in a program that is WebAssembly itself.
const CHECKED: [&str; 3] = ["-DWASM_RT_USE_MMAP=0", "-DWASM_RT_MEMCHECK_BOUNDS_CHECK=1", "-DWASM_RT_MEMCHECK_GUARD_PAGES=0"];

/// How both are built for a package that another program loads or links in. The signals are
/// that program's business.
// @spec CARRIED-001, CALLED-072
const PACKED: [&str; 3] = ["-fPIC", "-fvisibility=hidden", "-DLIDRA_PACKED"];

/// How both are built for a program that is WebAssembly itself.
const INSIDE: [&str; 3] = ["-D_WASI_EMULATED_MMAN", "-D_WASI_EMULATED_SIGNAL", "-D_Thread_local=__attribute__((section(\"lidra_own\")))"];

/// What a library's own code is built with: it is not for Lidra to judge.
pub const LENIENT: [&str; 4] = ["-w", "-Wno-error=implicit-function-declaration", "-Wno-error=int-conversion", "-Wno-error=incompatible-function-pointer-types"];

/// What came of compiling a library to WebAssembly.
pub enum Made {
    Whole,
    /// Why it does not compile.
    Cannot(String),
    /// What is not on this machine, and may be next time.
    Missing(String),
}

/// How many bytes of WebAssembly make a library a big one.
const BIG: u64 = 3_000_000;

/// What a library is made of.
pub struct Source<'s> {
    pub name: &'s str,
    /// What stands for all of it.
    pub print: &'s str,
    /// Compiles it to a file of WebAssembly, with `lidra_entry`, which calls it.
    pub make: &'s dyn Fn(&Path) -> Result<Made, String>,
    /// Whether a big one is made to run fast, which takes minutes, or to be ready soon.
    pub fast: bool,
}

/// A sealed library: the function that calls it, and what a program is built with.
pub struct Sealed {
    pub entry: String,
    pub linked: Vec<String>,
}

/// A library compiled to WebAssembly: where that is kept, and what its function is called.
#[derive(Clone)]
pub struct Whole {
    home: PathBuf,
    pub entry: String,
}

/// What a sealed library is a part of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum On {
    /// A program for this machine.
    Program,
    /// A package that a program in another language uses.
    Package,
    /// A program that is WebAssembly itself.
    Wasm(Target),
}

impl On {
    fn is_wasm(self) -> bool {
        matches!(self, On::Wasm(_))
    }
}

/// Runs commands side by side, and gives what the first that fails says.
pub fn all_at_once(commands: Vec<Command>) -> Result<Result<(), String>, String> {
    let next = std::sync::Mutex::new(commands.into_iter());
    let work = || {
        loop {
            let Some(mut command) = next.lock().expect("no worker panics").next() else { return Ok(Ok(())) };
            let done = command.output().map_err(|why| crate::compiler::output::build::no_clang(&why))?;
            // Windows says so in a code alone.
            if done.status.code() == Some(0xC000_0135_u32 as i32) {
                return Ok(Err(format!("{} does not start, since a DLL that it needs is not on this machine\n  try: OpenSSL 3, which WABT needs, with its bin folder in PATH", command.get_program().to_string_lossy())));
            }
            if !done.status.success() {
                return Ok(Err(String::from_utf8_lossy(&done.stderr).trim_end().to_string()));
            }
        }
    };
    let workers = std::thread::available_parallelism().map_or(1, usize::from);
    let results: Vec<Result<Result<(), String>, String>> = std::thread::scope(|scope| {
        let workers: Vec<_> = (0..workers).map(|_| scope.spawn(work)).collect();
        workers.into_iter().map(|worker| worker.join().expect("a worker does not panic")).collect()
    });
    for result in results {
        if let Err(says) = result? {
            return Ok(Err(says));
        }
    }
    Ok(Ok(()))
}

/// Where `wasm2c` is, and the folders of its headers and its runtime.
struct Tool {
    program: PathBuf,
    include: PathBuf,
    runtime: PathBuf,
}

fn tool() -> Option<Tool> {
    let program = std::env::split_paths(&std::env::var_os("PATH")?).map(|folder| folder.join(format!("wasm2c{}", std::env::consts::EXE_SUFFIX))).find(|path| path.is_file())?;
    let program = crate::languages::imports::packages::real_path(program).ok()?;
    let home = program.parent()?.parent()?;
    let (include, runtime) = (home.join("include"), home.join("share/wabt/wasm2c"));
    (include.join("wasm-rt.h").is_file() && runtime.join("wasm-rt-impl.c").is_file()).then_some(Tool { program, include, runtime })
}

fn cannot(place: &Path) -> impl Fn(std::io::Error) -> String + '_ {
    move |why| format!("Lidra could not write in {}: {why}", place.display())
}

/// Clang for what sealed libraries need.
fn builder(tool: &Tool, on: On, home: &Path) -> Command {
    let mut command = if on.is_wasm() { clang() } else { Command::new("clang") };
    command.args(["-std=gnu11", "-c"]).args(RUNTIME);
    match on {
        On::Program => {
            command.args(CHECKED.iter().filter(|_| cfg!(windows)));
        }
        On::Package => {
            command.args(CHECKED).args(PACKED);
        }
        On::Wasm(target) => {
            command.args(CHECKED).args(INSIDE).args((target == Target::CommandLine).then_some("-DLIDRA_ALONE")).arg("-I").arg(home);
        }
    }
    if !on.is_wasm() {
        command.arg("-I").arg(&tool.include);
    }
    command
}

/// Writes what C for WebAssembly includes. WABT's own headers are copied, since the folder
/// that they are in may hold those of the system too.
fn headers(tool: &Tool, folder: &Path) -> Result<(), String> {
    wasm::headers(folder)?;
    for name in ["wasm-rt.h", "wasm-rt-exceptions.h"] {
        let from = tool.include.join(name);
        if from.is_file() {
            fs::copy(&from, folder.join(name)).map_err(cannot(folder))?;
        }
    }
    Ok(())
}

/// The part that all sealed libraries share, built once.
fn runtime(tool: &Tool, on: On) -> Result<Vec<String>, String> {
    let mut parts: Vec<PathBuf> = fs::read_dir(&tool.runtime).map_err(cannot(&tool.runtime))?.filter_map(|entry| Some(entry.ok()?.path())).filter(|path| path.extension().is_some_and(|end| end == "c")).collect();
    parts.sort();
    // Lidra has its own way back from a call there, and no library throws anything.
    parts.retain(|part| !on.is_wasm() || !part.ends_with("wasm-rt-exceptions-impl.c"));
    let mut whole = format!("{HEAD}\0{HOST}\0{ON_WINDOWS}\0{GLUE}\0{}\0{}\0{}\0{on:?}", RUNTIME.join(" "), CHECKED.join(" "), PACKED.join(" "));
    if on.is_wasm() {
        whole += &format!("{}{}{}", wasm::HOST, wasm::TASKS, INSIDE.join(" "));
    }
    for part in parts.iter().chain([&tool.include.join("wasm-rt.h")]) {
        whole += &fs::read_to_string(part).map_err(|why| format!("Lidra could not read {}: {why}", part.display()))?;
    }
    let home = packages::cache().join("c").join(format!("runtime-{}", &fingerprint(whole)[..24]));
    filled(&home, |half| {
        fs::write(half.join("sealed.h"), HEAD).and_then(|()| fs::write(half.join("sealed.c"), HOST)).and_then(|()| fs::write(half.join("sealed_on_windows.h"), ON_WINDOWS)).and_then(|()| fs::write(half.join("glue.c"), GLUE)).map_err(cannot(half))?;
        if on.is_wasm() {
            headers(tool, half)?;
        }
        let of = |from: &Path, to: usize| {
            let mut command = builder(tool, on, half);
            command.args(wasm::JUMPS.iter().filter(|_| on.is_wasm())).arg("-I").arg(&tool.runtime).arg("-o").arg(half.join(format!("{to}.o"))).arg(from);
            command
        };
        let commands = parts.iter().map(PathBuf::as_path).chain([half.join("sealed.c").as_path(), half.join("glue.c").as_path()]).enumerate().map(|(at, part)| of(part, at)).collect();
        all_at_once(commands)
    })?
    .map_err(|says| format!("Clang could not build what sealed libraries need:\n{says}"))?;
    // The last is for those that run functions of the program.
    Ok((0..=parts.len() + 1).map(|at| home.join(format!("{at}.o")).display().to_string()).collect())
}

/// Compiles a library to WebAssembly, once for each version of it, or says why it cannot be.
// @spec LIB-010, LIB-011
pub fn whole(source: &Source) -> Result<Result<Whole, String>, String> {
    if tool().is_none() {
        return Ok(Err(missing()));
    }
    let print = &fingerprint(format!("{}\0whole", source.print))[..24];
    let home = packages::cache().join("c").join(format!("wasm-{print}"));
    let mut why = None;
    let _ = filled(&home, |half| {
        let parts = half.join("parts");
        fs::create_dir_all(&parts).map_err(cannot(half))?;
        match (source.make)(&parts.join("whole.wasm"))? {
            Made::Whole => crate::shared::names::moved(parts.join("whole.wasm"), half.join("whole.wasm")).map_err(cannot(half))?,
            Made::Missing(what) => {
                why = Some(what);
                return Ok(Err(()));
            }
            Made::Cannot(says) => fs::write(half.join("why"), format!("it does not compile to WebAssembly: {says}")).map_err(cannot(half))?,
        }
        let _ = fs::remove_dir_all(&parts);
        Ok(Ok(()))
    })?;
    if let Some(why) = why.or_else(|| fs::read_to_string(home.join("why")).ok()) {
        return Ok(Err(why));
    }
    Ok(Ok(Whole { entry: format!("lidra{print}"), home }))
}

/// Seals a library into a program for this machine, or says why it cannot be.
// @spec LIB-010, LIB-011, LIB-017, LIB-025
pub fn seal(source: &Source) -> Result<Result<Sealed, String>, String> {
    match whole(source)? {
        Ok(whole) => Ok(Ok(Sealed { linked: linked(&whole, source.name, source.fast, On::Program)?, entry: whole.entry })),
        Err(why) => Ok(Err(why)),
    }
}

/// What a program or a package is built with that has a sealed library inside.
// @spec LIB-010, LIB-017, WASM-040
pub fn linked(whole: &Whole, name: &str, fast: bool, on: On) -> Result<Vec<String>, String> {
    let tool = tool().ok_or_else(missing)?;
    let shared = runtime(&tool, on)?;
    let print = &fingerprint(format!("{}\0{TICK}\0{HEAD}\0{}", whole.entry, shared.join(" ")))[..24];
    let (soon, quick) = (packages::cache().join("c").join(format!("sealed-{print}")), packages::cache().join("c").join(format!("sealed-{print}-fast")));
    // One made to run fast serves for both, and so does one that is not big.
    let is_enough = !fast || on.is_wasm() || soon.exists() && !soon.join("big").exists();
    let home = if quick.exists() || !is_enough { quick } else { soon };
    filled(&home, |half| made(whole, name, fast, on, &tool, half).map(Ok::<(), ()>))?.expect("what goes wrong here is told above");
    let mut linked: Vec<String> = fs::read_dir(&home).map_err(cannot(&home))?.filter_map(|entry| Some(entry.ok()?.path())).filter(|path| path.extension().is_some_and(|end| end == "o")).map(|path| path.display().to_string()).collect();
    linked.sort();
    // Most libraries never run a function of the program, so they do without that part.
    let glued = home.join("glued").exists();
    let last = shared.len() - 1;
    linked.extend(shared.into_iter().enumerate().filter(|(at, _)| *at < last || glued).map(|(_, part)| part));
    Ok(linked)
}

/// Compiles C to WebAssembly.
pub fn of_c(bridge: &str, files: &[PathBuf], flags: &[String], whole: &Path) -> Result<Made, String> {
    let wasm = whole.with_file_name("");
    let from = wasm.join("bridge.c");
    fs::write(&from, bridge).map_err(cannot(&wasm))?;
    let wrong = |says: String| Ok(if can_compile(&wasm)? { Made::Cannot(in_short(&says)) } else { Made::Missing(missing()) });
    let objects: Vec<PathBuf> = (0..=files.len()).map(|at| wasm.join(format!("{at}.o"))).collect();
    if let Err(says) = all_at_once([&from].into_iter().chain(files).zip(&objects).map(|(from, to)| compiled(from, to, flags, &["-DLIDRA_SEALED".into()])).collect())? {
        return wrong(says);
    }
    let mut link = clang();
    link.args(["-mexec-model=reactor", "-Wl,--strip-debug,--stack-first,-z,stack-size=1048576,--export=malloc,--export=free,--export=lidra_entry", "-o"]).arg(whole).args(&objects);
    link.args(["-lm", "-lc-printscan-long-double"]).args(EMULATED.map(|what| format!("-lwasi-emulated-{}", what.to_lowercase().replace('_', "-"))));
    match all_at_once(vec![link])? {
        Err(says) => wrong(says),
        Ok(()) => Ok(Made::Whole),
    }
}

/// Compiles C as a plain part of a program that is WebAssembly, or says why it cannot be.
// @spec WASM-040
pub fn direct(print: &str, bridge: &str, entry: &str, files: &[PathBuf], flags: &[String]) -> Result<Result<Vec<String>, String>, String> {
    let home = packages::cache().join("c").join(format!("wasm-direct-{print}"));
    let objects = |home: &Path| (0..=files.len()).map(|at| home.join(format!("{at}.o"))).collect::<Vec<_>>();
    let made = filled(&home, |half| {
        let from = half.join("bridge.c");
        fs::write(&from, bridge).map_err(cannot(half))?;
        let commands = [&from].into_iter().chain(files).zip(objects(half)).map(|(from, to)| compiled(from, &to, flags, &[format!("-Dlidra_entry={entry}"), format!("-Dlidra_ask={entry}_ask")])).collect();
        match all_at_once(commands)? {
            Ok(()) => Ok(Ok(())),
            Err(says) => Ok(Err(if can_compile(half)? { format!("it does not compile to WebAssembly: {}", in_short(&says)) } else { missing() })),
        }
    })?;
    Ok(made.map(|()| objects(&home).iter().map(|path| path.display().to_string()).collect()))
}

/// How a file of a C library is compiled to WebAssembly.
fn compiled(from: &Path, to: &Path, flags: &[String], more: &[String]) -> Command {
    let mut command = clang();
    command.args(["-std=gnu11", "-O2", "-c"]).args(LENIENT).args(EMULATED.map(|what| format!("-D_WASI_EMULATED_{what}"))).args(flags).args(more).arg("-o").arg(to).arg(from);
    command
}

/// `wasm2c` with a stack that big libraries need. A program for Windows says itself how large
/// its stack is, and WABT's says 1 MB, so a copy says more.
fn with_room(program: &Path) -> Result<PathBuf, String> {
    if !cfg!(windows) {
        return Ok(program.into());
    }
    let home = packages::cache().join("c").join(format!("wasm2c-{}", &fingerprint(format!("{:?}", program.metadata().map(|it| (it.len(), it.modified().ok())).ok()))[..24]));
    let copy = home.join("wasm2c.exe");
    if copy.is_file() {
        return Ok(copy);
    }
    let mut file = fs::read(program).map_err(|why| format!("Lidra could not read {}: {why}", program.display()))?;
    let number = |at: usize| file.get(at..at + 4).map(|four| u32::from_le_bytes([four[0], four[1], four[2], four[3]]) as usize);
    // The size stands 72 bytes into the second header, which follows 24 bytes of the first.
    let Some(size) = number(0x3c).filter(|at| file.get(*at..at + 4) == Some(b"PE\0\0") && file.get(at + 24..at + 26) == Some(&[0x0b, 0x02])).map(|at| at + 24 + 72) else { return Ok(program.into()) };
    let Some(room) = file.get_mut(size..size + 8) else { return Ok(program.into()) };
    room.copy_from_slice(&(256u64 << 20).to_le_bytes());
    filled(&home, |half| fs::write(half.join("wasm2c.exe"), &file).map_err(cannot(half)).map(Ok::<(), ()>))?.expect("what goes wrong here is told above");
    Ok(copy)
}

/// Turns a library's WebAssembly back to C, and builds that.
fn made(whole: &Whole, title: &str, fast: bool, on: On, tool: &Tool, half: &Path) -> Result<(), String> {
    let folder = half.join("wasm");
    fs::create_dir_all(&folder).map_err(cannot(half))?;
    let (name, whole) = (whole.entry.as_str(), whole.home.join("whole.wasm"));
    // Big ones are compiled in several parts at once.
    let size = fs::metadata(&whole).map_err(cannot(half))?.len();
    let parts = if size > BIG { 16 } else if size > 300_000 { 8 } else { 1 };
    let is_big = size > BIG;
    let speed = if !is_big && (!on.is_wasm() || size < 300_000) { "-O2" } else if fast || on.is_wasm() { "-O1" } else { "-O0" };
    if is_big {
        fs::write(half.join("big"), "").map_err(cannot(half))?;
    }
    let mut back = Command::new(with_room(&tool.program)?);
    if let (true, Some(own)) = (cfg!(windows), tool.program.parent()) {
        let path = std::env::var_os("PATH").unwrap_or_default();
        back.env("PATH", std::env::join_paths([own.to_path_buf()].into_iter().chain(std::env::split_paths(&path))).unwrap_or(path));
    }
    back.arg(&whole).args(["-n", name, &format!("--num-outputs={parts}"), "-o"]).arg(folder.join("back.c"));
    all_at_once(vec![back])?.map_err(|says| format!("wasm2c could not read {title}:\n{says}"))?;
    fs::write(folder.join("tick.h"), TICK).and_then(|()| fs::write(folder.join("sealed.h"), HEAD)).map_err(cannot(half))?;
    if on.is_wasm() {
        headers(tool, &folder)?;
    }
    let read = |path: &Path| fs::read_to_string(path).map_err(|why| format!("Lidra could not read {}: {why}", path.display()));
    let head = read(&folder.join("back.h"))?;
    // What it asks for, in the order that it does.
    let start = head.split_once(&format!("wasm2c_{name}_instantiate(")).and_then(|(_, rest)| rest.split(')').next()).unwrap_or_default();
    let asks: String = start.split(',').skip(1).map(|part| if part.contains("w2c_lidra*") { ", 0" } else { ", world" }).collect();
    // What a library without a start of its own has instead.
    let first = ["0x5Finitialize", "0x5F_wasm_call_ctors"].into_iter().find(|first| head.contains(&format!("w2c_{name}_{first}("))).ok_or("The library has no start")?;
    let glued = head.contains("w2c_lidra_call(");
    if glued {
        fs::write(half.join("glued"), "").map_err(cannot(half))?;
    }
    fs::write(folder.join("call.c"), call(name, &asks, first, glued)).map_err(cannot(half))?;
    let mut from = vec![folder.join("call.c")];
    let listed = fs::read_dir(&folder).map_err(cannot(half))?.filter_map(|entry| Some(entry.ok()?.path()));
    for path in listed.filter(|path| path.extension().is_some_and(|end| end == "c") && path.file_name().is_some_and(|name| name.to_string_lossy().starts_with("back"))) {
        fs::write(&path, watched(&gathered(&read(&path)?))).map_err(cannot(half))?;
        from.push(path);
    }
    let commands = from.iter().enumerate().map(|(at, path)| {
        let mut command = builder(tool, on, &folder);
        command.arg(speed).arg("-include").arg(crate::languages::c::header::written(&folder.join("tick.h"))).arg("-o").arg(half.join(format!("{at}.o"))).arg(path);
        command
    });
    all_at_once(commands.collect())?.map_err(|says| format!("Clang could not build {} from its WebAssembly:\n{says}", title))?;
    let _ = fs::remove_dir_all(&folder);
    Ok(())
}

/// Has one loop fill the memory, since Go's packages have tens of thousands of pieces, and
/// a function with as many lines takes Clang more memory than most machines have.
fn gathered(code: &str) -> String {
    const START: &str = "  LOAD_DATA(instance->w2c_memory, ";
    let Some(from) = code.find(START) else { return code.into() };
    let mut to = from;
    let mut pieces = String::new();
    for line in code[from..].split_inclusive('\n') {
        let Some(piece) = line.strip_prefix(START).and_then(|rest| rest.trim_end().strip_suffix(");")).filter(|piece| piece.starts_with(|first: char| first.is_ascii_digit())) else { break };
        pieces += &format!("    {{{piece}}},\n");
        to += line.len();
    }
    if to == from {
        return code.into();
    }
    format!("{}  static const struct {{ u32 at; const u8 *from; u32 size; }} all[] = {{\n{pieces}  }};\n  for (u32 i = 0; i < sizeof all / sizeof *all; i++) LOAD_DATA(instance->w2c_memory, all[i].at, all[i].from, all[i].size);\n{}", &code[..from], &code[to..])
}

/// Has every loop look now and then whether the call is to stop.
// @spec LIB-022
fn watched(code: &str) -> String {
    let mut made = String::with_capacity(code.len() + code.len() / 50);
    for line in code.split_inclusive('\n') {
        let is_loop = line.trim_start().strip_prefix("var_L").and_then(|rest| rest.split_once(':')).is_some_and(|(number, _)| !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()));
        match line.find(':').filter(|_| is_loop) {
            Some(end) => made += &format!("{} LIDRA_TICK{}", &line[..=end], &line[end + 1..]),
            None => made += line,
        }
    }
    made
}

/// The C that has a library's parts ready for what all of them share.
fn call(name: &str, world: &str, first: &str, glued: bool) -> String {
    let (ask, asks, again) = if glued {
        (format!("void {name}_ask(const char *, int64_t, char **, int64_t *);\n"), format!("  library.world.ask = {name}_ask;\n"), "  if (library.world.asking) return lidra_again(&library, name, message, size, answer, answered, access, stop, why);\n")
    } else {
        Default::default()
    };
    format!(
        "#include \"back.h\"
#include \"sealed.h\"
{ask}static w2c_{name} its;
static void made(void *it, lidra_world *world) {{
  wasm2c_{name}_instantiate(it{world});
  w2c_{name}_{first}(it);
}}
static void ended(void *it) {{ wasm2c_{name}_free(it); }}
static u32 room(void *it, u32 size) {{ return w2c_{name}_malloc(it, size); }}
static void dropped(void *it, u32 at) {{ w2c_{name}_free(it, at); }}
static void called(void *it, u32 message, u32 answer, u32 size) {{ w2c_{name}_lidra_entry(it, message, answer, size); }}
void {name}(const char *name, const char *message, int64_t size, char **answer, int64_t *answered, const char *access, bool (*stop)(void), char *why) {{
  static lidra_library library = {{&its, made, ended, room, dropped, called}};
  library.memory = w2c_{name}_memory(&its);
{asks}{again}  lidra_sealed(&library, name, message, size, answer, answered, access, stop, why);
}}
"
    )
}

/// Whether Clang can compile anything to WebAssembly here.
fn can_compile(half: &Path) -> Result<bool, String> {
    let source = half.join("any.c");
    fs::write(&source, "#include <stdlib.h>\n#include <math.h>\nvoid *any(double of) { return malloc(sqrt(of)); }\n").map_err(cannot(half))?;
    let mut command = clang();
    command.args(["-mexec-model=reactor", "-Wl,--export=any", "-o"]).arg(half.join("any.wasm")).arg(&source);
    Ok(all_at_once(vec![command])?.is_ok())
}

// @spec LIB-023
fn missing() -> String {
    let how = if cfg!(target_os = "macos") {
        "brew install wabt, and the WASI SDK with WASI_SDK_PATH set to its folder"
    } else if cfg!(windows) {
        "WABT and the WASI SDK, with WASI_SDK_PATH set to its folder"
    } else {
        "sudo apt install wabt lld wasi-libc libclang-rt-dev-wasm32"
    };
    format!("the tools that seal a library are not all here\n  try: {how}")
}

/// The first thing that Clang says is wrong, without its folders.
fn in_short(says: &str) -> String {
    let Some((place, what)) = says.lines().find_map(|line| line.split_once("error: ")) else { return says.lines().next().unwrap_or_default().to_string() };
    if let Some((_, name)) = what.split_once("undefined symbol: ") {
        return format!("there is no {name} there");
    }
    if let Some(name) = what.strip_suffix(" file not found") {
        return format!("there is no {} there", name.trim_matches('\''));
    }
    let place = Path::new(place.trim().trim_end_matches(':')).file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    if place.starts_with("bridge.c") || place.is_empty() { what.to_string() } else { format!("{place}: {what}") }
}
