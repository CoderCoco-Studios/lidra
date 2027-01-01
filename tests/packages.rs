//! The project's file, and typings files as files.

mod common;
use common::*;
use std::fs;

fn with(packages: &str, imports: &str, code: &str) -> Folder {
    let folder = Folder::with("try.lid", format!("{TOP}\n{imports}\n{code}"));
    folder.write("project.lid", packages);
    fs::create_dir(folder.0.join("typings")).unwrap();
    folder
}

fn problems_of(folder: &Folder) -> String {
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1, "{}{}", ran.out, ran.err);
    ran.err
}

const LOUD: &str = "import loud from js \"shout\"\n";

// @spec PKG-002, IMP-041
#[test]
fn an_import_needs_a_line_in_packages() {
    let folder = with("project Try\n  needs node 22.0\n", LOUD, "const it = 1\n");
    let said = problems_of(&folder);
    assert!(said.contains("try.lid:3:1: shout is not in project.lid\n"), "{said}");
    assert!(said.contains("  try: lidra add js shout\n"), "{said}");
}

// @spec PKG-002
#[test]
fn a_package_that_nothing_imports_is_a_problem() {
    let folder = with("project Try\n  js \"shout\" 1.0.0 from \"shout\"\n", "", "const it = 1\n");
    let said = problems_of(&folder);
    assert!(said.contains("project.lid:2:3: nothing imports shout\n"), "{said}");
    assert!(said.contains("  try: lidra remove js shout\n"), "{said}");
}

// @spec PKG-001, PKG-020
#[test]
fn a_package_line_that_cannot_be_read_says_why() {
    for (line, why) in [
        ("js shout 1.0.0", "expected the package's name in quotes"),
        ("js \"shout\"", "expected an exact version, such as 1.6.6"),
        ("js \"shout\" ^1.0.0", "expected an exact version, such as 1.6.6"),
        ("perl \"shout\" 1.0.0", "perl is no language that Lidra calls. It calls js, python, java, rust, go, c"),
        ("needs node", "expected the lowest version, such as 22.13"),
        ("needs ruby 3.0", "ruby is no runtime that Lidra knows. It knows node"),
        ("js \"shout\" 1.0.0 scripts", "expected the end of the line"),
    ] {
        let folder = with(&format!("project Try\n  {line}\n"), LOUD, "const it = 1\n");
        let said = problems_of(&folder);
        assert!(said.starts_with("project.lid:2:") && said.contains(why), "{line}: {said}");
    }
}

// @spec PKG-011
#[test]
fn scripts_need_a_reason() {
    let folder = with("project Try\n  js \"shout\" 1.0.0 from \"shout\"\n    scripts \"\"\n", LOUD, "const it = 1\n");
    let said = problems_of(&folder);
    assert!(said.contains("project.lid:3:5: scripts does not say why"), "{said}");
}

// @spec PKG-028
#[test]
fn a_runtime_needs_a_line_too() {
    let folder = with("project Try\n", "import basename from js \"node:path\"\n", "test 1 == 1\n");
    folder.write("typings/node-path.js.types.lid", "typings for js \"node:path\"\n\nfn basename(path: Text) -> Text\n");
    folder.write("try.lid", format!("{TOP}\nimport basename from js \"node:path\"\n\nfn run(terminal: system.Terminal) fails JSError {{\n  terminal.print(try basename(\"a\"))\n}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    JSError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"));
    let said = problems_of(&folder);
    assert!(said.contains("node:path needs Node, and project.lid has no line for it\n") && said.contains("  try: needs node "), "{said}");
}

// @spec IMP-018
#[test]
fn a_typings_file_has_its_librarys_name() {
    let folder = with("project Try\n  needs node 22.0\n", "import basename from js \"node:path\"\n", "const it = 1\n");
    folder.write("typings/node-path.js.types.lid", "typings for js \"node:url\"\n\nfn basename(path: Text) -> Text\n");
    let said = problems_of(&folder);
    assert!(said.contains("typings/node-path.js.types.lid:1:1: these are typings for node:url, so this file's name should be typings/node-url.js.types.lid"), "{said}");
    folder.write("typings/node-path.js.types.lid", "goal A \"b\"\n");
    let said = problems_of(&folder);
    assert!(said.contains("typings/node-path.js.types.lid:1:1: a typings file starts with typings for js \"node:path\""), "{said}");
}

// @spec IMP-014, TYPING-032
#[test]
fn a_mark_on_a_shape_says_why() {
    let of = |mark: &str| {
        let folder = with("project Try\n  needs node 22.0\n", "import basename from js \"node:path\"\n", "const it = 1\n");
        folder.write("typings/node-path.js.types.lid", format!("typings for js \"node:path\"\n\nfn basename(path: Text) -> Text\n  {mark}\n"));
        problems_of(&folder)
    };
    assert!(of("own \"\"").contains(":4:7: own does not say why"), "{}", of("own \"\""));
    assert!(of("ai \"\"").contains(":4:6: ai does not say where the type was found"), "{}", of("ai \"\""));
    assert!(of("own").contains(":4:6: expected own's reason in quotes, but found the end of the file") || of("own").contains("expected own's reason in quotes"), "{}", of("own"));
}

// @spec IMP-009
#[test]
fn an_import_keeps_its_lines_in_order() {
    let folder = with("project Try\n  needs node 22.0\n", "import basename from js \"node:path\"\n  access Files\n  error ENOENT as Missing\n  rule last \"It gives the end of the path.\"\n", "error Missing \"Missing.\"\n\nfn end_of(path: Text) -> Text fails JSError, Missing { try basename(path) }\n\ntest last: end_of(\"a/b\") == \"b\"\n");
    folder.write("typings/node-path.js.types.lid", "typings for js \"node:path\"\n\nfn basename(path: Text) -> Text\n");
    let ran = folder.lidra(&["test", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
}

// @spec IMP-015
#[test]
fn a_librarys_access_is_the_same_everywhere() {
    let folder = with("project Try\n  needs node 22.0\n", "import basename from js \"node:path\"\n  access Files\nimport dirname from js \"node:path\"\n", "const it = 1\n");
    folder.write("typings/node-path.js.types.lid", "typings for js \"node:path\"\n\nfn basename(path: Text) -> Text\nfn dirname(path: Text) -> Text\n");
    let said = problems_of(&folder);
    assert!(said.contains("try.lid:5:1: another import of node:path says access Files, and a library runs in one place"), "{said}");
}

// @spec JS-022, LIB-007
#[test]
fn reaching_everything_needs_a_reason() {
    let of = |line: &str| {
        let folder = with("project Try\n  needs node 22.0\n", &format!("import basename from js \"node:path\"\n  {line}\n"), "const it = 1\n");
        folder.write("typings/node-path.js.types.lid", "typings for js \"node:path\"\n\nfn basename(path: Text) -> Text\n");
        problems_of(&folder)
    };
    assert!(of("access everything").contains("access everything needs a reason in quotes"), "{}", of("access everything"));
    assert!(of("unsafe \"Quick.\"").contains("JavaScript runs in Node, beside the program, so its import cannot be unsafe"), "{}", of("unsafe \"Quick.\""));
}
