//! A system's own controls: docs/intent/native. GTK shows on Linux what the shared part
//! does for every system. These need the packages xvfb, xdotool, imagemagick,
//! libgtk-4-1, at-spi2-core and gir1.2-atspi-2.0, and read what a screen reader would.
#![cfg(target_os = "linux")]

mod common;
use common::*;
use std::process::Command;

const MANY: &str = include_str!("native/many.lid");

fn built(code: &str) -> Folder {
    let folder = Folder::with("try.lid", code);
    let built = folder.lidra(&["build", "try.lid"]);
    assert_eq!(built.code, 0, "{}{}", built.out, built.err);
    folder
}

/// Runs the app on a display that nobody sees. The script is Python, with `see()` for what
/// is on the screen, `click(name)`, `type(words)`, `key(name)` and `color(x, y)`.
fn seen(folder: &Folder, script: &str) -> Ran {
    folder.write("person.py", include_str!("native/person.py").replace("# SCRIPT", script));
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _alone = ONE.lock().unwrap_or_else(|other| other.into_inner());
    // A screen reader gives places without the room that a look adds around words.
    // GTK's own Python, where the first one on the path may be another.
    let start = "for one in /usr/bin/python3 /usr/bin/python3.[0-9]*; do $one -c 'import gi' 2>/dev/null && exec dbus-run-session $one person.py > told.txt 2>&1; done; echo 'no Python with gi' > told.txt";
    let mut ran = ran(Command::new("xvfb-run")
        .args(["-a", "-s", "-screen 0 1000x900x24", "sh", "-c", start])
        .current_dir(&folder.0)
        .env("LC_ALL", "C.UTF-8")
        .env("GSK_RENDERER", "cairo")
        .env_remove("LIDRA_ON"));
    let read = |name: &str| std::fs::read_to_string(folder.0.join(name)).unwrap_or_default();
    (ran.out, ran.err) = (read("said.txt"), read("told.txt"));
    ran
}

// @spec NATIVE-001, NATIVE-003, NATIVE-006, NATIVE-020
#[test]
fn each_element_is_a_control_of_the_system() {
    let ran = seen(&built(MANY), "for one in see(): print(one.role, one.name)");
    let wanted = "\
push button Back
label Many
label said nothing
label Read this & that
check box Light
push button Refuse
push button More
slider Size
progress bar Done
text Note
push button Card
label On a card
push button Pick
label Not picked
label middle
label badge
image Chart
push button Pop
push button Ask
push button Filled
{rows}label bar
";
    let rows: String = (1..=20).map(|at| format!("label row {at}\n")).collect();
    assert_eq!(ran.out, wanted.replace("{rows}", &rows), "{}", ran.err);
}

// @spec NATIVE-003, LAYER-012, PLACE-022, PLACE-030, DRAW-034
#[test]
fn what_the_person_does_reaches_the_program() {
    let ran = seen(
        &built(MANY),
        "
def says(what):
    what()
    wait(lambda: said() != says.last)
    says.last = said()
    print(says.last)
says.last = said()
says(lambda: at('Read this & that', 88))
says(lambda: click('Card'))
says(lambda: at('Chart', 20))
says(lambda: at('Chart', 100))
click('More'); says(lambda: click('Second')); print(find('First'))
click('Note'); type('Milk'); says(lambda: key('Return'))
click('Light'); wait(lambda: find('Picked')); print(find('Light').on)
click('Refuse'); wait(lambda: find('This is not allowed: never.')); print('refused')
click('Pop'); wait(lambda: find('popped')); at('Size', 5); wait(lambda: not find('popped')); print('popup left')
click('Ask'); wait(lambda: find('Yes')); says(lambda: click('Yes')); key('Escape'); wait(lambda: not find('Yes')); print('sheet left')
says(lambda: click('Back'))",
    );
    assert_eq!(ran.out, "said link\nsaid card\nsaid one\nsaid two\nsaid second\nNone\nsaid entered Milk\nTrue\nrefused\npopup left\nsaid yes\nsheet left\nsaid back\n", "{}", ran.err);
}

// @spec PICK-002, PICK-005, NATIVE-048
#[test]
fn tabs_choices_days_and_secrets_are_the_systems_own() {
    let folder = Folder::with("try.lid", &include_str!("pickers/task.lid").replace("on page, terminal, window", "on phone").replace("Task ", "Try ").replace("Task)", "Try)"));
    folder.write("red.png", include_bytes!("page/red.png"));
    let built = folder.lidra(&["build", "try.lid"]);
    assert_eq!(built.code, 0, "{}{}", built.out, built.err);
    let ran = seen(
        &folder,
        r#"
def show():
    for one in see():
        if one.role not in ['label', 'toggle button']: print(one.role, one.name, one.on)
show()
bar, choice = find('Tasks'), find('Repeat')
print(bar.y + bar.h > 790, bar.x < 40, choice.y < 100, bar.h > 40)
def words(node):
    if node.get_role_name() == 'label': return node.get_extents(Atspi.CoordType.WINDOW)
    return next(filter(None, (words(node.get_child_at_index(at)) for at in range(node.get_child_count()))), None)
inside = words(bar.node)
# Places leave out a button's own edge, which is a few points.
print('in the middle', abs(inside.y + inside.height // 2 - bar.y - bar.h // 2) < 9)
click('Repeat'); wait(lambda: find('Daily')); key('Down'); key('Return')
wait(lambda: held('Repeat') == 'Daily'); print(held('Repeat'))
click('Due'); wait(lambda: find('15'))
# A box that lies over the window counts from its own shadow.
day = find('15'); press(day.x + day.w // 2, day.y + 40)
wait(lambda: '-15' in held('Due')); print(held('Due')[-3:])
click('Account'); wait(lambda: find('Password')); show()
click('Password'); type('open sesame'); key('Return')
wait(lambda: find('open sesame')); print('secret:' + held('Password'))
click('Settings'); wait(lambda: find('Nothing to set')); print(find('Settings').on, find('Account').on)
own = find('Account'); print(color(own.x + own.w // 2, own.y + 16))
"#,
    );
    assert_eq!(
        ran.out,
        "\
combo box Repeat False
push button Due False
page tab Tasks True
page tab Settings False
page tab Account False
True True True True
in the middle True
Daily
-15
text Password False
text Mail False
page tab Tasks False
page tab Settings False
page tab Account True
secret:
True False
#b3241e
",
        "{}",
        ran.err
    );
}

// @spec NATIVE-005, NATIVE-010, NATIVE-011, LOOK-013, PLACE-001, PLACE-010
#[test]
fn the_shared_part_places_and_paints() {
    let ran = seen(
        &built(MANY),
        "
said_at, badge, bar, card, pick = find('said nothing'), find('badge'), find('bar'), find('Card'), find('Pick')
print(color(said_at.x + 3, said_at.y + 30), color(badge.x + 2, badge.y + 2), bar.y - 16 + bar.h, pick.y == card.y, pick.x - card.x)
print(said_at.w, badge.x - 4 + badge.w)
resize(700, 800)
wait(lambda: find('bar').w > 600)
print(find('Pick').x - find('Card').x, find('badge').x - 4 + find('badge').w, find('bar').w)",
    );
    assert_eq!(ran.out, "#224466 #e01b24 800 True 183\n358 374\n338 684 700\n", "{}", ran.err);
}

// @spec NATIVE-049
#[test]
fn keys_of_one_letter_stand_in_columns() {
    let code = include_str!("../examples/calculator_screen.lid").replace("app CalculatorScreen for CalculatorScreen\n", "app CalculatorScreen for CalculatorScreen on native window\n").replace("CalculatorScreen", "Try");
    let ran = seen(&built(&code), "
wait(lambda: find('7'))
print({find(name).w for name in '789456123.=0'})
print([len({find(name).x for name in names}) for names in ('7410', '852.', '963=')])");
    assert_eq!(ran.out, "{56}\n[1, 1, 1]\n", "{}", ran.err);
}

const SLOW: &str = "goal Try \"Keep what is typed.\"

app Try for Try on phone
  state note: Text = \"\"
  state sum: Int = 0

action typed(words: Text) {
  for at in 1 to 60000000 { sum = sum + at }
  note = words
}

view Front(it: Try) {
  Page(title: \"Slow\") {
    Field(label: \"Note\", text: it.note, change: Some(typed))
    Words(\"kept {it.note}\")
  }
}

fn main(screen: Screen) { screen.run(Front) }
";

// @spec PHONE-043
#[test]
fn a_tile_has_room_for_a_finger_and_shows_that_it_is_selected() {
    let bare = "look: [Pad(Exactly(0))]";
    let code = SLOW.replace("    Words(\"kept", &format!("    Row {{ Tile(label: \"Tiny\", press: typed(\"\"), {bare}) {{ Words(\"a\") }} }}\n    Tile(label: \"Picked\", press: typed(\"\"), selected: Some(true)) {{ Words(\"b\") }}\n    Tile(label: \"Other\", press: typed(\"\"), selected: Some(false)) {{ Words(\"c\") }}\n    Words(\"kept"));
    let ran = seen(&built(&code), "
tiny, picked, other = find('Tiny'), find('Picked'), find('Other')
print(tiny.w, tiny.h, [color(one.x + 30, one.y - 1) for one in (picked, other)])");
    assert_eq!(ran.out, "48 48 ['#3584e4', '#cdc7c2']\n", "{}", ran.err);
}

// @spec PHONE-044
#[test]
fn a_hint_belongs_to_the_control_in_it() {
    let code = SLOW.replace("    Words(\"kept", "    Hint(\"Keeps the note\") { Button(label: \"Keep\", press: typed(\"kept\")) }\n    Button(label: \"Other\", press: typed(\"\"))\n    Words(\"kept");
    let ran = seen(&built(&code), "for name in ('Keep', 'Other'): print(name, find(name).node.get_description())");
    assert_eq!(ran.out, "Keep Keeps the note\nOther \n", "{}", ran.err);
}

// @spec NATIVE-004, PAGE-013
#[test]
fn letters_typed_while_the_program_is_busy_stay() {
    let ran = seen(&built(SLOW), "click('Note'); type('Milk and eggs'); wait(lambda: find('kept Milk and eggs'), 40); type('!'); print(wait(lambda: find('kept Milk and eggs!'), 40))");
    assert_eq!(ran.out, "True\n", "{}", ran.err);
}

// @spec PHONE-001, NATIVE-030, NATIVE-031
#[test]
fn the_check_says_what_a_phone_lacks() {
    let folder = Folder::with("try.lid", SLOW);
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}", checked.err);
    folder.write("try.lid", SLOW.replace("Words(\"kept {it.note}\")", "Picker(label: \"Hand over\", given: fn(files) { typed(\"{files.count}\") })"));
    let refused = folder.lidra(&["check", "try.lid"]);
    assert_eq!(refused.code, 1);
    assert!(refused.err.contains("try.lid:15:5: Picker cannot be shown on phone, which this app says it runs on"), "{}", refused.err);
}

// @spec PAGE-004
#[test]
fn a_bug_that_ends_the_program_is_shown_until_the_app_is_closed() {
    let folder = built(&SLOW.replace("Words(\"kept {it.note}\")", "Words(broken(\"x\"))").replace("view Front", "fn broken(n: Text) -> Text {\n  if not n.is_empty() { bug \"one is bad\" }\n  \"fine\"\n}\n\nview Front"));
    let ran = seen(&folder, "wait(lambda: any('one is bad' in one.name for one in see())); print('shown', app.poll()); close(); print(app.wait())");
    assert_eq!(ran.out, "shown None\n1\n", "{}", ran.err);
}

const DESK: &str = include_str!("native/desk.lid");

// @spec NATIVE-041, NATIVE-044, NATIVE-045
#[test]
fn an_app_on_a_computer_has_the_systems_controls_in_a_window_of_its_own_size() {
    let folder = built(DESK);
    let script = |wanted: &str| {
        format!(
            "
count = lambda many: wait(lambda: find('count %d' % many))
wait(lambda: find('count 0'))
print(tool_out('getwindowname', window()), tool_out('getwindowgeometry', '--shell', window()).split()[3:5] == {wanted})
print(find('Notes').y < find('count 0').y < find('Note').y, find('Notes').on)
key('ctrl+n'); count(1); key('F5'); count(2)
click('Note'); type('kk'); wait(lambda: find('kept kk')); print(find('count 2').name)
key('ctrl+n'); count(3); click('Counts'); wait(lambda: not find('Note')); key('k'); count(4)
resize(640, 480); wait(lambda: tool_out('getwindowgeometry', '--shell', window()).split()[3] == 'WIDTH=640'); time.sleep(0.5)
close(); print(app.wait())"
        )
    };
    for wanted in ["['WIDTH=1000', 'HEIGHT=700']", "['WIDTH=640', 'HEIGHT=480']"] {
        let ran = seen(&folder, &script(wanted));
        assert_eq!(ran.out, "Desk True\nTrue True\ncount 2\n0\n", "{}", ran.err);
    }
}

// @spec NATIVE-030, NATIVE-031, NATIVE-040
#[test]
fn an_app_lists_a_native_window() {
    let folder = Folder::with("try.lid", DESK);
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}", checked.err);
    assert!(checked.out.contains("native window yes."), "{}", checked.out);
    folder.write("try.lid", DESK.replace("native window", "native"));
    assert!(folder.lidra(&["check", "try.lid"]).err.contains("there is no layer called native. An app runs on page, terminal, window, phone or native window"));
    folder.write("try.lid", DESK.replace("      Words(", "      Picker(label: \"Hand over\", given: fn(files) { typed(\"{files.count}\") })\n      Words("));
    let refused = folder.lidra(&["check", "try.lid"]);
    assert!(refused.err.contains("Picker cannot be shown on native window, which this app says it runs on"), "{}", refused.err);
    folder.write("try.lid", DESK.replace("native window, ", ""));
    let run = folder.lidra(&["run", "try.lid", "--on", "native", "window"]);
    assert_eq!((run.code, run.err.contains("This program does not run on native window. It runs on page.\n  try: in the app line of the program, write on page, native window\n")), (2, true), "{}", run.err);
}
