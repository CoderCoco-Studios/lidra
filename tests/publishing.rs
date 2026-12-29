//! Packages written in Lidra: docs/intent/publishing.

mod common;
use common::*;
use std::fs;

const COLORS: &str = "\
goal Colors \"Make every color easy to read.\"
  rule readable \"Text can be read on every shade.\"
  choice two \"Two shades. More lost: nobody asked.\"

module Colors for Colors

import half from Numbers

export type Shade = Light | Dark

export error TooBright(brightness: Int) \"{brightness} is over 100.\"

export fn shade(brightness: Int) -> Shade
  fails TooBright
  keeps readable
{
  if brightness > most { fail TooBright(brightness) }
  if half(brightness) > 25 { Light } else { Dark }
}
test readable: shade(80) == Light

const most = 100
fn secret() -> Int { 1 }
test secret() == 1
";
const NUMBERS: &str = "\
goal Numbers \"Count.\"

module Numbers for Numbers

export fn half(number: Int) -> Int { number.quotient(2) }
";
const PALETTES: &str = "\
goal Palettes \"Colors that go together.\"

module Palettes for Palettes

import Shade from Colors

export fn both() -> List<Shade> { [Light, Dark] }
";
const PACKAGE: &str = "packages for Colors\n  publishes \"ann/colors\" 1.2.0\n    license \"MIT\"\n    module Palettes\n";

fn paint(rest: &str) -> String {
    format!("goal Paint \"Paint walls.\"\n\nmodule Paint for Paint\n\n{rest}")
}

/// Puts a file where it belongs, with the folders around it.
fn put(folder: &Folder, name: &str, text: &str) {
    let path = folder.0.join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

/// A program that uses the package `ann/colors` from the folder beside it.
fn painted(code: &str) -> Folder {
    let folder = Folder::new();
    put(&folder, "paint.lid", &paint(code));
    put(&folder, "packages.lid", "packages for Paint\n  lidra \"ann/colors\" 1.2.0 from \"colors\"\n");
    for (name, text) in [("colors", COLORS), ("numbers", NUMBERS), ("palettes", PALETTES)] {
        put(&folder, &format!("colors/{name}.lid"), text);
    }
    put(&folder, "colors/packages.lid", PACKAGE);
    folder
}

fn fine(folder: &Folder) -> String {
    let ran = folder.lidra(&["check", "paint.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
    ran.out
}

/// What is wrong with the program, or with this file.
fn wrong_in(folder: &Folder, file: &str) -> String {
    let ran = folder.lidra(&["check", file]);
    assert_eq!(ran.code, 1, "{}{}", ran.out, ran.err);
    ran.err
}

fn wrong(folder: &Folder) -> String {
    wrong_in(folder, "paint.lid")
}

/// Asserts that a text has another in it.
#[track_caller]
fn says(text: &str, part: &str) {
    assert!(text.contains(part), "no {part:?} in:\n{text}");
}

// Using a package

// @spec PUB-001, PUB-002, PUB-011, PUB-014
#[test]
fn a_package_is_used_like_the_programs_own_files() {
    let folder = painted("import shade, Shade, TooBright from lidra \"ann/colors\" for Paint
import both from lidra \"ann/colors\" module \"Palettes\" for Paint

fn wall(brightness: Int) -> Shade fails TooBright { try shade(brightness) }
test wall(80) == Light
test wall(101) fails TooBright(101)
test both() == [Light, Dark]

fn main(terminal: Terminal) {
  match wall(10) {
    Light => terminal.print(\"light\")
    Dark => terminal.print(\"dark\")
    TooBright(brightness) => terminal.print(\"{brightness}\")
  }
}
");
    // Its tests are its author's, and its files stay as they are.
    says(&fine(&folder), "OK: 1 goal, 2 functions, 3 tests");
    assert_eq!(folder.lidra(&["run", "paint.lid"]).out, "dark\n");
    assert_eq!(names(&folder.0.join("colors")), ["colors.lid", "numbers.lid", "packages.lid", "palettes.lid"]);
    assert!(!folder.0.join("packages.lock").exists());
}

// @spec PUB-002
#[test]
fn a_package_keeps_the_rest_to_itself() {
    let said = wrong(&painted("import secret from lidra \"ann/colors\" for Paint\ntest secret() == 1\n"));
    says(&said, "paint.lid:5:8: ann/colors keeps secret to itself\n");
    let said = wrong(&painted("import half from lidra \"ann/colors\" module \"Numbers\" for Paint\ntest half(4) == 2\n"));
    says(&said, "paint.lid:5:24: ann/colors has no module called Numbers. It offers Colors and Palettes\n");
}

// @spec PUB-011
#[test]
fn names_of_a_package_and_the_program_stay_apart() {
    let folder = painted("import shade, Shade as Theirs from lidra \"ann/colors\" for Paint
import half from Numbers

type Shade = Blue | Green
fn mine() -> Shade { if half(4) == 4 { Blue } else { Green } }
test mine() == Blue
fn other(one: Theirs) -> Int { if one == Light { 1 } else { 2 } }
test other(try shade(80)) == 1
");
    put(&folder, "numbers.lid", "goal Colors \"The same names as in the package.\"\n  rule readable \"Another rule.\"\n\nmodule Numbers for Colors\n\nexport fn half(number: Int) -> Int\n  keeps readable\n{\n  number\n}\ntest readable: half(4) == 4\n");
    fine(&folder);
}

// @spec PUB-011
#[test]
fn an_import_of_a_package_needs_its_line_and_a_goal() {
    let folder = painted("import shade from lidra \"ann/paint\" for Paint\ntest shade(80) != shade(1)\n");
    let said = wrong(&folder);
    says(&said, "paint.lid:5:1: ann/paint is not in packages.lid\n");
    says(&said, "  try: lidra add lidra ann/paint\n");
    put(&folder, "paint.lid", &paint("test 1 == 1\n"));
    let said = wrong(&folder);
    says(&said, "packages.lid:2:3: nothing imports ann/colors\n");
    says(&said, "  try: lidra remove lidra ann/colors\n");
    says(&wrong(&painted("import shade from lidra \"ann/colors\" for Pain\ntest shade(80) != shade(1)\n")), "there is no goal called Pain\n");
    says(&wrong(&painted("import shade from lidra \"ann/colors\" for Paint\n  together\ntest shade(80) != shade(1)\n")), "its import takes only access, unsafe, device, rule and test real");
}

// @spec PUB-011
#[test]
fn a_rule_under_the_import_is_the_programs() {
    let folder = painted("import shade from lidra \"ann/colors\" for Paint\n  rule calm \"No wall is too bright.\"\n\ntest calm: shade(80) != shade(1)\n");
    fine(&folder);
    says(&folder.lidra(&["intent", "paint.lid"]).out, "  rule calm: No wall is too bright.\n    no code says it keeps this\n    proved by the test on line 8");
}

// @spec PUB-053, PUB-054
#[test]
fn names_of_packages_are_small_and_have_an_owner() {
    let folder = painted("import shade from lidra \"Ann/Colors\" for Paint\ntest shade(80) != shade(1)\n");
    put(&folder, "packages.lid", "packages for Paint\n  lidra \"ANN/colors\" 1.2.0 from \"colors\"\n");
    says(&fine(&folder), "Put packages.lid in Lidra's layout.");
    says(&fs::read_to_string(folder.0.join("packages.lid")).unwrap(), "  lidra \"ann/colors\" 1.2.0 from \"colors\"\n");
    for (line, why) in [
        ("lidra \"colors\" 1.2.0", "colors has no owner before it, as in ann/colors, so its line says where it is"),
        ("lidra \"ann/co lors\" 1.2.0", "ann/co lors is no name of a package"),
        ("lidra \"ann/../colors\" 1.2.0", "ann/../colors is no name of a package"),
        ("lidra \"-ann/colors\" 1.2.0", "-ann/colors is no name of a package"),
        ("lidra \"ann/colors\" 1.2", "expected a version of three numbers, such as 1.2.0"),
        ("lidra \"ann/colors\" 1.2.0-beta", "expected a version of three numbers, such as 1.2.0"),
        ("lidra \"ann/colors\" 1.2.0 from \"http://example.com/colors\"", "expected a folder or an https address in quotes"),
    ] {
        put(&folder, "packages.lid", &format!("packages for Paint\n  {line}\n"));
        says(&wrong(&folder), why);
    }
}

// @spec PUB-001
#[test]
fn what_a_package_publishes_is_read_and_laid_out() {
    let folder = painted("");
    put(&folder, "colors/packages.lid", "packages for Colors\n  needs lidra 0.1\n  publishes \"ann/Colors\" 1.2.0\n  module Palettes\n  license \"MIT\"\n  withdrawn 1.1.0 \"It loses the last color.\"\n");
    let ran = folder.lidra(&["check", "colors/colors.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
    assert_eq!(fs::read_to_string(folder.0.join("colors/packages.lid")).unwrap(), "packages for Colors\n  publishes \"ann/colors\" 1.2.0\n    license \"MIT\"\n    module Palettes\n    withdrawn 1.1.0 \"It loses the last color.\"\n  needs lidra 0.1\n");
    for (line, why) in [
        ("publishes \"colors\" 1.0.0", "colors has no owner before it"),
        ("publishes \"ann/colors\"", "expected a version of three numbers, such as 1.2.0"),
        ("license \"MIT\"", "license stands under the line with publishes"),
        ("publishes \"ann/colors\" 1.0.0\n    license \"\"", "expected the name of a license in quotes, such as \"MIT\""),
        ("publishes \"ann/colors\" 1.0.0\n    module palettes", "expected the name of a module"),
        ("publishes \"ann/colors\" 1.0.0\n    withdrawn 0.9.0 \"\"", "withdrawn does not say why"),
        ("publishes \"ann/colors\" 1.0.0\n  publishes \"ann/other\" 1.0.0", "there is already a line with publishes"),
    ] {
        put(&folder, "colors/packages.lid", &format!("packages for Colors\n  {line}\n"));
        says(&wrong_in(&folder, "colors/colors.lid"), why);
    }
}

// Making a package

// @spec PUB-003
#[test]
fn a_package_offers_every_type_that_its_functions_need() {
    let folder = painted("");
    let numbers = "goal Numbers \"Count.\"\n\nmodule Numbers for Numbers\n\nexport type Count = Few | Many\nexport fn half(number: Int) -> Int { number.quotient(2) }\n";
    put(&folder, "colors/numbers.lid", numbers);
    let code = COLORS.replace("import half from", "import half, Count from").replace("fn secret()", "type Inner { size: Int }\nexport fn counted() -> List<Count> { [] }\nexport type Outer { inner: Inner }\nfn secret()");
    put(&folder, "colors/colors.lid", &code);
    let said = wrong_in(&folder, "colors/colors.lid");
    says(&said, "counted needs the type Count, which this package does not offer\n");
    says(&said, "  try: a line in packages.lid under publishes: module Numbers\n");
    says(&said, "Outer needs the type Inner, which this package does not offer\n");
    says(&said, "  try: export type Inner\n");
    // Without publishes, it is only a program of several files.
    put(&folder, "colors/packages.lid", "packages for Colors\n");
    assert_eq!(folder.lidra(&["check", "colors/colors.lid"]).code, 0);
}

// @spec PUB-002
#[test]
fn each_module_that_a_package_offers_is_checked_with_it() {
    let folder = painted("");
    put(&folder, "colors/palettes.lid", &PALETTES.replace("[Light, Dark]", "[Light, 3]"));
    says(&wrong_in(&folder, "colors/colors.lid"), "palettes.lid:7:");
    put(&folder, "colors/packages.lid", &PACKAGE.replace("Palettes", "Pallets"));
    says(&wrong_in(&folder, "colors/colors.lid"), "packages.lid:4:12: there is no file pallets.lid beside this one\n");
}

// @spec PUB-004
#[test]
fn a_package_has_no_app() {
    let folder = painted("");
    put(&folder, "colors/demo.lid", "goal Demo \"Show colors.\"\n\napp Demo for Demo\n  state count: Int = 0\n\naction up() { count += 1 }\n");
    let said = wrong_in(&folder, "colors/colors.lid");
    says(&said, "packages.lid:2:3: this folder is a package, and demo.lid holds an app, which nobody can import\n");
}

// @spec PUB-005
#[test]
fn a_package_for_a_newer_lidra_is_refused() {
    let folder = painted("import shade from lidra \"ann/colors\" for Paint\ntest shade(80) != shade(1)\n");
    put(&folder, "colors/packages.lid", &format!("{PACKAGE}  needs lidra 99.1\n"));
    let ran = folder.lidra(&["check", "paint.lid"]);
    assert_eq!(ran.code, 2);
    says(&ran.err, &format!("ann/colors 1.2.0 needs Lidra 99.1, and this is {}.\n  try: update Lidra\n", env!("CARGO_PKG_VERSION")));
    put(&folder, "colors/packages.lid", &format!("{PACKAGE}  needs lidra 0.1\n"));
    fine(&folder);
}

// @spec PUB-014
#[test]
fn a_folder_must_hold_the_package_that_its_line_names() {
    let folder = painted("import shade from lidra \"ann/colors\" for Paint\ntest shade(80) != shade(1)\n");
    for (theirs, why) in [
        ("packages for Colors\n  publishes \"ann/colors\" 1.3.0\n", "ann/colors in colors is version 1.3.0, not 1.2.0"),
        ("packages for Colors\n  publishes \"ben/colors\" 1.2.0\n", "The folder colors holds ben/colors, and not ann/colors"),
        ("packages for Colors\n", "The folder colors holds no package: its packages.lid has no line with publishes"),
    ] {
        put(&folder, "colors/packages.lid", theirs);
        let ran = folder.lidra(&["check", "paint.lid"]);
        assert_eq!(ran.code, 2, "{}", ran.err);
        says(&ran.err, why);
    }
    fs::remove_dir_all(folder.0.join("colors")).unwrap();
    says(&folder.lidra(&["check", "paint.lid"]).err, "Lidra could not find colors, where a package comes from");
}

// @spec PUB-012
#[test]
fn the_guide_shows_what_a_package_offers() {
    let ran = painted("").lidra(&["guide", "lidra", "ann/colors"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert_eq!(ran.out, "\
ann/colors 1.2.0

import ... from lidra \"ann/colors\" for YourGoal

goal Colors: Make every color easy to read.
  rule readable: Text can be read on every shade.

type Shade = Light | Dark
error TooBright(brightness: Int) \"{brightness} is over 100.\"
fn shade(brightness: Int) -> Shade fails TooBright
  keeps readable

import ... from lidra \"ann/colors\" module \"Palettes\" for YourGoal

goal Palettes: Colors that go together.

fn both() -> List<Shade>
");
    let ran = painted("").lidra(&["guide", "lidra", "ann/colors", "shade"]);
    assert_eq!(ran.out, "fn shade(brightness: Int) -> Shade fails TooBright\n  keeps readable: Text can be read on every shade.\n");
    says(&painted("").lidra(&["guide", "lidra", "ann/colors", "secret"]).err, "ann/colors offers nothing called secret. It offers Shade, TooBright, shade, both");
}

// Packages from GitHub, for which a folder stands in

/// Runs a command with the folder `github` in place of github.com.
fn online(folder: &Folder, args: &[&str]) -> Ran {
    ran(folder.command().args(args).env("GIT_CONFIG_COUNT", "1").env("GIT_CONFIG_KEY_0", format!("url.file://{}/github/.insteadOf", folder.0.display())).env("GIT_CONFIG_VALUE_0", "https://github.com/"))
}

fn git(place: &std::path::Path, args: &[&str]) {
    let done = std::process::Command::new("git").current_dir(place).args(["-c", "user.name=Ann", "-c", "user.email=ann@example.com", "-c", "init.defaultBranch=main", "-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"]).args(args).output().unwrap();
    assert!(done.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&done.stderr));
}

/// Commits these files to a repository that stands in for one on GitHub, and tags it.
fn publish(folder: &Folder, repository: &str, tag: &str, files: &[(&str, &str)]) {
    let place = folder.0.join("github").join(repository);
    if !place.exists() {
        fs::create_dir_all(&place).unwrap();
        git(&place, &["init", "-q"]);
    }
    for (name, text) in files {
        put(folder, &format!("github/{repository}/{name}"), text);
    }
    git(&place, &["add", "-A"]);
    git(&place, &["commit", "-q", "--allow-empty", "-m", tag]);
    git(&place, &["tag", "-f", tag]);
}

fn colors(folder: &Folder, version: &str, code: &str) {
    publish(folder, "ann/colors", &format!("v{version}"), &[("packages.lid", &PACKAGE.replace("1.2.0", version)), ("colors.lid", code), ("numbers.lid", NUMBERS), ("palettes.lid", PALETTES)]);
}

const WALL: &str = "import shade from lidra \"ann/colors\" for Paint\n\ntest shade(80) != shade(1)\n";

/// A program, and `ann/colors` in two versions online.
fn shop_online() -> Folder {
    let folder = Folder::new();
    put(&folder, "paint.lid", &format!("{}\nfn main(terminal: Terminal) {{ terminal.print(\"hello\") }}\n", paint(WALL)));
    colors(&folder, "1.1.0", COLORS);
    colors(&folder, "1.2.0", COLORS);
    folder
}

#[track_caller]
fn good(ran: Ran) -> String {
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    ran.out
}

// @spec PUB-010, PUB-050, PUB-052, PUB-055
#[test]
fn a_package_is_added_in_its_newest_version_and_locked() {
    let folder = shop_online();
    assert_eq!(good(online(&folder, &["add", "lidra", "Ann/Colors"])), "Added ann/colors 1.2.0.\n");
    assert_eq!(fs::read_to_string(folder.0.join("packages.lid")).unwrap(), "packages for Paint\n  lidra \"ann/colors\" 1.2.0\n");
    let lock = fs::read_to_string(folder.0.join("packages.lock")).unwrap();
    let print = lock.strip_prefix("lidra \"ann/colors\" 1.2.0 \"1:").and_then(|rest| rest.strip_suffix("\"\n")).unwrap();
    assert!(print.len() == 64 && print.chars().all(|letter| letter.is_ascii_hexdigit()), "{lock}");
    // Once it is here, nothing is fetched.
    fs::remove_dir_all(folder.0.join("github")).unwrap();
    says(&fine(&folder), "OK: 1 goal");
    assert_eq!(good(online(&folder, &["remove", "lidra", "ann/colors"])), "Removed ann/colors.\n");
    assert_eq!(fs::read_to_string(folder.0.join("packages.lock")).unwrap(), "");
}

// @spec PUB-010
#[test]
fn a_version_can_be_chosen() {
    let folder = shop_online();
    assert_eq!(good(online(&folder, &["add", "lidra", "ann/colors", "1.1.0"])), "Added ann/colors 1.1.0.\n");
    says(&online(&folder, &["add", "lidra", "ann/colors"]).err, "packages.lid has ann/colors 1.1.0 already.\n  try: lidra update lidra ann/colors\n");
    assert_eq!(good(online(&folder, &["update"])), "lidra ann/colors 1.1.0, newest 1.2.0\n  try: lidra update lidra ann/colors\n");
    says(&good(online(&folder, &["update", "lidra", "ann/colors"])), "Updated ann/colors from 1.1.0 to 1.2.0.");
    assert_eq!(good(online(&folder, &["update"])), "Every package is at its newest version.\n");
    says(&online(&folder, &["add", "lidra", "ann/paint"]).err, "There is no package ann/paint that you can read at https://github.com/ann/paint.\n");
    let other = shop_online();
    says(&online(&other, &["add", "lidra", "ann/colors", "3.0.0"]).err, "ann/colors has no version 3.0.0. The newest is 1.2.0.\n");
    assert_eq!(other.names(), ["github", "paint.lid"]);
}

// @spec PUB-031, BRING-011
#[test]
fn a_view_that_uses_a_device_is_offered_and_must_be_allowed() {
    let folder = Folder::new();
    let file = |version: &str| format!("packages for Eyes\n  publishes \"ann/colors\" {version}\n    license \"MIT\"\n  needs lidra 0.1\n");
    let code = |device: &str, input: &str| format!("goal Eyes \"See.\"\n\nmodule Eyes for Eyes\n\nexport import view Eye({input}: Text) from file \"eye.js\" for Eyes\n{device}");
    publish(&folder, "ann/colors", "v1.0.0", &[("packages.lid", &file("1.0.0")), ("eyes.lid", &code("", "label")), ("eye.js", "export const view = () => ({ show() {} });\n")]);
    git(&folder.0, &["clone", "-q", "github/ann/colors", "own"]);
    git(&folder.0.join("own"), &["remote", "set-url", "origin", "https://github.com/ann/colors"]);
    put(&folder, "own/packages.lid", &file("1.1.0"));
    put(&folder, "own/eyes.lid", &code("  device \"camera\" \"It looks.\"\n", "label"));
    sent(&folder);
    says(&in_own(&folder, &["publish"]).err, "after 1.0.0 the version must be 2.0.0 or higher, since:\n    a program must now allow it: device \"camera\"\n");
    put(&folder, "own/eyes.lid", &code("", "name"));
    sent(&folder);
    says(&in_own(&folder, &["publish"]).err, "since:\n    view Eye(label: Text) is now view Eye(name: Text)\n");
}

// @spec PUB-047
#[test]
fn a_withdrawn_version_is_passed_over() {
    let folder = shop_online();
    publish(&folder, "ann/colors", "v1.2.1", &[("packages.lid", &PACKAGE.replace("1.2.0", "1.2.1").replace("    module", "    withdrawn 1.2.1 \"It loses the last color.\"\n    module"))]);
    says(&good(online(&folder, &["add", "lidra", "ann/colors"])), "Added ann/colors 1.2.0.");
    let other = shop_online();
    publish(&other, "ann/colors", "v1.2.1", &[("packages.lid", &PACKAGE.replace("1.2.0", "1.2.1").replace("    module", "    withdrawn 1.2.0 \"It loses the last color.\"\n    module"))]);
    good(online(&other, &["add", "lidra", "ann/colors", "1.2.0"]));
    says(&good(online(&other, &["update"])), "ann/colors 1.2.0 was withdrawn: It loses the last color.\n");
}

// @spec PUB-051
#[test]
fn a_moved_tag_is_noticed() {
    let folder = shop_online();
    good(online(&folder, &["add", "lidra", "ann/colors"]));
    colors(&folder, "1.2.0", &COLORS.replace("25", "26"));
    let elsewhere = folder.0.join("cache");
    let ran = ran(folder.command().args(["check", "paint.lid"]).env("LIDRA_CACHE", elsewhere).env("GIT_CONFIG_COUNT", "1").env("GIT_CONFIG_KEY_0", format!("url.file://{}/github/.insteadOf", folder.0.display())).env("GIT_CONFIG_VALUE_0", "https://github.com/"));
    assert_eq!(ran.code, 2);
    says(&ran.err, "ann/colors 1.2.0 is not what it was when packages.lock was written, so it is not used.\n");
}

// @spec PUB-010, PUB-053
#[test]
fn a_package_can_be_a_folder_of_a_repository() {
    let folder = shop_online();
    let package = PACKAGE.replace("ann/colors", "ann/tools/colors");
    let files = [("Colors/packages.lid", package.as_str()), ("Colors/colors.lid", COLORS), ("Colors/numbers.lid", NUMBERS), ("Colors/palettes.lid", PALETTES), ("other.txt", "not a part of it")];
    publish(&folder, "ann/tools", "Colors/v1.2.0", &files);
    put(&folder, "paint.lid", &fs::read_to_string(folder.0.join("paint.lid")).unwrap().replace("ann/colors", "ann/tools/colors"));
    assert_eq!(good(online(&folder, &["add", "lidra", "ann/tools/colors", "from", "github/ann/tools/Colors"])), "Added ann/tools/colors 1.2.0.\n");
    fine(&folder);
    good(online(&folder, &["remove", "lidra", "ann/tools/colors"]));
    assert_eq!(good(online(&folder, &["add", "lidra", "ann/tools/colors"])), "Added ann/tools/colors 1.2.0.\n");
    fine(&folder);
}

// @spec PUB-014
#[test]
fn a_package_can_come_from_another_address() {
    let folder = shop_online();
    put(&folder, "paint.lid", &fs::read_to_string(folder.0.join("paint.lid")).unwrap().replace("ann/colors", "colors"));
    assert_eq!(good(online(&folder, &["add", "lidra", "colors", "1.2.0", "from", "https://github.com/ann/colors"])), "Added colors 1.2.0.\n");
    fine(&folder);
    says(&fs::read_to_string(folder.0.join("packages.lid")).unwrap(), "  lidra \"colors\" 1.2.0 from \"https://github.com/ann/colors\"\n");
}

// @spec PUB-013, PUB-022
#[test]
fn a_packages_tests_run_when_it_is_added() {
    let folder = shop_online();
    colors(&folder, "1.3.0", &COLORS.replace("shade(80) == Light", "shade(80) == Dark"));
    let ran = online(&folder, &["add", "lidra", "ann/colors"]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    says(&ran.out, "Added ann/colors 1.3.0.\nIts own tests fail on this machine:\ncolors.lid:19:1: test failed\n");
}

// @spec PUB-013
#[test]
fn a_package_with_a_library_outside_is_not_run_when_it_is_added() {
    let folder = Folder::new();
    put(&folder, "paint.lid", "goal Paint \"Paint walls.\"\n\nmodule Paint for Paint\n\nfn main(terminal: Terminal) { terminal.print(\"hello\") }\n");
    let photos = photos("  access everything \"It looks around.\"\n  test real \"It is only text.\"\n", "", "");
    let code = fs::read_to_string(photos.0.join("photos/photos.lid")).unwrap() + "\ntest (try name(\"a/b.png\")) == \"wrong\"\n";
    let read = |name: &str| fs::read_to_string(photos.0.join("photos").join(name)).unwrap();
    publish(&folder, "ann/photos", "v1.0.0", &[("photos.lid", &code), ("packages.lid", &read("packages.lid")), ("typings/node-path.js.types.lid", &read("typings/node-path.js.types.lid"))]);
    assert_eq!(good(online(&folder, &["add", "lidra", "ann/photos"])), "Added ann/photos 1.0.0.\n");
}

// @spec PUB-058
#[cfg(unix)]
#[test]
fn a_package_with_a_link_is_refused() {
    let folder = shop_online();
    std::os::unix::fs::symlink("/etc/passwd", folder.0.join("github/ann/colors/names.txt")).unwrap();
    colors(&folder, "1.4.0", COLORS);
    says(&online(&folder, &["add", "lidra", "ann/colors"]).err, "ann/colors 1.4.0 holds the link names.txt, and not every system has links");
}

// Versions

const UNITS: &str = "goal Units \"Measure.\"\n\nmodule Units for Units\n\nexport type Meters { count: Int }\nexport fn size() -> Int { 1 }\nexport fn meters() -> Meters { Meters(1) }\ntest size() == 1\n";

fn units(folder: &Folder, version: &str, size: &str) {
    let package = format!("packages for Units\n  publishes \"ben/units\" {version}\n    license \"MIT\"\n");
    publish(folder, "ben/units", &format!("v{version}"), &[("packages.lid", &package), ("units.lid", &UNITS.replace('1', size))]);
}

/// A package that uses `ben/units` in this version.
fn leans(folder: &Folder, name: &str, version: &str) {
    let small = name.to_lowercase();
    let package = format!("packages for {name}\n  publishes \"ann/{small}\" 1.0.0\n    license \"MIT\"\n  lidra \"ben/units\" {version}\n");
    let code = format!("goal {name} \"Lean on another.\"\n\nmodule {name} for {name}\n\nimport meters, Meters, size from lidra \"ben/units\" for {name}\n\nexport fn {small}() -> Int {{ size() }}\nexport fn {small}_meters() -> Meters {{ meters() }}\n");
    publish(folder, &format!("ann/{small}"), "v1.0.0", &[("packages.lid", &package), (&format!("{small}.lid"), &code)]);
}

// @spec PUB-034
#[test]
fn the_highest_version_asked_for_is_taken() {
    let folder = Folder::new();
    for (version, size) in [("1.2.0", "2"), ("1.4.1", "4"), ("1.5.0", "5")] {
        units(&folder, version, size);
    }
    leans(&folder, "First", "1.2.0");
    leans(&folder, "Second", "1.4.1");
    put(&folder, "paint.lid", &paint("import first, first_meters from lidra \"ann/first\" for Paint\nimport second, second_meters from lidra \"ann/second\" for Paint\n\ntest first() == 4\ntest second() == 4\ntest first_meters() == second_meters()\n"));
    put(&folder, "packages.lid", "packages for Paint\n  lidra \"ann/first\" 1.0.0\n  lidra \"ann/second\" 1.0.0\n");
    good(online(&folder, &["check", "paint.lid"]));
    let lock = fs::read_to_string(folder.0.join("packages.lock")).unwrap();
    let names: Vec<String> = lock.lines().map(|line| line.split(" \"1:").next().unwrap().to_string()).collect();
    assert_eq!(names, ["lidra \"ann/first\" 1.0.0", "lidra \"ann/second\" 1.0.0", "lidra \"ben/units\" 1.4.1"]);
    // @spec PUB-057
    put(&folder, "packages.lid", "packages for Paint\n  lidra \"ann/first\" 1.0.0\n  lidra \"ann/second\" 1.0.0\n  lidra \"ben/units\" 1.3.0\n");
    units(&folder, "1.3.0", "3");
    says(&online(&folder, &["check", "paint.lid"]).err, "ann/second 1.0.0 needs ben/units 1.4.1, and packages.lid lists 1.3.0.\n  try: write 1.4.1 there\n");
}

// @spec PUB-032, PUB-034
#[test]
fn different_first_numbers_stand_side_by_side() {
    for (one, two) in [("1.2.0", "2.0.0"), ("0.2.5", "0.3.0")] {
        let folder = Folder::new();
        units(&folder, one, "2");
        units(&folder, two, "3");
        leans(&folder, "First", one);
        leans(&folder, "Second", two);
        put(&folder, "packages.lid", "packages for Paint\n  lidra \"ann/first\" 1.0.0\n  lidra \"ann/second\" 1.0.0\n");
        let code = "import first, first_meters from lidra \"ann/first\" for Paint\nimport second, second_meters from lidra \"ann/second\" for Paint\n\ntest first() == 2\ntest second() == 3\n";
        let same = "test first_meters() == second_meters()\n";
        put(&folder, "paint.lid", &paint(&format!("{code}{same}")));
        let ran = online(&folder, &["check", "paint.lid"]);
        assert_eq!(ran.code, 1, "{}", ran.out);
        says(&ran.err, "a Meters");
        put(&folder, "paint.lid", &paint(&code.replace(", first_meters", "").replace(", second_meters", "")));
        good(online(&folder, &["check", "paint.lid"]));
    }
}

// What a package brings along

/// `ann/photos`, which calls a library in Node and one in C.
fn photos(says: &str, more: &str, import: &str) -> Folder {
    let folder = Folder::new();
    put(&folder, "photos/packages.lid", &format!("packages for Photos\n  publishes \"ann/photos\" 1.0.0\n    license \"MIT\"\n  needs node 22.0\n{more}"));
    put(&folder, "photos/photos.lid", &format!("goal Photos \"Handle photos.\"\n\nmodule Photos for Photos\n\nimport basename from js \"node:path\" for Photos\n{says}\nexport fn name(path: Text) -> Text fails JSError {{ try basename(path) }}\n"));
    put(&folder, "photos/typings/node-path.js.types.lid", "typings for js \"node:path\"\n\nfn basename(path: Text) -> Text\n");
    put(&folder, "paint.lid", &paint(&format!("import name from lidra \"ann/photos\" for Paint\n{import}\ntest (try name(\"a/b.png\")) == \"b.png\"\n")));
    put(&folder, "packages.lid", "packages for Paint\n  lidra \"ann/photos\" 1.0.0 from \"photos\"\n");
    folder
}

// @spec PUB-020, PUB-023, PUB-024
#[test]
fn a_library_outside_the_program_is_allowed_by_the_program() {
    let said = wrong(&photos("  access none\n", "", ""));
    says(&said, "paint.lid:5:1: ann/photos brings node:path, which runs in Node, so this import has to allow it\n");
    says(&said, "  try: access none\n");
    let said = wrong(&photos("  access Files\n", "", "  access none\n"));
    says(&said, "ann/photos brings node:path, which may reach Files, so this import has to allow it\n");
    says(&said, "  try: access Files\n");
    let said = wrong(&photos("  access everything \"It looks around.\"\n  test real \"It is only text.\"\n", "", "  access Files\n"));
    says(&said, "  try: access everything \"It looks around.\"\n");
    let folder = photos("  access Files\n", "", "  access Files, Programs\n");
    let code = fs::read_to_string(folder.0.join("paint.lid")).unwrap();
    put(&folder, "paint.lid", &format!("{code}\nfn main(terminal: Terminal) fails JSError {{ terminal.print(try name(\"a/b.png\")) }}\n"));
    says(&fine(&folder), "Needs Node 22.0, for node:path");
    assert_eq!(folder.names(), [".lidra", "packages.lid", "paint.lid", "photos"]);
    let ran = folder.lidra(&["intent", "paint.lid"]);
    says(&ran.out, "  lidra ann/photos 1.0.0 for Paint\n    brings js node:path, which may reach Files\n");
}

// @spec PUB-026
#[test]
fn a_test_does_not_reach_the_network_through_a_package_by_accident() {
    let everything = "  access everything \"It looks around.\"\n";
    let real = "  test real \"It is only text.\"\n";
    let said = wrong(&photos(&format!("{everything}{real}"), "", everything));
    says(&said, "this test can reach node:path, which may reach the network\n");
    says(&said, "  try: test real \"why\" under the import of ann/photos\n");
    fine(&photos(&format!("{everything}{real}"), "", &format!("{everything}{real}")));
}

// @spec PUB-024
#[test]
fn typings_of_the_program_come_first() {
    let folder = photos("  access none\n", "", "  access none\nimport extname from js \"node:path\" for Paint\n  access none\n");
    put(&folder, "typings/node-path.js.types.lid", "typings for js \"node:path\"\n\nfn extname(path: Text) -> Text\n");
    let code = fs::read_to_string(folder.0.join("paint.lid")).unwrap();
    put(&folder, "paint.lid", &format!("{code}test (try extname(\"b.png\")) == \".png\"\n"));
    fine(&folder);
    let typings = fs::read_to_string(folder.0.join("typings/node-path.js.types.lid")).unwrap();
    says(&typings, "fn extname(path: Text) -> Text\n");
    says(&typings, "fn basename(path: Text) -> Text\n");
}

// @spec PUB-021
#[test]
fn install_scripts_are_allowed_by_the_program() {
    let folder = photos("  access none\n", "  js \"shout\" 1.0.0 from \"shout\"\n    scripts \"It builds itself.\"\n", "  access none\n");
    put(&folder, "photos/shout/package.json", "{\"name\": \"shout\", \"version\": \"1.0.0\"}");
    let said = wrong(&folder);
    says(&said, "packages.lid:2:3: ann/photos brings shout, whose install scripts want to run\n");
    says(&said, "  try: a line under it: scripts \"It builds itself.\"\n");
}

// @spec PUB-035
#[test]
fn a_library_that_two_packages_need_is_there_once() {
    let folder = photos("  access none\n", "  js \"shout\" 2.0.0\n", "  access none\n");
    put(&folder, "packages.lid", "packages for Paint\n  js \"shout\" 1.0.0\n  lidra \"ann/photos\" 1.0.0 from \"photos\"\n");
    says(&folder.lidra(&["check", "paint.lid"]).err, "The program needs shout 1.0.0, and ann/photos 1.0.0 needs shout 2.0.0. Only one of them can be there.\n");
    let folder = photos("  access none\n", "  js \"shout\" 1.4.0\n", "  access none\n");
    put(&folder, "packages.lid", "packages for Paint\n  js \"shout\" 1.0.0\n  lidra \"ann/photos\" 1.0.0 from \"photos\"\n");
    says(&folder.lidra(&["check", "paint.lid"]).err, "ann/photos 1.0.0 needs shout 1.4.0, and packages.lid lists 1.0.0.\n  try: write 1.4.0 there\n");
}

fn sums(says: &str, import: &str) -> Folder {
    let folder = Folder::new();
    put(&folder, "sums/packages.lid", "packages for Sums\n  publishes \"ann/sums\" 1.0.0\n    license \"MIT\"\n");
    put(&folder, "sums/add.h", "int add(int a, int b);\n");
    put(&folder, "sums/add.c", "#include \"add.h\"\nint add(int a, int b) { return a + b; }\n");
    put(&folder, "sums/typings/add.h.c.types.lid", "typings for c \"add.h\"\n\nfn add(a: Int32, b: Int32) -> Int32\n");
    put(&folder, "sums/sums.lid", &format!("goal Sums \"Add.\"\n\nmodule Sums for Sums\n\nimport add from c \"add.h\" for Sums\n{says}\nexport fn three() -> Int fails CError {{ Int(try add(a: 1, b: 2)) }}\n"));
    put(&folder, "paint.lid", &paint(&format!("import three from lidra \"ann/sums\" for Paint\n{import}\ntest (try three()) == 3\n")));
    put(&folder, "packages.lid", "packages for Paint\n  lidra \"ann/sums\" 1.0.0 from \"sums\"\n");
    folder
}

// @spec PUB-020
#[test]
fn a_sealed_library_is_let_in_and_an_unsafe_one_is_not() {
    let folder = sums("", "");
    let own = folder.lidra(&["check", "sums/sums.lid"]);
    assert_eq!(own.code, 0, "{}{}", own.out, own.err);
    fine(&folder);
    let said = wrong(&sums("  unsafe \"It is small.\"\n", ""));
    says(&said, "ann/sums brings add.h, which runs directly in the program, so this import has to allow it\n");
    says(&said, "  try: unsafe \"It is small.\"\n");
    fine(&sums("  unsafe \"It is small.\"\n", "  unsafe \"It is small.\"\n"));
}

// @spec PUB-025
#[test]
fn a_python_file_does_not_come_along_yet() {
    let folder = sums("", "");
    let code = fs::read_to_string(folder.0.join("sums/sums.lid")).unwrap();
    put(&folder, "sums/sums.lid", &code.replace("c \"add.h\"", "python \"add.py\"").replace("CError", "PythonError"));
    says(&wrong(&folder), "ann/sums brings add.py, and a package cannot bring a file of Python yet\n");
}

// Publishing

/// Ann's own copy of `ann/colors`, whose first version is online, with this package file
/// and code written over it.
fn own(folder: &Folder, version: &str, code: &str) {
    put(folder, "own/packages.lid", &package(version));
    put(folder, "own/colors.lid", code);
}

fn package(version: &str) -> String {
    format!("{}  needs lidra {}\n", PACKAGE.replace("1.2.0", version), env!("CARGO_PKG_VERSION"))
}

fn author() -> Folder {
    let folder = Folder::new();
    publish(&folder, "ann/colors", "v1.2.0", &[("packages.lid", &package("1.2.0")), ("colors.lid", COLORS), ("numbers.lid", NUMBERS), ("palettes.lid", PALETTES)]);
    git(&folder.0, &["clone", "-q", "github/ann/colors", "own"]);
    let own = folder.0.join("own");
    git(&own, &["remote", "set-url", "origin", "git@github.com:Ann/Colors.git"]);
    folder
}

/// Commits what is in Ann's copy, and sends it to a branch online.
fn sent(folder: &Folder) {
    let own = folder.0.join("own");
    git(&own, &["add", "-A"]);
    git(&own, &["commit", "-q", "--allow-empty", "-m", "Change it"]);
    git(&own, &["push", "-q", "../github/ann/colors", "HEAD:refs/heads/next"]);
}

fn in_own(folder: &Folder, args: &[&str]) -> Ran {
    let own = Folder(folder.0.join("own"));
    let mut command = own.command();
    std::mem::forget(own);
    let stand_in = format!("url.file://{}/github/.insteadOf", folder.0.display());
    command.args(args).env("GIT_CONFIG_COUNT", "2").env("GIT_CONFIG_KEY_0", &stand_in).env("GIT_CONFIG_VALUE_0", "https://github.com/");
    ran(command.env("GIT_CONFIG_KEY_1", format!("url.file://{}/github/ann/colors.insteadOf", folder.0.display())).env("GIT_CONFIG_VALUE_1", "git@github.com:Ann/Colors.git"))
}

fn tags(folder: &Folder) -> String {
    let done = std::process::Command::new("git").current_dir(folder.0.join("github/ann/colors")).arg("tag").output().unwrap();
    String::from_utf8(done.stdout).unwrap()
}

const MORE: &str = "\nexport fn blend(a: Shade, b: Shade) -> Shade { if a == b { a } else { Light } }\ntest blend(a: Light, b: Dark) == Light\n";

// @spec PUB-030, PUB-040, PUB-045, PUB-056
#[test]
fn a_version_is_shown_and_then_published() {
    let folder = author();
    own(&folder, "1.3.0", &format!("{COLORS}{MORE}"));
    sent(&folder);
    let said = good(in_own(&folder, &["publish"]));
    assert!(said.starts_with("ann/colors 1.2.0 -> 1.3.0 is ready.\n  new: fn blend(a: Shade, b: Shade) -> Shade\n  4 files, 2 KB, from "), "{said}");
    says(&said, "\n    colors.lid\n    numbers.lid\n    packages.lid\n    palettes.lid\n");
    assert!(said.ends_with("\nOthers may keep copies of it, as its license (MIT) allows, so it cannot be taken back.\nNothing is sent yet. Publish it: lidra publish --now\n"), "{said}");
    assert_eq!(tags(&folder), "v1.2.0\n");
    let said = good(in_own(&folder, &["publish", "--now"]));
    assert!(said.starts_with("ann/colors 1.2.0 -> 1.3.0 is published.\n"), "{said}");
    assert_eq!(tags(&folder), "v1.2.0\nv1.3.0\n");
    put(&folder, "paint.lid", &format!("{}\nfn main(terminal: Terminal) {{ terminal.print(\"hello\") }}\n", paint(WALL)));
    assert_eq!(good(online(&folder, &["add", "lidra", "ann/colors"])), "Added ann/colors 1.3.0.\n");
    let again = in_own(&folder, &["publish", "--now"]);
    assert_eq!(again.code, 2);
    says(&again.err, "ann/colors 1.3.0 cannot be published:\n  1.3.0 is published already, and a version never changes\n    try: a higher version in packages.lid\n");
}

// @spec PUB-030, PUB-031, PUB-033
#[test]
fn the_version_says_what_changed() {
    let palettes = PALETTES.to_string();
    let changed = |from: &str, to: &str| COLORS.replace(from, to);
    for (lowest, code, palettes, why) in [
        ("1.2.1", changed("half(brightness) > 25", "half(brightness) >= 25"), &palettes, "nothing that it offers changed, only what is inside"),
        ("1.2.1", changed("is over 100.", "is too much."), &palettes, "nothing that it offers changed"),
        ("1.3.0", changed("  choice two", "  rule plain \"There are only shades.\"\n  choice two") + "test plain: shade(1) == Dark\n", &palettes, "new: rule plain \"There are only shades.\""),
        ("2.0.0", changed("on every shade", "on light shades"), &palettes, "rule readable: \"Text can be read on every shade.\" is now \"Text can be read on light shades.\""),
        ("2.0.0", changed("Light | Dark\n", "Light | Dark | Dim\n"), &palettes, "type Shade = Light | Dark is now type Shade = Light | Dark | Dim"),
        ("2.0.0", changed("TooBright(brightness: Int)", "TooBright(brightness: Int, limit: Int)").replace("fail TooBright(brightness)", "fail TooBright(brightness: brightness, limit: most)"), &palettes, "error TooBright(brightness: Int) is now error TooBright(brightness: Int, limit: Int)"),
        ("2.0.0", changed("export error", "error Odd() \"It is odd.\"\nexport error").replace("error Odd", "export error Odd").replace("fails TooBright\n", "fails TooBright, Odd\n").replace("  if brightness", "  if brightness == 1 { fail Odd }\n  if brightness").replace("Odd() ", "Odd "), &palettes, "fn shade: also fails Odd"),
        ("2.0.0", COLORS.into(), &palettes.replace("both", "all"), "fn both is gone"),
    ] {
        let folder = author();
        put(&folder, "own/palettes.lid", palettes);
        own(&folder, lowest, &code);
        sent(&folder);
        says(&good(in_own(&folder, &["publish"])), why);
        if lowest != "1.2.1" {
            own(&folder, "1.2.1", &code);
            sent(&folder);
            let ran = in_own(&folder, &["publish", "--now"]);
            assert_eq!(ran.code, 2, "{}", ran.out);
            says(&ran.err, &format!("ann/colors 1.2.1 cannot be published:\n  after 1.2.0 the version must be {lowest} or higher, since:\n    "));
            says(&ran.err, why);
            assert_eq!(tags(&folder), "v1.2.0\n");
        }
    }
}

// @spec PUB-032
#[test]
fn below_one_the_second_number_counts() {
    let folder = Folder::new();
    publish(&folder, "ann/colors", "v0.3.1", &[("packages.lid", &package("0.3.1")), ("colors.lid", COLORS), ("numbers.lid", NUMBERS), ("palettes.lid", PALETTES)]);
    git(&folder.0, &["clone", "-q", "github/ann/colors", "own"]);
    git(&folder.0.join("own"), &["remote", "set-url", "origin", "https://github.com/ann/colors"]);
    own(&folder, "0.3.2", &format!("{COLORS}{MORE}"));
    sent(&folder);
    good(in_own(&folder, &["publish"]));
    own(&folder, "0.3.2", &COLORS.replace("on every shade", "on light shades"));
    sent(&folder);
    says(&in_own(&folder, &["publish"]).err, "after 0.3.1 the version must be 0.4.0 or higher, since:\n    rule readable");
}

// @spec PUB-049
#[test]
fn a_file_that_only_this_machine_has_is_missed() {
    let folder = author();
    own(&folder, "1.2.1", &COLORS.replace("from Numbers", "from Halves"));
    put(&folder, "own/halves.lid", &NUMBERS.replace("Numbers", "Halves"));
    put(&folder, "own/.gitignore", "halves.lid\n");
    sent(&folder);
    says(&in_own(&folder, &["publish"]).err, "there is no file halves.lid beside this one");
}

// @spec PUB-041
#[test]
fn what_is_not_online_is_not_published() {
    let folder = author();
    own(&folder, "1.2.1", COLORS);
    put(&folder, "own/notes.txt", "Not yet.");
    says(&in_own(&folder, &["publish"]).err, "ann/colors 1.2.1 cannot be published:\n  not committed: packages.lid, notes.txt\n    try: git add and git commit\n");
    let place = folder.0.join("own");
    git(&place, &["add", "-A"]);
    git(&place, &["commit", "-q", "-m", "Change it"]);
    says(&in_own(&folder, &["publish", "--now"]).err, " is not online yet\n    try: git push\n");
    git(&place, &["remote", "set-url", "origin", "https://github.com/ben/colors"]);
    says(&in_own(&folder, &["publish"]).err, "This repository is not known to be github.com/ann/colors, where ann/colors would be fetched from.\n");
}

// @spec PUB-042
#[test]
fn what_fails_its_tests_is_not_published() {
    let folder = author();
    own(&folder, "1.2.1", &COLORS.replace("shade(80) == Light", "shade(80) == Dark"));
    sent(&folder);
    let ran = in_own(&folder, &["publish"]);
    says(&ran.err, "ann/colors 1.2.1 cannot be published:\n  its tests do not pass: lidra test --all colors.lid\n");
    says(&ran.err, "colors.lid:20:1: test failed");
    own(&folder, "1.2.1", &COLORS.replace("test readable:", "test").replace("  keeps readable\n", ""));
    sent(&folder);
    says(&in_own(&folder, &["publish"]).err, "readable");
}

// @spec PUB-043, PUB-048
#[test]
fn a_package_file_must_fit_others() {
    let folder = author();
    put(&folder, "own/packages.lid", "packages for Colors\n  publishes \"ann/colors\" 1.2.1\n    module Palettes\n  js \"shout\" 1.0.0 from \"shout\"\n");
    sent(&folder);
    let ran = in_own(&folder, &["publish"]);
    says(&ran.err, "  no license says what others may do with it\n    try: a line under publishes: license \"MIT\"\n");
    says(&ran.err, &format!("  packages.lid does not say which Lidra it needs\n    try: needs lidra {}\n", env!("CARGO_PKG_VERSION")));
    says(&ran.err, "  shout comes from the folder shout, which others do not have\n");
}

// @spec PUB-044
#[cfg(unix)]
#[test]
fn files_that_others_must_not_or_cannot_have_are_named() {
    let folder = author();
    own(&folder, "1.2.1", COLORS);
    for (name, text) in [(".env", "A=1"), (".env.example", "A="), ("deploy/id.txt", "-----BEGIN OPENSSH PRIVATE KEY-----\nabc\n"), ("aux.txt", ""), ("Notes.txt", ""), ("notes.txt", ""), (".lidra/colors.passed", "")] {
        put(&folder, &format!("own/{name}"), text);
    }
    put(&folder, "own/key.txt", &format!("key = \"{}{}\"", "ghp_", "a1B2".repeat(9)));
    sent(&folder);
    let ran = in_own(&folder, &["publish"]);
    for line in [".env is a file that usually holds secrets, and everyone could read it", "deploy/id.txt holds a private key, and", "key.txt holds what looks like a key for GitHub, and", "Windows cannot hold a file called aux.txt", "Notes.txt and notes.txt are one name on macOS and Windows", ".lidra/colors.passed is Lidra's own note. Take it out with: git rm -r --cached .lidra\n    and write .lidra/ in .gitignore"] {
        says(&ran.err, &format!("\n  {line}"));
    }
    assert!(!ran.err.contains(".env.example"), "{}", ran.err);
    let other = author();
    own(&other, "1.2.1", COLORS);
    std::os::unix::fs::symlink("/etc/passwd", other.0.join("own/names.txt")).unwrap();
    sent(&other);
    says(&in_own(&other, &["publish"]).err, "ann/colors holds the link names.txt, and not every system has links");
}

// @spec PUB-031
#[test]
fn more_to_allow_is_a_break() {
    let folder = Folder::new();
    let file = |version: &str| format!("packages for Photos\n  publishes \"ann/colors\" {version}\n    license \"MIT\"\n  needs lidra 0.1\n  needs node 22.0\n");
    let code = |says: &str| format!("goal Photos \"Handle photos.\"\n\nmodule Photos for Photos\n\nimport basename from js \"node:path\" for Photos\n{says}\nexport fn name(path: Text) -> Text fails JSError {{ try basename(path) }}\n");
    publish(&folder, "ann/colors", "v1.0.0", &[("packages.lid", &file("1.0.0")), ("photos.lid", &code("  access none\n")), ("typings/node-path.js.types.lid", "typings for js \"node:path\"\n\nfn basename(path: Text) -> Text\n")]);
    git(&folder.0, &["clone", "-q", "github/ann/colors", "own"]);
    git(&folder.0.join("own"), &["remote", "set-url", "origin", "https://github.com/ann/colors"]);
    put(&folder, "own/packages.lid", &file("1.1.0"));
    put(&folder, "own/photos.lid", &code("  access Files\n"));
    sent(&folder);
    says(&in_own(&folder, &["publish"]).err, "after 1.0.0 the version must be 2.0.0 or higher, since:\n    a program must now allow it: access Files\n");
}

// @spec PUB-047
#[test]
fn a_version_is_withdrawn_with_the_next_one() {
    let folder = author();
    says(&in_own(&folder, &["publish", "--withdraw", "1.1.0", "It loses the last color."]).err, "ann/colors 1.1.0 was never published.\n");
    says(&good(in_own(&folder, &["publish", "--withdraw", "1.2.0", "It loses the last color."])), "Wrote in packages.lid that 1.2.0 is withdrawn.");
    let text = fs::read_to_string(folder.0.join("own/packages.lid")).unwrap();
    says(&text, "    withdrawn 1.2.0 \"It loses the last color.\"\n");
    put(&folder, "own/packages.lid", &text.replace("\"ann/colors\" 1.2.0", "\"ann/colors\" 1.2.1"));
    sent(&folder);
    good(in_own(&folder, &["publish", "--now"]));
    put(&folder, "paint.lid", &paint(WALL));
    put(&folder, "packages.lid", "packages for Paint\n  lidra \"ann/colors\" 1.2.0\n");
    says(&good(online(&folder, &["update"])), "ann/colors 1.2.0 was withdrawn: It loses the last color.\nlidra ann/colors 1.2.0, newest 1.2.1\n");
}

// @spec PUB-033
#[test]
fn an_update_shows_what_changed_rules_first() {
    let folder = shop_online();
    good(online(&folder, &["add", "lidra", "ann/colors"]));
    colors(&folder, "2.0.0", &format!("{}{MORE}", COLORS.replace("on every shade", "on light shades")));
    let lines = "  rule readable: \"Text can be read on every shade.\" is now \"Text can be read on light shades.\"\n  new: fn blend(a: Shade, b: Shade) -> Shade\n";
    assert_eq!(good(online(&folder, &["update"])), format!("lidra ann/colors 1.2.0, newest 2.0.0\n{lines}  try: lidra update lidra ann/colors\n"));
    says(&good(online(&folder, &["update", "lidra", "ann/colors"])), &format!("Updated ann/colors from 1.2.0 to 2.0.0.\n{lines}"));
}

// @spec PUB-015
#[test]
fn packages_are_found_on_github() {
    use std::io::{Read, Write};
    let folder = shop_online();
    publish(&folder, "ben/tools", "Units/v0.2.0", &[("Units/a.txt", "")]);
    let door = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let place = format!("http://{}", door.local_addr().unwrap());
    let served = std::thread::spawn(move || {
        let (mut guest, _) = door.accept().unwrap();
        let mut asked = [0; 4096];
        let count = guest.read(&mut asked).unwrap();
        let said = "{\"total_count\": 3, \"items\": [{\"full_name\": \"Ann/Colors\", \"description\": \"Colors that\\u001b[2J fit\"}, {\"full_name\": \"ben/tools\", \"description\": null}, {\"full_name\": \"cat/none\", \"description\": \"No version\"}]}";
        write!(guest, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{said}", said.len()).unwrap();
        String::from_utf8_lossy(&asked[..count]).into_owned()
    });
    let mut command = folder.command();
    command.args(["find", "color", "names"]).env("LIDRA_GITHUB", place).env("no_proxy", "127.0.0.1");
    command.env("GIT_CONFIG_COUNT", "1").env("GIT_CONFIG_KEY_0", format!("url.file://{}/github/.insteadOf", folder.0.display())).env("GIT_CONFIG_VALUE_0", "https://github.com/");
    let said = good(ran(&mut command));
    assert_eq!(said, "ann/colors 1.2.0\n  Colors that[2J fit\nben/tools/units 0.2.0\nSee what one offers: lidra add lidra name, then lidra guide lidra name\n");
    let asked = served.join().unwrap();
    says(&asked, "GET /search/repositories?q=topic%3");
    says(&asked, "lidra-package");
    says(&asked, "names");
}

// @spec PUB-046
#[test]
fn an_agent_is_not_offered_publishing() {
    let folder = Folder::new();
    folder.write("asked.txt", "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\",\"params\":{\"_meta\":{\"io.modelcontextprotocol/protocolVersion\":\"2026-07-28\",\"io.modelcontextprotocol/clientCapabilities\":{}}}}\n");
    let ran = ran(folder.command().arg("mcp").stdin(fs::File::open(folder.0.join("asked.txt")).unwrap()));
    says(&ran.out, "\"check\"");
    assert!(!ran.out.to_lowercase().contains("publish"), "{}", ran.out);
}
