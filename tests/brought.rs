//! Views that a file in JavaScript draws, as the tool checks them: docs/intent/brought.

mod common;
use common::*;

const JS: &str = "export function view(place) {\n  return { show(inputs) {}, gone() {} };\n}\n";
const HEAD: &str = "goal Try \"Try something.\"

app Try for Try
  state said: Text = \"\"

type Seen = Shown | Took(picture: Bytes) | Refused(why: Text)

";
const REST: &str = "
action heard(seen: Seen) {
  said = match seen {
    Shown => \"shown\"
    Took(picture) => \"took {picture.count}\"
    Refused(why) => why
  }
}

view Front(app_now: Try) {
  Eye(label: \"Door\", back: true, tell: fn(seen) { heard(seen) }, look: [Height(50)])
  Words(app_now.said)
}

fn main(screen: Screen) { screen.run(Front) }
";
const EYE: &str = "import view Eye(label: Text, back: Bool, tell: fn(Seen) -> Action) from file \"eye.js\" for Try\n";

fn assert_has(found: &str, words: &str) {
    assert!(found.contains(words), "no {words:?} in:\n{found}");
}

fn folder(import: &str, js: &str, more: &str) -> Folder {
    let folder = Folder::with("try.lid", format!("{HEAD}{import}{REST}{more}"));
    folder.write("eye.js", js);
    folder
}

fn wrong(import: &str, js: &str) -> String {
    let ran = folder(import, js, "").lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 1, "{}", ran.out);
    ran.err
}

// @spec WINDOW-030, WINDOW-033
#[test]
fn an_app_that_shows_one_and_names_no_place_is_for_the_browser() {
    let folder = folder(EYE, JS, "");
    assert_eq!(folder.lidra(&["build", "try.lid"]).code, 0);
    let ran = ran(std::process::Command::new(folder.0.join(PROGRAM)).env("LIDRA_ON", "window"));
    assert_eq!((ran.code, ran.err.lines().next()), (2, Some("This program does not run on window. It runs on page.")));
}

// @spec BRING-001, BRING-030, BRING-031
#[test]
fn a_test_needs_no_javascript() {
    let throws = "throw new Error('nothing runs this');\nexport function view() {}\n";
    let ran = folder(EYE, throws, "
test Front(Try()).read() == [\"Door\", \"\"]
test doing [Hears(label: \"Door\", input: \"tell\", value: Json.write(Took(\"abc\".bytes)))] shows [\"took 3\"]
test doing [Hears(label: \"Door\", input: \"tell\", value: \"\\\"Shown\\\"\")] shows [\"shown\"]
").lidra(&["test", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    let fails = |step: &str| folder(EYE, JS, &format!("\ntest doing [Hears({step})] shows [\"\"]\n")).lidra(&["test", "try.lid"]).err;
    assert_has(&fails("label: \"Door\", input: \"tell\", value: \"3\""), "Door cannot take this. tell was given what does not fit its type. the top: 3 is not one of Shown, Took and Refused");
    assert_has(&fails("label: \"Door\", input: \"tel\", value: \"3\""), "Door cannot take this. it has no function called tel");
    assert_has(&fails("label: \"Dor\", input: \"tell\", value: \"3\""), "no view here that a file draws is called Dor");
}

// @spec BRING-001, BRING-010
#[test]
fn it_is_laid_out_and_can_be_exported() {
    let long = "export import view Eye(label: Text,   back: Bool, tell: fn(Seen) -> Action)   from file \"eye.js\"   for Try\n    device   \"camera\"   \"It shows the door.\"\n";
    let folder = folder(long, JS, "");
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    let laid = std::fs::read_to_string(folder.0.join("try.lid")).unwrap();
    assert!(laid.contains("export import view Eye(\n  label: Text,\n  back: Bool,\n  tell: fn(Seen) -> Action,\n) from file \"eye.js\" for Try\n  device \"camera\" \"It shows the door.\"\n"), "{laid}");
}

// @spec BRING-002, BRING-010
#[test]
fn what_it_is_given_can_cross() {
    let of = |inputs: &str, more: &str| wrong(&format!("import view Eye({inputs}) from file \"eye.js\" for Try\n{more}"), JS);
    assert_has(&of("back: Bool, tell: fn(Seen) -> Action", ""), "Eye needs an input label: Text");
    assert_has(&of("label: Text, back: View, tell: fn(Seen) -> Action", ""), "back is a View, and JavaScript is given only data, or a function from one value of data to an Action");
    assert_has(&of("label: Text, back: Bool, tell: fn(Seen) -> Text", ""), "and JavaScript is given only data");
    assert_has(&of("label: Text, back: Bool, tell: fn(Seen) -> Action, look: Int", ""), "every view has a look, so Eye does not list it");
    let inputs = "label: Text, back: Bool, tell: fn(Seen) -> Action";
    assert_has(&of(inputs, "  device \"kamera\" \"It looks.\"\n"), "no browser has a device called kamera");
    assert_has(&of(inputs, "  device \"camera\" \"\"\n"), "this does not say why Eye needs camera");
    assert_has(&of(inputs, "  device \"camera\" \"a\"\n  device \"camera\" \"b\"\n"), "Eye asks for camera already");
    assert_has(&wrong(&EYE.replace("for Try", "for Tri"), JS), "there is no goal called Tri");
}

// @spec BRING-003
#[test]
fn its_file_must_draw_in_a_page() {
    assert_has(&wrong(&EYE.replace("eye.js", "ear.js"), JS), "there is no file ear.js to draw this view");
    assert_has(&wrong(&EYE.replace("eye.js", "../eye.js"), JS), "../eye.js is outside the program's folder");
    assert_has(&wrong(EYE, "export function draw() {}\n"), "eye.js cannot draw a view in a page: it has no function view to call.");
    assert_has(&wrong(EYE, "export function view( {}\n"), "Expected \")\" but found end of file (eye.js:2)");
    assert_has(&wrong(EYE, "import fs from 'fs';\nexport function view() { fs.x(); }\n"), "Could not resolve \"fs\" (eye.js:1). That is a part of Node, which no page has");
}

// @spec BRING-005, WINDOW-001
#[test]
fn only_a_page_can_show_it() {
    for layer in ["terminal", "window"] {
        let here = Folder::with("try.lid", format!("{}{EYE}{REST}", HEAD.replace("for Try\n  state", &format!("for Try on {layer}\n  state"))));
        here.write("eye.js", JS);
        assert_has(&here.lidra(&["check", "try.lid"]).err, &format!("a view drawn by JavaScript cannot be shown on {layer}"));
    }
}

// @spec BRING-003, BRING-004
#[test]
fn its_file_may_import_packages() {
    let js = "import { ink } from 'tiny-ink';\nexport function view(place) {\n  place.node.textContent = ink;\n}\n";
    let here = folder(EYE, js, "");
    std::fs::create_dir(here.0.join("tiny")).unwrap();
    here.write("tiny/package.json", "{ \"name\": \"tiny-ink\", \"version\": \"1.0.0\", \"main\": \"index.js\" }");
    here.write("tiny/index.js", "exports.ink = 'blue as the sea';\n");
    assert_has(&here.lidra(&["check", "try.lid"]).err, "Could not resolve \"tiny-ink\" (eye.js:1)");
    here.write("packages.lid", "packages for Try\n  js \"tiny-ink\" 1.0.0 from \"tiny\"\n");
    let ran = here.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    assert!(here.written().contains("blue as the sea"));
}

// @spec BRING-012
#[test]
fn intent_lists_its_devices() {
    let here = folder(&format!("{EYE}  device \"camera\" \"It shows the door.\"\n"), JS, "");
    assert_has(&here.lidra(&["intent", "try.lid"]).out, "view Eye may use the camera: It shows the door.\n");
}
