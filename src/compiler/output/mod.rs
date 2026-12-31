//! Steps into a program: `emit` puts one together from its steps and the `runtime`, `llvm` turns that into
//! machine code, and `build` and `wasm` have it done. The other files here make an app out of what was built.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Makes an app for Android from a program, and puts it on a phone.
pub mod android;
/// Has a program built and linked, and runs the ones that hold tests.
pub mod build;
/// Microsoft's controls, WinUI 3, for an app on a native window on Windows.
pub mod controls;
/// Puts a program together, or one that runs its tests.
pub mod emit;
/// Turns steps into machine code with LLVM.
pub mod llvm;
/// Reads the colors of a packed picture, for a terminal to show in blocks: PNG and JPEG.
pub mod pictures;
/// The runtime's C, and the types of a program as that knows them: made only for what a program uses, by name.
pub mod runtime;
/// Signs a built program with its author's certificate, through the system's own tools.
pub mod sign;
/// Builds a program as WebAssembly, and says why one cannot be.
pub mod wasm;

/// A whole program, before it is machine code.
pub struct Program {
    /// Its runtime, where that is built with it.
    pub c: String,
    /// What the program itself does, in LLVM's form.
    pub llvm: String,
    /// What the names in both start with for the linker.
    pub own: String,
    /// The runtime, where it was built before the program.
    pub ready: Option<llvm::ready::Ready>,
    /// Whether the libraries of a page run functions of it.
    pub lends: bool,
    /// What it uses that loads a library which only the system has.
    pub uses: Option<&'static str>,
    /// Whether it is linked with libraries of C, Rust or Go, which the system's Clang does.
    pub by_clang: bool,
}

impl Program {
    /// Writes the program beside this path, and gives the files that `clang` then builds with
    /// the same words, as `run` runs it: the program, and its runtime if that was built already.
    // @spec LLVM-010, LLVM-020
    pub fn source(&self, path: &Path, clang: Command, run: llvm::ready::Run) -> Result<Vec<PathBuf>, String> {
        let write = |path: &Path, code: &str| std::fs::write(path, code).map_err(|why| format!("Lidra could not write {}: {why}", path.display()));
        let whole = path.with_extension("ll");
        match &self.ready {
            Some(ready) => {
                // What is only to be built quickly takes nothing into its own functions.
                let quick = clang.get_args().any(|word| word == "-O0");
                let (runtime, small) = ready.object(clang, run, &self.own)?;
                write(&whole, &self.with_runtime(&small, quick))?;
                Ok(vec![whole, runtime])
            }
            None => {
                write(path, &self.c)?;
                llvm::ready::as_llvm(clang, run, path, &whole)?;
                let runtime = llvm::ready::read(&whole)?;
                write(&whole, &llvm::join::merged(&runtime, &self.llvm, &self.own))?;
                Ok(vec![whole])
            }
        }
    }

    /// What the program does, with what it takes from its runtime into its own functions.
    fn with_runtime(&self, small: &str, quick: bool) -> String {
        let program = &self.llvm;
        if quick {
            return llvm::join::merged(&llvm::small::machine(small), &llvm::small::alone(program), &self.own);
        }
        llvm::join::merged(&llvm::small::needed(small, program), program, &self.own)
    }

    /// What the program needs of a Linux that is to run it, if it takes the system's C library
    /// and the tool knows that well.
    // @spec LINUX-022
    pub fn needs(&self) -> Option<String> {
        if !cfg!(target_os = "linux") {
            return None;
        }
        if self.by_clang {
            let library = if llvm::inside::has_musl() { "musl" } else { "glibc" };
            let uses = self.uses.map(|uses| format!("{uses} and ")).unwrap_or_default();
            return Some(format!("It uses {uses}a library of C, Rust or Go, so it runs on Linux with the {library} of this machine or a newer one."));
        }
        let held = self.ready.as_ref()?.held?;
        let library = if held.is_musl() { "musl 1.2" } else { "glibc 2.17" };
        self.uses.map(|uses| format!("It uses {uses}, so it runs on Linux with {library} or newer."))
    }

    /// Builds the program with the LLVM and the runtime inside the tool, or says that it
    /// takes Clang. What is `linked` with it is machine code already.
    // @spec LLVM-001, NATIVE-042
    pub fn build_inside(&self, source: &Path, program: &Path, soon: bool, linked: &[String]) -> Result<bool, String> {
        let Some(held) = self.ready.as_ref().and_then(|ready| ready.held) else { return Ok(false) };
        let whole = self.with_runtime(held.small, soon);
        // LLVM makes a program quicker where it sees all of it.
        let most = if soon { std::thread::available_parallelism().map_or(1, usize::from) } else { 1 };
        let pieces = llvm::split::split(&whole, most).into_iter().enumerate().map(|(at, piece)| {
            let path = source.with_extension(format!("{at}.ll"));
            llvm::ready::write(&path, &piece).map(|()| path)
        });
        llvm::inside::build(&pieces.collect::<Result<Vec<_>, _>>()?, held, program, if soon { 0 } else { 1 }, self.uses.is_none(), linked).map(|()| true)
    }

    /// The same for WebAssembly, whose own library the tool holds too. The host calls `reached`.
    // @spec LLVM-001, LLVM-012
    pub fn link_inside(&self, source: &Path, program: &Path, reached: &[&str]) -> Result<bool, String> {
        let Some(held) = self.ready.as_ref().and_then(|ready| ready.held) else { return Ok(false) };
        let source = source.with_extension("ll");
        llvm::ready::write(&source, &self.with_runtime(held.small, false))?;
        let reached: Vec<String> = reached.iter().map(|name| format!("--export={name}")).collect();
        llvm::inside::build(&[source], held, program, 2, true, &reached).map(|()| true)
    }
}
