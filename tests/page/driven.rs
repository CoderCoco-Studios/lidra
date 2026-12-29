//! Runs a built program and its page: tests/page/drive.js.

use crate::common::*;
use std::env::consts::EXE_SUFFIX;
use std::path::PathBuf;
use std::process::Command;

fn beside(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/page").join(name)
}

/// A small file made for these tests: a font whose letters are all blocks 1 em wide,
/// a film of 3 seconds, a sound, captions or a red picture.
#[allow(dead_code)]
pub fn sample(name: &str) -> Vec<u8> {
    std::fs::read(beside(name)).unwrap()
}

/// Builds a program in this folder as a page of its own, and runs a test on that.
#[allow(dead_code)]
pub fn paged_in(folder: &Folder, name: &str, script: &str) {
    let built = folder.lidra(&["build", &format!("{name}.lid"), "--page"]);
    assert_eq!((built.code, built.out.as_str()), (0, format!("Built {name}_page\n").as_str()), "{}", built.err);
    folder.write("script.js", script);
    let ran = ran(Command::new("node").arg(beside("drive.js")).arg(folder.0.join(format!("{name}_page"))).arg(folder.0.join("script.js")));
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
}

/// Puts what stands in for the system's own way to open a browser in this folder. It says
/// what it was given.
pub fn opens(folder: &Folder) {
    let opens = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    if cfg!(windows) {
        folder.write("opens.c", "#include <stdio.h>\nint main(int count, char **words) { FILE *to = fopen(\"opened.txt\", \"wb\"); fputs(words[1], to); return fclose(to); }\n");
        let clang = ran(Command::new("clang").current_dir(&folder.0).args(["opens.c", "-o", "opens.exe"]));
        assert_eq!(clang.code, 0, "{}", clang.err);
    } else if !folder.0.join(opens).exists() {
        folder.write(opens, "#!/bin/sh\nprintf '%s' \"$1\" > opened.txt\n");
        assert!(Command::new("chmod").arg("+x").arg(folder.0.join(opens)).status().unwrap().success());
    }
}

/// Builds a program in this folder, and runs a test in JavaScript on its page. With
/// LIDRA_PAGES=1 that is a page of its own, to see that both do the same. Tests of the
/// native program itself fail then: those of tests/page.rs that look at its address, its
/// end or its words for a network error, `files_keys_and_addresses_reach_the_program`
/// where it opens a second page, and `drawings_are_drawn` where it stops the program.
pub fn driven_in(folder: &Folder, name: &str, script: &str) {
    if std::env::var_os("LIDRA_PAGES").is_some() {
        return paged_in(folder, name, script);
    }
    opens(folder);
    let built = folder.lidra(&["build", &format!("{name}.lid")]);
    assert_eq!((built.code, built.out.lines().next()), (0, Some(format!("Built {name}{EXE_SUFFIX}").as_str())), "{}{}", built.out, built.err);
    folder.write("script.js", script);
    let ran = ran(Command::new("node").arg(beside("drive.js")).arg(folder.0.join(format!("{name}{EXE_SUFFIX}"))).arg(folder.0.join("script.js")));
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
}

#[allow(dead_code)]
pub fn driven(code: &str, script: &str) {
    driven_in(&Folder::with("try.lid", code), "try", script);
}

