//! Apps on phones, as far as a test without a phone can tell: docs/intent/phones.

mod common;
use common::*;

/// An app with state, a view that remembers, a field and slow work.
const LIST: &str = "type Job = Count
action add(more: Int) { total += more }
fn jobs(now: Try) -> List<Job> { if now.total == 1 { [Count] } else { [] } }
fn work(job: Job) -> Action { match job { Count => add(10) } }
view Front(now: Try) {
  Words(\"{now.total}\")
  Entry()
  Button(label: \"Add\", press: add(1))
}
view Entry() {
  state draft: Text = \"\"
  state opened: Bool = false
  action typed(words: Text) { draft = words }
  action open() { opened = true }
  Field(label: \"Note\", text: draft, change: Some(typed))
  Button(label: \"Open\", press: open())
  if opened { Words(\"It is open\") }
}
fn main(screen: system.Screen) { screen.run(Front, jobs, work) }
";

// @spec PHONE-030, PHONE-031, PHONE-036
#[test]
fn an_app_comes_back_as_it_was() {
    app_passes(&format!(
        "{LIST}test doing [Type(into: \"Note\", text: \"Mil\"), Press(\"Open\"), Press(\"Add\"), Press(\"Add\"), SetAside] shows [\"12\", \"Note: Mil\", \"Open\", \"It is open\", \"Add\"]
test doing [SetAside, Type(into: \"Note\", text: \"a\"), SetAside, SetAside, Press(\"Add\")] shows [\"11\", \"Note: a\", \"Open\", \"Add\"]
"
    ));
}

/// Words that were typed and that the program has not taken are in no state at all.
// @spec PHONE-030, PHONE-031
#[test]
fn words_that_only_the_field_has_come_back() {
    app_passes(
        "action keep(words: Text) { total = words.bytes.count }
view Front(_: Try) { Field(label: \"Note\", text: \"\", done: Some(keep)) }
fn main(screen: system.Screen) { screen.run(Front) }
test doing [Type(into: \"Note\", text: \"Milk\"), SetAside] shows [\"Note: Milk\"]
",
    );
}

/// Numbers, times and texts are the same afterwards, to the last digit.
// @spec PHONE-030, PHONE-031
#[test]
fn every_kind_of_data_comes_back() {
    app_passes(
        "type Kept { far: Float, near: Decimal, big: Int, when: Time, what: Bytes, some: Option<Text>, named: Map<Text, List<Int>> }
fn odd() -> Kept { Kept(far: Float(0) / Float(0), near: 0.1, big: 9007199254740993, when: Time.from_unix(5), what: \"a\\\"é\".bytes, some: None, named: [\"a b\": [1, 2]]) }
view Front(_: Try) { Inner() }
view Inner() {
  state kept: Kept = odd()
  state asked: Int = 0
  action ask() { asked += 1 }
  Button(label: \"Ask\", press: ask())
  Words(\"{asked} {kept.far} {kept.near} {kept.big} {kept.when.unix_seconds()} {kept.what.count} {kept.named.count}\")
  if kept.some is None and kept.named == odd().named { Words(\"same\") }
}
fn main(screen: system.Screen) { screen.run(Front) }
test doing [Press(\"Ask\"), SetAside] shows [\"Ask\", \"1 NaN 0.1 9007199254740993 5 4 1\", \"same\"]
",
    );
}

fn holds_words(all: &str, words: &str) {
    assert!(all.contains(words), "no \"{words}\" in:\n{all}");
}

const PLAIN: &str = "app Try on phone \"Try something.\"
  state total: Int = 0

view Front(now: Try) { Words(\"{now.total}\") }

";

/// What the tool says of the app, with everything that a build needs left out of reach.
fn told(code: &str, packages: &str, args: &[&str]) -> Ran {
    let folder = Folder::with("try.lid", code);
    if !packages.is_empty() {
        folder.write("project.lid", packages);
    }
    ran(folder.command().args(args).env_remove("ANDROID_HOME").env_remove("ANDROID_SDK_ROOT").env("HOME", &folder.0).env("LIDRA_ANDROID_KEY", folder.0.join("key.jks")))
}

// @spec PHONE-007, PHONE-008
#[test]
fn the_check_says_what_keeps_an_app_off_a_phone() {
    let of = |main: &str| told(&format!("{PLAIN}{main}"), "", &["check", "try.lid"]);
    let fine = of("fn main(screen: system.Screen) { screen.run(Front) }\n");
    holds_words(&fine.out, "page: no, it does not list page (try.lid:1).");
    holds_words(&fine.out, "phone: yes.");
    let barred = of("fn run(screen: system.Screen, programs: system.Programs) fails ProgramError {\n  const it = try programs.run(\"ls\")\n  if it.code == 0 { screen.run(Front) }\n}\n\nfn main(screen: system.Screen, programs: system.Programs) exits 1 {\n  match run(screen, programs) {\n    ProgramError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    assert_eq!(barred.code, 1, "{}", barred.out);
    holds_words(&barred.err, "try.lid:11:32: an app on a phone cannot start other programs");
}

// @spec PHONE-008
#[test]
fn a_javascript_library_keeps_an_app_off_a_phone() {
    let folder = Folder::with("loud.js", "export const loud = (text) => text.toUpperCase();\n");
    std::fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/loud.js.js.types.lid", "typings for js \"./loud.js\"\n\nfn loud(text: Text) -> Text\n");
    folder.write("project.lid", "project Try\n  needs node 22.0\n");
    let of = |access: &str, main: &str| {
        let import = format!("Int = 0\n\nimport loud from js \"./loud.js\"\n{access}");
        folder.write("try.lid", format!("{}{main}", PLAIN.replace("Int = 0\n", &import)));
        ran(folder.command().args(["check", "try.lid"]))
    };
    let calls = "fn run(screen: system.Screen) fails JSError {\n  if try loud(\"it\") == \"IT\" { screen.run(Front) }\n}\n\nfn main(screen: system.Screen) exits 1 {\n  match run(screen) {\n    JSError as problem => system.exit(1, saying: problem.message)\n  }\n}\n";
    for access in ["", "  access Browser\n"] {
        let barred = of(access, calls);
        assert_eq!(barred.code, 1, "{}", barred.out);
        holds_words(&barred.err, "./loud.js is a JavaScript library, and an app on a phone has nothing to run it");
        holds_words(&barred.err, "try.lid:4:");
    }
}

// @spec PHONE-046
#[test]
fn an_icon_that_does_not_fit_is_refused() {
    let folder = Folder::with("try.lid", format!("{PLAIN}{RUNS}"));
    folder.write("project.lid", "project Try\n\napp \"com.example.try\" 1.0.0\n  icon \"it.png\"\n");
    let built = || ran(folder.command().args(["build", "try.lid", "--android"]).env_remove("ANDROID_HOME").env_remove("ANDROID_SDK_ROOT").env("HOME", &folder.0)).err;
    let picture = |wide: u32, high: u32| [&b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR"[..], &wide.to_be_bytes(), &high.to_be_bytes()].concat();
    holds_words(&built(), "Lidra could not read the app's icon");
    folder.write("it.png", "not a picture");
    holds_words(&built(), "it.png is not a PNG picture.");
    folder.write("it.png", picture(512, 512));
    holds_words(&built(), "square and at least 1024 points wide, and it.png is 512 by 512.");
    folder.write("it.png", picture(2048, 1024));
    holds_words(&built(), "it.png is 2048 by 1024.");
    folder.write("it.png", picture(1024, 1024));
    holds_words(&built(), "What builds an app for Android is not on this machine.");
}

// @spec PHONE-034
#[test]
fn what_a_phone_would_lose_is_named() {
    let code = PLAIN.replace("Int = 0\n", "Int = 0\n  state odd: Option<Option<Int>> = None\n").replace("Words(\"{now.total}\")", "if now.odd is None { Words(\"{now.total}\") }");
    let found = told(&format!("{code}fn main(screen: system.Screen) {{ screen.run(Front) }}\n"), "", &["check", "try.lid"]);
    assert_eq!(found.code, 0, "{}", found.err);
    holds_words(&found.err, "try.lid:3:9: warning: when a phone ends this app, all that the app remembers is lost");
    holds_words(&found.err, "Option<Option<Int>> would not read back as it was");
}

const RUNS: &str = "fn main(screen: system.Screen) { screen.run(Front) }\n";

// @spec PHONE-006, PHONE-011
#[test]
fn what_a_build_lacks_is_said() {
    let code = format!("{PLAIN}{RUNS}");
    let packages = "project Try\n\napp \"com.example.mine\" 1.0.0\n";
    let found = told(&code, "", &["build", "try.lid", "--android"]);
    assert_eq!(found.code, 2, "{}", found.out);
    holds_words(&found.err, "An app that is handed out needs an identity of its own");
    holds_words(&found.err, "app \"com.example.try\" 1.0.0");
    let found = told(&code, packages, &["build", "try.lid", "--android"]);
    assert_eq!(found.code, 2, "{}", found.out);
    holds_words(&found.err, "What builds an app for Android is not on this machine.");
    holds_words(&found.err, "install Android Studio from developer.android.com/studio");
    let elsewhere = told(&code.replace("on phone", "on page"), packages, &["build", "try.lid", "--android"]);
    assert_eq!(elsewhere.code, 1, "{}", elsewhere.out);
    holds_words(&elsewhere.err, "this app does not say that it runs on a phone");
}

// @spec PHONE-010
#[test]
fn the_line_of_the_app_is_checked() {
    let of = |lines: &str| told(&format!("{PLAIN}{RUNS}"), &format!("project Try\n\n{lines}"), &["check", "try.lid"]);
    let fine = of("app \"com.example.try\" 1.0.0\n  name \"Try it\"\n");
    assert_eq!(fine.code, 0, "{}", fine.err);
    holds_words(&of("app \"try\" 1.0.0\n").err, "project.lid:3:5: an app's identity is two or more words of small letters and digits with a dot between them");
    holds_words(&of("app \"com.example.try\" 1.0\n").err, "project.lid:3:23: ");
    holds_words(&of("app \"com.example.try\" 1.0.0\n  icon \"it.jpg\"\n").err, "project.lid:4:8: an app's icon is a PNG picture");
    holds_words(&of("app \"com.example.try\" 1.0.0\napp \"com.example.two\" 1.0.0\n").err, "project.lid:4:1: there is already a line for the app");
    holds_words(&of("name \"Try it\"\n").err, "project.lid:3:1: name stands under the line of the app");
}

/// A phone that is plugged in or an emulator, driven as its owner would.
struct Held {
    adb: std::path::PathBuf,
    app: &'static str,
}

impl Held {
    fn does(&self, words: &str) -> String {
        let done = std::process::Command::new(&self.adb).args(["shell", words]).output().unwrap();
        String::from_utf8_lossy(&done.stdout).into_owned()
    }

    /// Every text on the screen, with the middle of its view.
    fn shows(&self) -> Vec<(String, i32, i32)> {
        let all = self.does("uiautomator dump /sdcard/shown.xml > /dev/null; cat /sdcard/shown.xml");
        let value = |node: &str, name: &str| node.split_once(&format!(" {name}=\"")).and_then(|(_, rest)| rest.split_once('"')).map(|(value, _)| value.to_string());
        let nodes = all.split('<').filter(|node| node.starts_with("node ") && node.contains(&format!("package=\"{}\"", self.app)));
        nodes.filter_map(|node| {
            let sides: Vec<i32> = value(node, "bounds")?.split(|letter: char| !letter.is_ascii_digit()).filter_map(|side| side.parse().ok()).collect();
            Some((value(node, "text")?, (sides[0] + sides[2]) / 2, (sides[1] + sides[3]) / 2))
        }).filter(|(text, ..)| !text.is_empty()).collect()
    }

    /// Waits until every one of these is on the screen.
    fn waits_for(&self, texts: &[&str]) {
        let begun = std::time::Instant::now();
        loop {
            let shown = self.shows();
            if texts.iter().all(|text| shown.iter().any(|(other, ..)| other == text)) {
                return;
            }
            assert!(begun.elapsed().as_secs() < 90, "{texts:?} did not come. The phone shows {shown:?}");
        }
    }

    fn presses(&self, text: &str) {
        self.waits_for(&[text]);
        let shown = self.shows();
        let (_, x, y) = shown.iter().find(|(other, ..)| other == text).unwrap();
        self.does(&format!("input tap {x} {y}"));
    }
}

/// Runs only where `LIDRA_PHONE` is set, `ANDROID_HOME` names Android's SDK, and one phone
/// or emulator is ready.
// @spec PHONE-045, PHONE-002, PHONE-004, PHONE-030, PHONE-031, PHONE-032, NATIVE-010
#[test]
fn an_app_on_a_real_phone() {
    if std::env::var_os("LIDRA_PHONE").is_none() {
        return;
    }
    let adb = std::path::Path::new(&std::env::var_os("ANDROID_HOME").unwrap()).join("platform-tools").join("adb");
    let phone = Held { adb, app: "lidra.trial.keeper" };
    let folder = Folder::with("keeper.lid", KEEPER);
    let mut tool = folder.command().args(["run", "keeper.lid", "--on", "phone"]).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped()).spawn().unwrap();
    // The first app on a computer waits for Android's controls to be made ready.
    let said = std::io::BufRead::lines(std::io::BufReader::new(tool.stderr.take().unwrap())).map_while(Result::ok);
    let said: Vec<String> = said.take_while(|line| !line.starts_with("Opened Keeper on ")).collect();
    assert!(said.iter().all(|line| line.starts_with("Preparing")), "{said:?}");
    phone.waits_for(&["Keeper", "Added 0", "Add"]);
    phone.presses("Add");
    phone.waits_for(&["Added 1"]);
    phone.presses("Open");
    phone.presses("Note");
    phone.does("input text half-typed");
    phone.waits_for(&["It is open", "half-typed"]);
    phone.does(&format!("am start -a android.intent.action.VIEW -d keeper:tasks/3 {app}", app = phone.app));
    phone.waits_for(&["Read tasks/3", "It is open", "half-typed"]);
    // The phone ends an app that is out of sight when it needs room.
    let app = phone.app;
    phone.does(&format!("input keyevent 3; sleep 3; am kill {app}; sleep 1; am start -n {app}/lidra.Main"));
    phone.waits_for(&["Added 1", "It is open", "half-typed"]);
    // The person ends it.
    phone.does(&format!("am force-stop {app}; am start -n {app}/lidra.Main"));
    phone.waits_for(&["Added 0", "Add"]);
    phone.does(&format!("am force-stop {app}; am start -a android.intent.action.VIEW -d keeper://notes/9 {app}"));
    phone.waits_for(&["Read notes/9", "Added 0"]);
    phone.does(&format!("am force-stop {app}; pm uninstall {app}"));
    let printed = std::io::read_to_string(tool.stdout.take().unwrap()).unwrap();
    tool.wait().unwrap();
    assert_eq!(printed, "ready\n");
}

const KEEPER: &str = "app Keeper on phone \"Comes back as it was.\"
  state total: Int = 0
  state read: Text = \"nothing\"

action add() { total += 1 }
action visited(address: Text) { read = address }

view Front(now: Keeper) {
  Page(title: \"Keeper\") {
    Words(\"Read {now.read}\")
    Words(\"Added {now.total}\")
    Button(label: \"Add\", press: add())
    Entry()
  }
}

view Entry() {
  state opened: Bool = false
  state draft: Text = \"\"
  action open() { opened = true }
  action typed(words: Text) { draft = words }
  Button(label: \"Open\", press: open())
  if opened { Words(\"It is open\") }
  Field(label: \"Note\", text: draft, change: Some(typed))
}

fn main(screen: system.Screen, terminal: system.Terminal) {
  terminal.print(\"ready\")
  screen.run(Front, opened: visited)
}
";
