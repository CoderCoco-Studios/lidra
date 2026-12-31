//! Builds LLVM and its linker into the tool, where `LIDRA_LLVM` names the folder of LLVM's
//! release, and the runtimes that `LIDRA_HOLDS` names. See docs/intent/llvm.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const BACK: &str = "src/compiler/output/llvm/back.cpp";
/// What Lidra builds for, as LLVM names it.
const OWN: [&str; 3] = ["X86", "AArch64", "WebAssembly"];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=LIDRA_LLVM");
    println!("cargo:rerun-if-env-changed=LIDRA_HOLDS");
    println!("cargo:rustc-check-cfg=cfg(lidra_llvm)");
    let out = PathBuf::from(std::env::var_os("OUT_DIR").expect("Cargo gives a folder"));
    fs::write(out.join("held.rs"), held(std::env::var_os("LIDRA_HOLDS").map(PathBuf::from).as_deref())).expect("the folder can be written");
    if let Some(llvm) = std::env::var_os("LIDRA_LLVM") {
        with_llvm(Path::new(&llvm), &out);
    }
}

/// The runtimes that were built before, each a folder, and the files that they share, as lists for the tool to include.
fn held(folder: Option<&Path>) -> String {
    let (mut runtimes, mut files) = (String::new(), String::new());
    if let Some(folder) = folder {
        println!("cargo:rerun-if-changed={}", folder.display());
        let inside = |folder: &Path| -> Vec<PathBuf> {
            let mut all: Vec<PathBuf> = fs::read_dir(folder).into_iter().flatten().map(|entry| entry.expect("the folder can be read").path()).collect();
            all.sort();
            all
        };
        let name = |path: &Path| path.file_name().expect("it has a name").to_string_lossy().into_owned();
        let whole = |path: &Path| format!("{:?}", fs::canonicalize(path).expect("the runtime is whole"));
        for runtime in inside(folder).iter().filter(|path| path.join("names").exists()) {
            let file = |name: &str| whole(&runtime.join(name));
            let link = if runtime.join("link").exists() { format!("include_str!({})", file("link")) } else { "\"\"".into() };
            runtimes += &format!("Held {{ key: {:?}, names: include_str!({}), object: include_bytes!({}), small: include_str!({}), link: {link} }},\n", name(runtime), file("names"), file("object"), file("small"));
        }
        files = inside(&folder.join("files")).iter().map(|path| format!("({:?}, include_bytes!({})),\n", name(path), whole(path))).collect();
        assert!(!runtimes.is_empty(), "LIDRA_HOLDS names a folder with runtimes");
    }
    format!("(&[\n{runtimes}], &[\n{files}])")
}

fn run(command: &mut Command) -> String {
    let done = command.output().unwrap_or_else(|why| panic!("{command:?} did not start: {why}"));
    assert!(done.status.success(), "{command:?} failed:\n{}", String::from_utf8_lossy(&done.stderr));
    String::from_utf8_lossy(&done.stdout).into_owned()
}

fn with_llvm(llvm: &Path, out: &Path) {
    println!("cargo:rerun-if-changed={BACK}");
    println!("cargo:rustc-cfg=lidra_llvm");
    let lists = ["Targets", "AsmParsers", "AsmPrinters"].map(|list| fs::read_to_string(llvm.join(format!("include/llvm/Config/{list}.def"))).expect("LIDRA_LLVM names the folder of LLVM's release"));
    let others: BTreeSet<&str> = lists.iter().flat_map(|list| list.lines()).filter(|line| line.starts_with("LLVM_")).filter_map(|line| line.split(['(', ')']).nth(1)).filter(|name| !OWN.contains(name)).collect();
    let others: String = others.iter().map(|name| format!("OTHER({name}) ")).collect();
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|kind| kind == "msvc");
    let object = out.join("back.o");
    // Microsoft's library takes no Clang older than LLVM's own.
    let compiler = std::env::var_os("CXX").map_or_else(|| if msvc { llvm.join("bin/clang++") } else { "clang++".into() }, PathBuf::from);
    let mut compile = Command::new(compiler);
    compile.args(["-O1", "-std=c++17", "-fno-rtti", "-fno-exceptions", "-w", "-D__STDC_CONSTANT_MACROS", "-D__STDC_FORMAT_MACROS", "-D__STDC_LIMIT_MACROS"]);
    compile.args(msvc.then_some("-fms-runtime-lib=static"));
    // LLVM's headers name themselves in what they say of a mistake.
    // @spec LLVM-005
    compile.arg(format!("-ffile-prefix-map={}=llvm", llvm.display()));
    run(compile.arg(format!("-DOTHERS={others}")).arg(format!("-I{}", llvm.join("include").display())).args(["-c", BACK, "-o"]).arg(&object));
    let parts = ["x86codegen", "x86asmparser", "aarch64codegen", "aarch64asmparser", "webassemblycodegen", "webassemblyasmparser", "passes", "lto", "irreader", "windowsdriver", "libdriver", "dtlto"];
    let libraries = run(Command::new(llvm.join("bin/llvm-config")).args(["--link-static", "--libs"]).args(parts));
    let mut link = vec![object.display().to_string()];
    let linkers = ["lldELF", "lldMachO", "lldMinGW", "lldCOFF", "lldWasm", "lldCommon"];
    if msvc {
        // The tool would name the folder of what Microsoft's debugger reads beside it.
        link.push("/PDBALTPATH:lidra.pdb".into());
        // zlib and Zstandard come beside LLVM's own libraries.
        link.push(format!("/LIBPATH:{}", llvm.join("lib").display()));
        link.extend(linkers.map(|name| format!("{name}.lib")));
        link.extend(libraries.split_whitespace().map(String::from));
        link.extend(["zlib", "zstd", "psapi", "shell32", "ole32", "uuid", "advapi32", "ws2_32", "ntdll", "version"].map(|name| format!("{name}.lib")));
    } else {
        link.push(format!("-L{}", llvm.join("lib").display()));
        link.extend(linkers.map(|name| format!("-l{name}")));
        link.extend(libraries.split_whitespace().map(String::from));
        if cfg!(target_os = "linux") {
            // A static tool has nobody to look up a name that is missing on purpose when it starts.
            // @spec LINUX-001
            link.push("-Wl,-z,nodynamic-undefined-weak".into());
            // The tool runs where these are not installed.
            link.extend([format!("-B{}", llvm.join("bin").display()), "-fuse-ld=lld".into()]);
            link.extend(["-l:libz.a", "-l:libzstd.a", "-l:libstdc++.a", "-lm", "-Wl,--gc-sections", "-Wl,--strip-all"].map(String::from));
        } else {
            link.extend(["-lz", "-lzstd", if cfg!(target_os = "macos") { "-lc++" } else { "-lstdc++" }].map(String::from));
        }
    }
    link.iter().for_each(|word| println!("cargo:rustc-link-arg-bins={word}"));
}
