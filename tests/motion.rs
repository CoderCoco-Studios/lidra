//! Motion, with nothing drawn: docs/intent/motion.

mod common;
use common::*;

const BOARD: &str = "action moved(name: Text, let_go: Drop) {
  if name == \"a\" and let_go.onto == Some(\"Bin\") { total = 1 }
  if let_go.across == 5 and let_go.down == -2.5 and let_go.speed_across == 0 and let_go.speed_down == 0 { total += 2 }
}
view Front(app_now: Try) {
  Drag(label: \"Card\", along: Both, drop: fn(let_go) { moved(name: \"a\", let_go) }, look: [Moves(Spring(bounce: 0.3)), Dragged([Scale(1.05)])]) {
    Words(\"on it\")
  }
  Landing(\"Bin\") { Words(\"drop here\") }
  Words(\"{app_now.total}\", look: [Entering([Fade(0)]), Moves(Timed(over: 1.seconds, curve: EaseOut))])
  if app_now.total == 0 { Words(\"nothing yet\", look: [Leaving([Fade(0), Shift(across: 24, down: 0)])]) }
}
fn main(screen: system.Screen) { screen.run(Front) }
";

// @spec MOVE-002, MOVE-003, MOVE-005, MOVE-006, LOOK-016
#[test]
fn a_test_lets_go_of_a_drag() {
    app_passes(&format!(
        "{BOARD}test Front(Try()).read() == [\"Card\", \"on it\", \"Bin\", \"drop here\", \"0\", \"nothing yet\"]
test doing [LetGo(label: \"Card\", across: 5, down: -2.5, onto: None)] shows [\"2\"]
test doing [LetGo(label: \"Card\", across: 5, down: -2.5, onto: Some(\"Bin\"))] shows [\"3\"]
test {{
  const screen = system.Screen.mock(steps: [LetGo(label: \"Card\", across: 0, down: 0, onto: Some(\"Bin\"))])
  screen.run(Front)
  screen.read() == [\"Card\", \"on it\", \"Bin\", \"drop here\", \"1\"]
}}
"
    ));
}

// @spec MOVE-006
#[test]
fn a_drag_and_its_landing_must_be_there() {
    let of = |step: &str| app_problems(&format!("{BOARD}test doing [{step}] shows [\"1\"]\n"));
    let found = of("LetGo(label: \"Cart\", across: 0, down: 0, onto: None)");
    assert!(found.contains("nothing here called Cart can be dragged"), "{found}");
    let found = of("LetGo(label: \"Card\", across: 0, down: 0, onto: Some(\"Bun\"))");
    assert!(found.contains("there is no landing here called Bun"), "{found}");
}

// @spec MOVE-007
#[test]
fn motion_does_not_stand_inside_itself() {
    let of = |look: &str| problems(&format!("const odd = {look}"));
    has(&of("[Entering([Fade(0), Entering([Fade(1)])])]"), "3: Entering stands inside itself here");
    has(&of("[Leaving([Dark([Leaving([Fade(1)])])])]"), "3: Leaving stands inside itself here");
    has(&of("[Dragged([Dragged([Fade(1)])])]"), "3: Dragged stands inside itself here");
    passes("const fine = [Entering([Fade(0)]), Leaving([Fade(0)]), Calm([Entering([Fade(1)])])]\ntest fine.count == 3");
}

// @spec MOVE-004
#[test]
fn nothing_tells_when_a_movement_ends() {
    let found = app_problems("action flip() { total += 1 }\nconst odd = [Moves(Still, done: flip())]\n");
    assert!(found.contains("Moves"), "{found}");
}

// @spec MOVE-046, LAYER-021
#[test]
fn growing_from_another_is_finish() {
    let folder = Folder::with(
        "try.lid",
        format!("{APP}view Front(app_now: Try) {{ Words(\"{{app_now.total}}\", look: [Same(\"number\")]) }}\nfn main(screen: system.Screen) {{ screen.run(Front) }}\ntest Front(Try()).read() == [\"0\"]\n"),
    );
    let ran = folder.lidra(&["check", "try.lid"]);
    assert!(ran.out.contains("page yes. terminal yes. window yes. phone yes. native window yes.\nFinish dropped on terminal: Same (try.lid:"), "{}{}", ran.out, ran.err);
}

const TIED: &str = "view Front(app_now: Try) {
  Page(title: \"Stories\") {
    Words(\"{app_now.total}\", look: [Tied(to: \"Stories\", from: 0, end: 160, look: [Letter(Medium), Fade(0.5)]), Tied(to: \"List\", from: 0, end: 20, look: [Shade(Soft)])])
    Scroll(label: Some(\"List\")) { Words(\"in it\", look: [Stages(stages: [Stage(look: [Scale(1.2)], how: Still), Stage(look: [], how: Spring(0.3))], again: Forever)]) }
  }
}
fn main(screen: system.Screen) { screen.run(Front) }
";

// @spec LONG-001, LONG-008
#[test]
fn longer_motion_changes_nothing_that_is_read() {
    let folder = Folder::with("try.lid", format!("{APP}{TIED}test Front(Try()).read() == [\"Stories\", \"0\", \"List\", \"in it\"]\ntest doing [] shows [\"in it\"]\n"));
    let ran = folder.lidra(&["test", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    let ran = folder.lidra(&["check", "try.lid"]);
    for name in ["Tied (try.lid:", "Stages (try.lid:"] {
        assert!(ran.out.contains("page yes. terminal yes. window yes. phone yes. native window yes.\nFinish dropped on terminal:") && ran.out.contains(name), "{}{}", ran.out, ran.err);
    }
}

// @spec LONG-003
#[test]
fn what_a_look_is_tied_to_must_be_shown() {
    let found = app_problems(&format!("{}test doing [] shows [\"in it\"]\n", TIED.replace("Some(\"List\")", "Some(\"Lists\")")));
    assert!(found.contains("a look is Tied to List, and no Scroll, Drag or Page shown is called that"), "{found}");
}

// @spec LONG-007
#[test]
fn a_look_on_the_way_holds_only_what_has_a_half_way() {
    let of = |look: &str| problems(&format!("const odd = {look}"));
    has(&of("[Tied(to: \"a\", from: 0, end: 9, look: [Fade(0), Hidden])]"), "3: Tied goes from one look to another bit by bit, and Hidden has no half way");
    has(&of("[Tied(to: \"a\", from: 0, end: 9, look: [Like([Dark([Fade(0)])])])]"), "3: Tied goes from one look to another bit by bit, and Dark has no half way");
    has(&of("[Stages(stages: [Stage(look: [Moves(Still)], how: Still)], again: Times(2))]"), "3: Stages goes from one look to another bit by bit, and Moves has no half way");
    has(&of("[Fill(Paper), Inked(Ink), Tied(to: \"a\", from: 0, end: 9, look: [Fill(Ink)])]"), "3: words in this look cannot be read well while Tied, in light: 0x17181A on 0x17181A is 1 to 1, and they need 4.5");
}
