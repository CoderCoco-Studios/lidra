//! Drawings, with nothing drawn: docs/intent/drawing.

mod common;
use common::*;

const CHART: &str = "action pick(day: Int) { total = day }
const bar = [Fill(Accent), Moves(Spring(bounce: 0))]
fn bars(rain: List<Decimal>, room: Size) -> List<Shape> {
  var drawn: List<Shape> = []
  const count = rain.count\n  if count == 0 { return [] }
  const slot = room.wide / count
  for at, day in rain {
    const box = Box(left: slot * at, top: room.tall - day, wide: slot, tall: day)
    drawn = drawn.add(Spot(label: \"Day {at}: {day}\", press: pick(at), shapes: [Painted(look: bar, shapes: [box])]))
  }
  drawn
}
view Front(app_now: Try) {
  Drawing(label: \"Rain\", draw: fn(room) { bars(rain: [3, 5.5], room) })
  Words(\"picked {app_now.total}\")
}
fn main(screen: system.Screen) { screen.run(Front) }
";

// @spec DRAW-001, DRAW-002, DRAW-005, DRAW-006
#[test]
fn a_drawing_is_read_and_pressed() {
    app_passes(&format!(
        "{CHART}const small = Size(wide: 10, tall: 10)
const all = [
  Box(left: 0, top: 0, wide: 1, tall: 1),
  Oval(left: 0, top: 0, wide: 1, tall: 1),
  Line(from: Point(across: 0, down: 0), end: Point(across: 1, down: 1)),
  Path(from: Point(across: 0, down: 0), legs: [Straight(Point(across: 1, down: 1)), Curve(by: Point(across: 1, down: 1), then: Point(across: 1, down: 2), end: Point(across: 3, down: 2))], closed: true),
  Letters(words: \"a\", place: Point(across: 0, down: 0), anchor: Middle),
  Image(from: At(\"a\"), left: 0, top: 0, wide: 1, tall: 1),
]
test all.count == 6
test bars(rain: [1, 2], room: small).count == 2
test bars(rain: [1, 2], room: small) != bars(rain: [1, 3], room: small)
test Front(Try()).read() == [\"Rain\", \"Day 0: 3\", \"Day 1: 5.5\", \"picked 0\"]
test doing [Press(\"Day 1: 5.5\")] shows [\"picked 1\"]
"
    ));
}

// @spec DRAW-005
#[test]
fn parts_inside_others_are_read_too() {
    holds(
        "view Two() {
  Drawing(label: \"Two\", draw: fn(_) { [Part(label: \"Out\", shapes: [Painted(look: [Fade(0.5)], shapes: [Part(label: \"In\", shapes: [])])]), Part(label: \"Last\", shapes: [])] })
}",
        &["Two().read() == [\"Two\", \"Out\", \"In\", \"Last\"]"],
    );
}

// @spec DRAW-003, DRAW-004
#[test]
fn a_drawing_is_given_its_room() {
    app_passes(
        "view Front(_: Try) { Drawing(label: \"Room\", draw: fn(room) { [Part(label: \"{room.wide} by {room.tall}\", shapes: [])] }) }
fn main(screen: system.Screen) { screen.run(Front) }
test Front(Try()).read() == [\"Room\", \"300 by 150\"]
test Front(Try()).read(room: Size(wide: 20, tall: 10)) == [\"Room\", \"20 by 10\"]
test doing [] shows [\"300 by 150\"]
test {
  const screen = system.Screen.mock(room: Size(wide: 40, tall: 30))
  screen.run(Front)
  screen.read() == [\"Room\", \"40 by 30\"]
}
",
    );
}

// @spec DRAW-001
#[test]
fn draw_cannot_fail() {
    let found = problems("error Bad \"Bad.\"\nfn scene(room: Size) -> List<Shape> fails Bad { fail Bad }\nview Odd() { Drawing(label: \"a\", draw: scene) }");
    assert!(found.contains("5: "), "{found}");
    has(&problems("view Odd() { Drawing(draw: fn(_) { [] }) }"), "3: Drawing needs a value for label");
}

// @spec DRAW-007, DRAW-008
#[test]
fn two_parts_cannot_share_a_label() {
    let code = "action flip() { total += 1 }
view Front(app_now: Try) {
  Drawing(label: \"D\", draw: fn(_) {
    const second = if app_now.total > 0 { \"One\" } else { \"Two\" }
    [Part(label: \"One\", shapes: []), Spot(label: second, press: flip(), shapes: [])]
  })
  Words(\"total {app_now.total}\")
}
fn main(screen: system.Screen) { screen.run(Front) }
";
    app_passes(&format!("{code}test doing [Press(\"Two\")] shows [\"total 0\", \"That did nothing, because of a mistake in the program.\"]\n"));
    let found = app_problems(&format!("{code}test doing [Press(\"Two\")] shows [\"total 1\"]\n"));
    assert!(found.contains("two parts of the drawing D are called One"), "{found}");
}

const GAME: &str = "action finish(ticks: Int) { total = ticks }
view Front(app_now: Try) {
  Court(done: finish)
  Words(\"best {app_now.total}\")
}
view Court(done: fn(Int) -> Action) {
  state ticks: Int = 0
  state time: Decimal = 0
  state fresh: Int = 0
  state right: Int = 0
  action advance(tick: Tick) -> Option<Action> {
    ticks += 1
    time += tick.passed.in_seconds()
    fresh += tick.pressed.count
    if tick.held.contains(ArrowRight) and tick.pointer == None { right += 1 }
    if ticks == 90 { Some(done(ticks)) } else { None }
  }
  Drawing(label: \"Court\", draw: fn(_) { [Part(label: \"{ticks} ticks, {fresh} fresh, {right} right\", shapes: [])] }, frame: Some(advance))
  Words(if time > 0.99 and time < 1.01 { \"a second\" } else { \"not a second\" })
}
fn main(screen: system.Screen) { screen.run(Front) }
";

// @spec DRAW-010, DRAW-011, DRAW-012
#[test]
fn a_test_sends_frames() {
    app_passes(&format!(
        "{GAME}test doing [Frames(count: 60, held: Set([ArrowRight]))] shows [\"60 ticks, 1 fresh, 60 right\", \"a second\", \"best 0\"]
test doing [Frames(count: 90, held: Set([]))] shows [\"90 ticks, 0 fresh, 0 right\", \"best 90\"]
test doing [Frames(count: 2, held: Set([Space])), Frames(count: 2, held: Set([Space, ArrowRight]))] shows [\"4 ticks, 2 fresh, 2 right\"]
"
    ));
}

// @spec DRAW-013
#[test]
fn frames_need_one_drawing_that_takes_them() {
    let of = |inside: &str| {
        app_problems(&format!(
            "action next(_: Tick) {{ total += 1 }}
fn none(_: Size) -> List<Shape> {{ [] }}
view Front(_: Try) {{ {inside} }}
fn main(screen: system.Screen) {{ screen.run(Front) }}
test doing [Frames(count: 1, held: Set([]))] shows [\"a\"]"
        ))
    };
    let found = of("Drawing(label: \"a\", draw: none)");
    assert!(found.contains("nothing here takes frames"), "{found}");
    let found = of("Drawing(label: \"a\", draw: none, frame: Some(next))\nDrawing(label: \"b\", draw: none, frame: Some(next))");
    assert!(found.contains("2 drawings here take frames"), "{found}");
}
