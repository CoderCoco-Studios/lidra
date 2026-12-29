//! Getting Lidra and a newer one: docs/intent/systems.
#![cfg(any(all(target_os = "linux", target_arch = "x86_64"), windows))]

mod common;
use common::*;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;

const FILE: &str = if cfg!(windows) { "lidra-windows-x64.zip" } else { "lidra-linux-x64.tar.gz" };
const TOOL: &str = if cfg!(windows) { "lidra.exe" } else { "lidra" };
const THIS: &str = env!("CARGO_PKG_VERSION");

/// Serves a folder on this machine for as long as the tests run, and gives its address.
fn served(folder: &Path) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let folder = folder.to_path_buf();
    std::thread::spawn(move || {
        for mut stream in listener.incoming().flatten() {
            let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
            let asked = lines.next().unwrap().unwrap();
            while lines.next().is_some_and(|line| line.is_ok_and(|line| !line.is_empty())) {}
            let path = asked.split(' ').nth(1).unwrap().trim_start_matches('/').to_string();
            let (status, body) = fs::read(folder.join(path)).map_or(("404 Not Found", vec![]), |body| ("200 OK", body));
            let _ = write!(stream, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
            let _ = stream.write_all(&body);
        }
    });
    address
}

/// Windows has its own, and another may come first in PATH.
fn tar() -> PathBuf {
    if cfg!(windows) { Path::new(&std::env::var_os("SystemRoot").unwrap()).join("System32/tar.exe") } else { "tar".into() }
}

/// A folder with a tool in `bin`, and in `site` a release whose tool says that it is `says`.
fn release(version: &str, says: &str) -> Folder {
    let folder = Folder::new();
    for name in ["bin", "site/latest/download", &format!("site/download/v{version}"), "new"] {
        fs::create_dir_all(folder.0.join(name)).unwrap();
    }
    fs::copy(env!("CARGO_BIN_EXE_lidra"), folder.0.join("bin").join(TOOL)).unwrap();
    // Any program that prints this will do for a newer Lidra.
    folder.write("new/lidra.lid", format!("goal Lidra \"Stand in.\"\nmodule Lidra for Lidra\n\nfn main(terminal: Terminal) {{\n  terminal.print(\"{says}\")\n}}\n"));
    let built = folder.lidra(&["build", "new/lidra.lid"]);
    assert_eq!((built.code, built.err.as_str()), (0, ""));
    let packed = folder.0.join(format!("site/download/v{version}/{FILE}"));
    assert!(Command::new(tar()).args(["-a", "-cf"]).arg(&packed).arg("-C").arg(folder.0.join("new")).arg(TOOL).status().unwrap().success());
    folder.write("site/latest/download/newest.txt", format!("lidra {version}\n{}  {FILE}\n", print_of(&packed)));
    folder
}

fn print_of(file: &Path) -> String {
    let (tool, words): (&str, &[&str]) = if cfg!(windows) { ("certutil", &["-hashfile"]) } else { ("sha256sum", &[]) };
    let mut command = Command::new(tool);
    command.args(words).arg(file);
    if cfg!(windows) {
        command.arg("SHA256");
    }
    let said = String::from_utf8(command.output().unwrap().stdout).unwrap();
    said.split_whitespace().find(|word| word.len() == 64).unwrap().into()
}

fn upgrade(folder: &Folder) -> Ran {
    let from = served(&folder.0.join("site"));
    ran(Command::new(folder.0.join("bin").join(TOOL)).arg("upgrade").env("LIDRA_FROM", from))
}

fn version(folder: &Folder) -> String {
    ran(Command::new(folder.0.join("bin").join(TOOL)).arg("version")).out
}

/// The old tool still works, and nothing else is beside it.
fn stays(folder: &Folder) {
    assert_eq!(version(folder), format!("lidra {THIS}\n"));
    assert_eq!(fs::read_dir(folder.0.join("bin")).unwrap().count(), 1);
}

// @spec SYS-045
#[test]
fn says_its_version() {
    for word in ["version", "--version"] {
        let ran = Folder::new().lidra(&[word]);
        assert_eq!((ran.code, ran.out, ran.err.as_str()), (0, format!("lidra {THIS}\n"), ""));
    }
}

// @spec SYS-041, SYS-047
#[test]
fn upgrade_puts_the_newest_in_its_place() {
    let folder = release("99.0.0", "lidra 99.0.0");
    let ran = upgrade(&folder);
    assert_eq!((ran.code, ran.out, ran.err.as_str()), (0, format!("Upgraded Lidra from {THIS} to 99.0.0.\n"), "Fetching Lidra 99.0.0\n"));
    assert_eq!(version(&folder), "lidra 99.0.0\n");
}

// @spec SYS-046
#[test]
fn upgrade_leaves_the_newest_alone() {
    let folder = release(THIS, "never started");
    let ran = upgrade(&folder);
    assert_eq!((ran.code, ran.out, ran.err.as_str()), (0, format!("Lidra {THIS} is the newest version.\n"), ""));
    stays(&folder);
}

// @spec SYS-046
#[test]
fn upgrade_says_when_there_is_none_for_this_system() {
    let folder = release("99.0.0", "never started");
    folder.write("site/latest/download/newest.txt", format!("lidra 99.0.0\n{}  lidra-toaster.zip\n", "0".repeat(64)));
    let ran = upgrade(&folder);
    assert_eq!((ran.code, ran.err), (2, format!("Lidra 99.0.0 has no download for this system, so {THIS} stays.\n")));
    stays(&folder);
}

// @spec SYS-041
#[test]
fn upgrade_keeps_the_old_one_when_anything_fails() {
    let changed = release("99.0.0", "never started");
    changed.write("site/latest/download/newest.txt", format!("lidra 99.0.0\n{}  {FILE}\n", "0".repeat(64)));
    let other = release("99.0.0", "lidra 98.0.0");
    let gone = release("99.0.0", "never started");
    fs::remove_file(gone.0.join(format!("site/download/v99.0.0/{FILE}"))).unwrap();
    let strange = release("99.0.0", "never started");
    strange.write("site/latest/download/newest.txt", "<html>Sign in</html>");
    for (folder, why) in [(changed, "its fingerprint differs"), (other, "says that it is lidra 98.0.0"), (gone, "could not fetch"), (strange, "holds no release")] {
        let ran = upgrade(&folder);
        assert_eq!(ran.code, 2, "{}", ran.out);
        assert!(ran.err.contains(why), "{}", ran.err);
        stays(&folder);
    }
}

// @spec SYS-047
#[test]
fn upgrade_takes_http_only_from_this_machine() {
    let folder = release("99.0.0", "never started");
    let ran = ran(Command::new(folder.0.join("bin").join(TOOL)).arg("upgrade").env("LIDRA_FROM", "http://example.com/lidra"));
    assert_eq!(ran.code, 2);
    assert!(ran.err.contains("rotocol"), "{}", ran.err);
    stays(&folder);
}

/// Runs the install line's script on a release, into `home`.
fn install(folder: &Folder) -> Ran {
    install_with(folder, "/bin/sh", "/usr/bin:/bin")
}

/// The same for a person with this shell, which looks for programs in `path`. Their own folder is `person`.
fn install_with(folder: &Folder, shell: &str, path: &str) -> Ran {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("release").join(if cfg!(windows) { "install.ps1" } else { "install.sh" });
    let mut command = if cfg!(windows) {
        let mut shell = Command::new("powershell");
        shell.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]);
        shell
    } else {
        Command::new("sh")
    };
    if !cfg!(windows) {
        fs::create_dir_all(folder.0.join("person")).unwrap();
        command.env("HOME", folder.0.join("person")).env("SHELL", shell).env("PATH", path).env_remove("ZDOTDIR").env_remove("XDG_CONFIG_HOME");
    }
    ran(command.arg(script).env("LIDRA_FROM", served(&folder.0.join("site"))).env("LIDRA_TO", folder.0.join("home")))
}

// @spec SYS-040
#[test]
// It writes to the person's own PATH on Windows, so there only a hosted machine runs it.
#[cfg_attr(windows, ignore)]
fn the_install_line_puts_the_tool_in_a_folder() {
    let folder = release("99.0.0", "lidra 99.0.0");
    // A second time puts it in the first one's place.
    for _ in 0..2 {
        let ran = install(&folder);
        assert_eq!((ran.code, ran.err.as_str()), (0, ""));
        assert!(ran.out.contains("Lidra 99.0.0 is in "), "{}", ran.out);
    }
    let there: Vec<_> = fs::read_dir(folder.0.join("home")).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    if !cfg!(windows) {
        assert_eq!(there, [TOOL]);
    }
    assert_eq!(ran(&mut Command::new(folder.0.join("home").join(TOOL))).out, "lidra 99.0.0\n");
}

// @spec SYS-040
#[test]
fn the_install_line_refuses_another_fingerprint() {
    let folder = release("99.0.0", "never started");
    folder.write("site/latest/download/newest.txt", format!("lidra 99.0.0\n{}  {FILE}\n", "0".repeat(64)));
    let ran = install(&folder);
    assert_ne!(ran.code, 0);
    assert!(ran.err.replace(['\r', '\n'], "").contains("fingerprint"), "{}", ran.err);
    assert_eq!(fs::read_dir(folder.0.join("home")).unwrap().count(), 0);
}

// @spec SYS-054
#[test]
#[cfg(not(windows))]
fn a_new_terminal_finds_the_tool() {
    let folder = release("99.0.0", "lidra 99.0.0");
    let person = folder.0.join("person");
    fs::create_dir_all(&person).unwrap();
    for (shell, file) in [("/bin/bash", ".bashrc"), ("/usr/bin/zsh", ".zshrc"), ("/usr/bin/fish", ".config/fish/conf.d/lidra.fish"), ("/bin/sh", ".profile")] {
        // The last line of a person's file may have no end.
        if file.starts_with('.') && !file.contains('/') {
            folder.write(&format!("person/{file}"), "mine=1");
        }
        for _ in 0..2 {
            let ran = install_with(&folder, shell, "/usr/bin:/bin");
            assert_eq!((ran.code, ran.err.as_str()), (0, ""));
            assert!(ran.out.contains("Open a new terminal"), "{}", ran.out);
        }
        let text = fs::read_to_string(person.join(file)).unwrap();
        assert_eq!(text.matches("# Lidra").count(), 1, "{text}");
        assert!(file.contains('/') || text.starts_with("mine=1\n"), "{text}");
        if shell.ends_with("sh") && !shell.ends_with("fish") {
            // Read twice, it still looks there once.
            let mut there = Command::new("sh");
            there.args(["-c", "set -eu; . \"$0\"; . \"$0\"; echo \"$mine $PATH\"; lidra"]).arg(person.join(file));
            let ran = ran(there.env_clear().env("HOME", &person).env("PATH", "/usr/bin:/bin"));
            assert_eq!(ran.out, format!("1 {}:/usr/bin:/bin\nlidra 99.0.0\n", folder.0.join("home").display()), "{}", ran.err);
        }
    }
    let kept: Vec<_> = fs::read_dir(&person).unwrap().collect();
    assert_eq!(kept.len(), 4);
}

// @spec SYS-054
#[test]
#[cfg(not(windows))]
fn a_shell_that_looks_there_already_is_left_alone() {
    let folder = release("99.0.0", "lidra 99.0.0");
    let ran = install_with(&folder, "/bin/bash", &format!("/usr/bin:/bin:{}", folder.0.join("home").display()));
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert!(ran.out.contains("Try it: lidra guide"), "{}", ran.out);
    assert_eq!(fs::read_dir(folder.0.join("person")).unwrap().count(), 0);
}

// @spec SYS-055
#[test]
#[cfg(not(windows))]
fn a_file_that_cannot_be_written_leaves_the_line_to_the_person() {
    let folder = release("99.0.0", "lidra 99.0.0");
    // A folder in its place can be written by nobody, not even by an administrator.
    fs::create_dir_all(folder.0.join("person/.bashrc")).unwrap();
    let ran = install_with(&folder, "/bin/bash", "/usr/bin:/bin");
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert!(ran.out.contains("export PATH=") && ran.out.contains("Please add this line"), "{}", ran.out);
    assert!(folder.0.join("home").join(TOOL).exists());
}
