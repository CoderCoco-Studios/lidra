//! Starts a debugger on a program, and has it show Lidra's values as Lidra writes them.

use crate::compiler::output::build::Workshop;
use std::io::IsTerminal;
use std::path::Path;
use std::process::{Command, Stdio};

/// What GDB and LLDB read to show the values.
pub const VIEWS: &str = include_str!("debug/views.py");

/// Names the debugger to start, in place of the first that is installed.
pub const NAMED: &str = "LIDRA_DEBUGGER";

/// Which to look for first. Outside Linux few have a GDB that takes the views.
pub const FIRST: [&str; 2] = if cfg!(target_os = "linux") { ["gdb", "lldb"] } else { ["lldb", "gdb"] };

pub const INSTALL: &str = if cfg!(target_os = "macos") {
    "xcode-select --install"
} else if cfg!(windows) {
    "winget install MartinStorsjo.LLVM-MinGW.UCRT, which has LLDB"
} else {
    "sudo apt install gdb (or your system's own installer)"
};

/// Runs a program that was built for it in a debugger, and gives that one's exit code.
// @spec LLVM-033, LLVM-034
pub fn debug(workshop: &Workshop, program: &Path, words: &[String]) -> Result<u8, String> {
    let views = workshop.0.join("lidra_views.py");
    std::fs::write(&views, VIEWS).map_err(|why| format!("Lidra could not write {}: {why}", views.display()))?;
    // Both read a path in quotes, where \ has another meaning.
    let views = views.to_string_lossy().replace('\\', "/");
    let named = std::env::var(NAMED).ok();
    for debugger in named.as_deref().map_or(FIRST.to_vec(), |one| vec![one]) {
        match Command::new(debugger).arg("--version").stdin(Stdio::null()).output() {
            Err(why) if why.kind() == std::io::ErrorKind::NotFound => continue,
            Err(why) => return Err(format!("Lidra could not start {debugger}: {why}")),
            Ok(_) => {}
        }
        let mut command = Command::new(debugger);
        if is_lldb(debugger) {
            command.args(["-o", &format!("command script import \"{views}\"")]);
            if !std::io::stdin().is_terminal() {
                // It would give the program every line that follows `run`.
                let lines = workshop.0.join("lidra_lines.txt");
                let read = std::io::read_to_string(std::io::stdin()).and_then(|text| std::fs::write(&lines, text));
                read.map_err(|why| format!("Lidra could not read what to ask {debugger}: {why}"))?;
                command.arg("--batch").arg("-s").arg(&lines);
            }
            command.arg("--");
        } else {
            // It would ask whether to fetch what the system's own libraries look like.
            command.args(["-q", "-iex", "set debuginfod enabled off", "-ex", &format!("source {views}"), "--args"]);
        }
        let mut child = command.arg(program).args(words).spawn().map_err(|why| format!("Lidra could not start {debugger}: {why}"))?;
        // Ctrl-C stops the program in the debugger, and nothing else.
        ignore_ctrl_c();
        let status = child.wait().map_err(|why| format!("Lidra lost {debugger}: {why}"))?;
        return Ok(status.code().and_then(|code| u8::try_from(code).ok()).unwrap_or(1));
    }
    Err(format!("lidra debug starts {}, which is not installed.\n  try: {INSTALL}", named.as_deref().unwrap_or("GDB or LLDB")))
}

/// Whether this is LLDB rather than GDB.
pub fn is_lldb(debugger: &str) -> bool {
    Path::new(debugger).file_stem().is_some_and(|name| name.to_string_lossy().contains("lldb"))
}

#[cfg(unix)]
pub fn ignore_ctrl_c() {
    extern "C" {
        fn signal(number: i32, does: usize) -> usize;
    }
    const SIGINT: i32 = 2;
    const SIG_IGN: usize = 1;
    // It only notes what is to happen.
    unsafe { signal(SIGINT, SIG_IGN) };
}

#[cfg(windows)]
pub fn ignore_ctrl_c() {
    extern "system" {
        fn SetConsoleCtrlHandler(does: *const std::ffi::c_void, adds: i32) -> i32;
    }
    // Without a function, this tool passes over it.
    unsafe { SetConsoleCtrlHandler(std::ptr::null(), 1) };
}
