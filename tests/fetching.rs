//! Packages fetched from a registry: a small one of the tests' own, which npm asks
//! as it would the real one.

mod common;
use common::*;
use std::collections::HashMap;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::process::Command;
use std::sync::OnceLock;

/// The packages in it: name, version, what its own file holds, and more of its description.
const PACKAGES: [(&str, &str, &str, &str); 6] = [
    ("shout", "1.0.0", "export const loud = (text) => text + '!';", ""),
    ("shout", "1.1.0", "import { twice } from 'echo'; export const loud = (text) => twice(text) + '!';", r#","dependencies":{"echo":"^2.0.0"}"#),
    ("shout", "2.0.0-beta.1", "export const loud = () => 'beta';", ""),
    ("echo", "2.0.0", "export const twice = (text) => text + text;", ""),
    ("@types/echo", "2.0.3", "export function twice(text: string): string;", ""),
    ("made", "1.0.0", "import fs from 'node:fs'; export const loud = (text) => text + fs.existsSync(new URL('./made.txt', import.meta.url));", r#","scripts":{"install":"node -e \"require('fs').writeFileSync('made.txt', '')\""}"#),
];

/// Where the registry is.
fn registry() -> &'static str {
    static AT: OnceLock<String> = OnceLock::new();
    AT.get_or_init(|| {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", listener.local_addr().unwrap());
        let mut answers: HashMap<String, Vec<u8>> = HashMap::new();
        let mut versions: HashMap<&str, Vec<String>> = HashMap::new();
        for (name, version, code, more) in PACKAGES {
            let folder = Folder::new();
            let index = if name.starts_with('@') { "index.d.ts" } else { "index.js" };
            let about = format!(r#""name":"{name}","version":"{version}","type":"module","exports":"./{index}"{more}"#);
            folder.write("package.json", format!("{{{about}}}"));
            folder.write(index, code);
            let packed = ran(Command::new(if cfg!(windows) { "npm.cmd" } else { "npm" }).args(["pack", "--json", "--ignore-scripts"]).current_dir(&folder.0));
            let print = packed.out.split("\"integrity\": \"").nth(1).unwrap().split('"').next().unwrap();
            let file = format!("{}-{version}.tgz", name.trim_start_matches('@').replace('/', "-"));
            answers.insert(format!("/{file}"), fs::read(folder.0.join(&file)).unwrap());
            let script = if more.contains("install") { r#","hasInstallScript":true"# } else { "" };
            versions.entry(name).or_default().push(format!(r#""{version}":{{{about}{script},"dist":{{"tarball":"{at}/{file}","integrity":"{print}"}}}}"#));
        }
        for (name, versions) in versions {
            let latest = match name {
                "shout" => "1.1.0",
                "echo" => "2.0.0",
                "@types/echo" => "2.0.3",
                _ => "1.0.0",
            };
            answers.insert(format!("/{}", name.replace('/', "%2f")), format!(r#"{{"name":"{name}","dist-tags":{{"latest":"{latest}"}},"versions":{{{}}}}}"#, versions.join(",")).into_bytes());
        }
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = stream.unwrap();
                let mut asked = String::new();
                let mut lines = BufReader::new(stream.try_clone().unwrap());
                let _ = lines.read_line(&mut asked);
                let mut line = String::new();
                while lines.read_line(&mut line).is_ok_and(|size| size > 2) {
                    line.clear();
                }
                let path = asked.split(' ').nth(1).unwrap_or("").split('?').next().unwrap_or("");
                let (code, body) = answers.get(path).map_or(("404 Not Found", b"{}".to_vec()), |body| ("200 OK", body.clone()));
                let _ = write!(stream, "HTTP/1.1 {code}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                let _ = stream.write_all(&body);
            }
        });
        at
    })
}

const PROGRAM: &str = "import loud from js \"shout\"\n\nfn run(terminal: system.Terminal) fails JSError {\n  terminal.print(try loud(\"a\"))\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    JSError as problem => system.exit(1, saying: problem.message)\n  }\n}\n";

/// A machine that has fetched nothing yet, with a program that uses `shout`.
struct Machine(Folder);

impl Machine {
    fn new() -> Machine {
        let folder = Folder::new();
        fs::create_dir(folder.0.join("shop")).unwrap();
        fs::create_dir(folder.0.join("shop/typings")).unwrap();
        folder.write("shop/try.lid", format!("{TOP}\n{PROGRAM}"));
        folder.write("shop/typings/shout.js.types.lid", "typings for js \"shout\"\n\nfn loud(text: Text) -> Text\n");
        // The real registry has TypeScript, which the tests share.
        static TYPES: OnceLock<()> = OnceLock::new();
        TYPES.get_or_init(|| {
            let other = Folder::with("project.lid", "project Try\n  needs node 22.0\n");
            assert_eq!(other.lidra(&["guide", "js", "node:path", "basename"]).code, 0);
        });
        let shared = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("types");
        fs::create_dir_all(folder.0.join("cache/types")).unwrap();
        for name in names(&shared).iter().filter(|name| name.starts_with("typescript-") && !name.contains("half")) {
            link(shared.join(name), folder.0.join("cache/types").join(name));
        }
        Machine(folder)
    }

    fn command(&self, args: &[&str]) -> Command {
        let mut command = self.0.command();
        command.args(args).current_dir(self.0 .0.join("shop"));
        command.env("LIDRA_CACHE", self.0 .0.join("cache")).env("npm_config_registry", registry()).env("npm_config_cache", self.0 .0.join("npm"));
        command
    }

    fn lidra(&self, args: &[&str]) -> Ran {
        ran(&mut self.command(args))
    }

    /// What it prints, where nothing goes wrong.
    fn says(&self, args: &[&str]) -> String {
        let ran = self.lidra(args);
        assert_eq!(ran.code, 0, "{args:?}: {}{}", ran.out, ran.err);
        ran.out
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.0 .0.join("shop").join(name)).unwrap_or_default()
    }

    fn write(&self, name: &str, text: &str) {
        self.0.write(&format!("shop/{name}"), text);
    }

    /// The names and versions in the lock.
    fn locked(&self) -> Vec<String> {
        self.read("packages.lock").lines().map(|line| line.split(' ').skip(1).take(2).collect::<Vec<_>>().join(" ")).collect()
    }
}

fn node() -> String {
    let said = ran(Command::new("node").arg("--version")).out;
    said.trim().trim_start_matches('v').split('.').take(2).collect::<Vec<_>>().join(".")
}

// @spec JS-001, TYPING-001, TYPING-002
#[test]
fn the_communitys_types_stand_in_for_a_librarys_own() {
    let machine = Machine::new();
    machine.write("try.lid", &format!("{TOP}\n{}", PROGRAM.replace("loud", "twice").replace("shout", "echo")));
    fs::remove_file(machine.0 .0.join("shop/typings/shout.js.types.lid")).unwrap();
    machine.says(&["add", "js", "echo"]);
    machine.says(&["check", "try.lid"]);
    assert_eq!(machine.read("typings/echo.js.types.lid"), "typings for js \"echo\" by \"@types/echo 2.0.3\"\n\nfn twice(text: Text) -> Text\n");
    assert_eq!(machine.says(&["run", "try.lid"]), "aa\n");
}

// @spec PKG-004, PKG-007, PKG-021
#[test]
fn add_takes_the_newest_version() {
    let machine = Machine::new();
    assert_eq!(machine.says(&["add", "js", "shout"]), "Added shout 1.1.0, and 1 package that it needs.\n");
    assert_eq!(machine.read("project.lid"), format!("project Try\n  needs node {}\n  js \"shout\" 1.1.0\n", node()));
    assert_eq!(machine.locked(), ["\"echo\" 2.0.0", "\"shout\" 1.1.0"]);
    assert!(machine.read("packages.lock").lines().all(|line| line.contains(" \"sha512-")), "{}", machine.read("packages.lock"));
    let ran = machine.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "aa!\n", ""));
}

// @spec PKG-004
#[test]
fn add_takes_the_version_given_and_keeps_the_rest() {
    let machine = Machine::new();
    machine.write("project.lid", "project Try\n  needs node 20.1\n");
    assert_eq!(machine.says(&["add", "js", "shout", "1.0.0"]), "Added shout 1.0.0.\n");
    assert_eq!(machine.read("project.lid"), "project Try\n  needs node 20.1\n  js \"shout\" 1.0.0\n");
    let again = machine.lidra(&["add", "js", "shout"]);
    assert_eq!((again.code, again.err.as_str()), (2, "project.lid has shout 1.0.0 already.\n  try: lidra update js shout\n"));
}

// @spec PKG-004, PKG-012
#[test]
fn add_that_fails_changes_nothing() {
    let machine = Machine::new();
    let ran = machine.lidra(&["add", "js", "nowhere"]);
    assert_eq!((ran.code, ran.err.as_str()), (2, "npm has no package called nowhere.\n"));
    let ran = machine.lidra(&["add", "js", "shout", "3.0.0"]);
    assert_eq!((ran.code, ran.err.as_str()), (2, "shout has no version 3.0.0. The newest is 1.1.0.\n"));
    assert_eq!((machine.read("project.lid"), machine.read("packages.lock")), (String::new(), String::new()));
    let ran = machine.lidra(&["add", "perl", "shout"]);
    assert_eq!((ran.code, ran.err.as_str()), (2, "perl is no language that Lidra calls. It calls js, python, java, rust, go, c\n"));
}

// @spec PKG-005
#[test]
fn remove_takes_out_what_only_it_needed() {
    let machine = Machine::new();
    machine.says(&["add", "js", "shout"]);
    machine.says(&["add", "js", "made"]);
    assert_eq!(machine.says(&["remove", "js", "shout"]), "Removed shout.\n");
    assert_eq!(machine.read("project.lid"), format!("project Try\n  needs node {}\n  js \"made\" 1.0.0\n", node()));
    assert_eq!(machine.locked(), ["\"made\" 1.0.0"]);
    let again = machine.lidra(&["remove", "js", "shout"]);
    assert_eq!((again.code, again.err.as_str()), (2, "project.lid has no line for shout.\n"));
}

// @spec PKG-006
#[test]
fn update_lists_and_takes_one_when_asked() {
    let machine = Machine::new();
    machine.says(&["add", "js", "shout", "1.0.0"]);
    machine.says(&["add", "js", "made"]);
    let before = machine.read("project.lid");
    assert_eq!(machine.says(&["update"]), "js shout 1.0.0, newest 1.1.0\n  try: lidra update js shout\n");
    assert_eq!(machine.read("project.lid"), before);
    // The program imports only the one.
    machine.says(&["remove", "js", "made"]);
    assert!(machine.says(&["update", "js", "shout"]).starts_with(&"Updated shout from 1.0.0 to 1.1.0.\nOK: 1 module, 2 functions, 0 tests\nNeeds Node 22.22, for shout\n".replace("22.22", &node())));
    assert_eq!(machine.locked(), ["\"echo\" 2.0.0", "\"shout\" 1.1.0"]);
    assert_eq!(machine.says(&["update"]), "Every package is at its newest version.\n");
}

// @spec PKG-008, PKG-014
#[test]
fn another_machine_gets_the_same_packages() {
    let machine = Machine::new();
    machine.says(&["add", "js", "shout", "1.0.0"]);
    let other = Machine::new();
    for file in ["project.lid", "packages.lock"] {
        other.write(file, &machine.read(file));
    }
    let ran = other.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "a!\n", "Fetching shout 1.0.0\n"));
    let ran = other.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "a!\n", ""));
    assert_eq!(names(&other.0 .0.join("shop")), ["packages.lock", "project.lid", "try.lid", "typings"].map(String::from));
}

// @spec PKG-009
#[test]
fn a_package_that_changed_stops_the_build() {
    let machine = Machine::new();
    machine.says(&["add", "js", "shout"]);
    let lock = machine.read("packages.lock");
    let other = Machine::new();
    other.write("project.lid", &machine.read("project.lid"));
    let start = lock.find("sha512-").unwrap() + 7;
    other.write("packages.lock", &format!("{}AAAA{}", &lock[..start], &lock[start + 4..]));
    let ran = other.lidra(&["check", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (2, "Fetching shout 1.1.0\necho 2.0.0 is not what it was when packages.lock was written, so it is not used.\n"));
}

// @spec PKG-010
#[test]
fn install_scripts_run_only_where_their_line_says_so() {
    let machine = Machine::new();
    machine.write("try.lid", &format!("{TOP}\n{}", PROGRAM.replace("shout", "made")));
    machine.write("typings/made.js.types.lid", "typings for js \"made\"\n\nfn loud(text: Text) -> Text\n");
    let said = machine.says(&["add", "js", "made"]);
    assert_eq!(said, "Added made 1.0.0.\nmade has a script for when it is installed, which did not run. If it needs it, put this under its line:\n  scripts \"why it may run\"\n");
    assert_eq!(machine.says(&["run", "try.lid"]), "afalse\n");
    let allowed = machine.read("project.lid") + "    scripts \"It makes a file.\"\n";
    machine.write("project.lid", &allowed);
    assert_eq!(machine.says(&["run", "try.lid"]), "atrue\n");
}

// @spec PKG-013, PKG-027, JS-024
#[test]
fn check_and_intent_show_the_packages() {
    let machine = Machine::new();
    machine.write("try.lid", &format!("{TOP}\n{}", PROGRAM.replace("\"shout\"\n", "\"shout\"\n  access Files\n")));
    machine.write("project.lid", "project Try\n  needs node 22.0\n  js \"shout\" 1.0.0\n    scripts \"It fetches its native part.\"\n");
    assert!(machine.says(&["check", "try.lid"]).contains("\nNeeds Node 22.0, for shout\n"));
    let said = machine.says(&["intent", "try.lid"]);
    assert!(said.ends_with("\npackages\n  js shout 1.0.0 for Try\n    scripts: It fetches its native part.\n  js together may reach: Files\n"), "{said}");
}

// @spec PKG-030, IMP-042
#[test]
fn a_built_program_takes_its_packages_along() {
    let machine = Machine::new();
    machine.says(&["add", "js", "shout"]);
    let said = machine.says(&["build", "try.lid"]);
    assert_eq!(said, format!("Built {}\nAnother machine needs Node {} or newer, and the folder try.js beside the program.\n", common::PROGRAM, node()));
    machine.says(&["build", "try.lid"]);
    // Another machine has only these two.
    let there = Folder::new();
    for name in [common::PROGRAM, "try.js"] {
        fs::rename(machine.0 .0.join("shop").join(name), there.0.join(name)).unwrap();
    }
    fs::remove_dir_all(machine.0 .0.join("cache")).unwrap();
    let ran = ran(&mut Command::new(there.0.join(common::PROGRAM)));
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "aa!\n", ""));
}

// @spec PKG-030
#[test]
fn a_build_leaves_a_folder_that_is_not_its_own() {
    let machine = Machine::new();
    machine.says(&["add", "js", "shout"]);
    fs::create_dir(machine.0 .0.join("shop/try.js")).unwrap();
    machine.write("try.js/mine.txt", "mine");
    let ran = machine.lidra(&["build", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (2, "The program needs its packages in try.js, and that holds something else.\n"));
    assert_eq!(machine.read("try.js/mine.txt"), "mine");
}
