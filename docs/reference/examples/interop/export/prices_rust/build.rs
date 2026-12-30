//! Finds the library for the system that a program is built for.

use std::env::var;
use std::path::Path;

fn main() {
    let home = var("CARGO_MANIFEST_DIR").unwrap();
    let (system, processor) = (var("CARGO_CFG_TARGET_OS").unwrap(), var("CARGO_CFG_TARGET_ARCH").unwrap());
    let system = match system.as_str() {
        "macos" => "darwin",
        "windows" => "win32",
        other => other,
    };
    let processor = match processor.as_str() {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    };
    let folder = Path::new(&home).join(format!("{system}-{processor}"));
    if !folder.is_dir() {
        eprintln!("{} has no library for {system}-{processor}", var("CARGO_PKG_NAME").unwrap());
        std::process::exit(1);
    }
    println!("cargo:rerun-if-changed={}", folder.display());
    println!("cargo:rustc-link-search=native={}", folder.display());
    println!("cargo:rustc-link-lib=static=lidra_94537aef74c13a9a290074dd");
    if system == "linux" {
        println!("cargo:rustc-link-lib=m");
        println!("cargo:rustc-link-lib=pthread");
    }
}
