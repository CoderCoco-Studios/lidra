//! Corners, edges and popups, with no browser: docs/intent/places.

mod common;
use common::*;

const DAY: &str = "goal Try \"Try something.\"

app Try for Try on page, terminal
  state picking: Bool = false
  state day: Text = \"none\"

action show() { picking = true }
action hide() { picking = false }
action pick(name: Text) {
  day = name
  picking = false
}

view Days() {
  Column {
    for name in [\"Mon\", \"Tue\"] keyed name { Button(label: name, press: pick(name)) }
  }
}
view Front(it: Try) {
  Page(title: \"Trip\", back: Some(pick(\"left\"))) {
    Row(gap: Small) {
      Words(\"day {it.day}\")
      Popup(shows: Days(), open: it.picking, close: hide()) {
        Button(label: \"Pick a day\", press: show())
      }
    }
    Words(\"below\")
  }
}
fn main(screen: Screen) { screen.run(Front) }
";

fn day(tests: &str) -> String {
    format!("{DAY}{tests}\n")
}

fn drawn(program: &str, columns: u32, rows: u32) -> String {
    let folder = Folder::with("try.lid", program);
    let done = folder.lidra(&["draw", "try.lid", "--columns", &columns.to_string(), "--rows", &rows.to_string()]);
    assert_eq!((done.code, done.err.as_str()), (0, ""), "{}", done.out);
    done.out.lines().map(|line| line.trim_end().to_string() + "\n").collect::<String>().trim_end().to_string()
}

fn front(inside: &str) -> String {
    let it = if inside.contains("it.") { "it" } else { "_" };
    format!("goal Try \"Try something.\"\n\napp Try for Try on terminal, page\n  state on: Bool = true\n\naction flip() {{ on = not on }}\n\nview Front({it}: Try) {{ {inside} }}\nview Two() {{ Column {{ Words(\"Mon\")\nWords(\"Tue\") }} }}\nfn main(screen: Screen) {{ screen.run(Front) }}\n")
}

// @spec PLACE-020, PLACE-021, PLACE-022
#[test]
fn a_popup_is_there_while_it_is_open() {
    whole_file_passes(&day("test Front(Try()).read() == [\"Trip\", \"day none\", \"Pick a day\", \"below\"]"));
    whole_file_passes(&day("test Front(Try(picking: true)).read() == [\"Trip\", \"day none\", \"Pick a day\", \"Mon\", \"Tue\", \"below\"]"));
    whole_file_passes(&day("test doing [Press(\"Pick a day\"), Press(\"Tue\")] shows [\"day Tue\"]"));
    whole_file_passes(&day("test doing [Press(\"Pick a day\"), Back, Back] shows [\"day left\"]"));
    let closed = whole_file_problems(&day("test doing [Press(\"Mon\")] shows [\"day Mon\"]"));
    assert!(closed.contains("nothing here called Mon can be pressed"), "{closed}");
}

// @spec PLACE-020
#[test]
fn a_popup_says_how_it_is_closed() {
    let wrong = |inside: &str| whole_file_problems(&front(inside));
    has(&wrong("Popup(shows: Words(\"a\"), open: it.on) { Words(\"b\") }"), "8: Popup needs a value for close");
    has(&wrong("Popup(shows: Words(\"a\"), open: it.on, close: flip(), side: Left) { Words(\"b\") }"), "8: there is no case called Left");
}

// @spec PLACE-003
#[test]
fn a_place_is_a_place_in_a_stack() {
    let placed = "Words(\"3\", look: [Placed(across: End, down: Start), Fill(Alert)])";
    let shows = "test doing [] shows [\"3\"]\n";
    whole_file_passes(&format!("{}{shows}", front(&format!("Stack {{ Words(\"face\")\n{placed} }}"))));
    let wrong = whole_file_problems(&format!("{}{shows}", front(&format!("Column {{ {placed} }}"))));
    assert!(wrong.contains("a look with Placed works only on what stands directly in a Stack, and this stands somewhere else: 3"), "{wrong}");
    let wrong = whole_file_problems(&format!("{}{shows}", front(&format!("Stack {{ Column {{ {placed} }} }}"))));
    assert!(wrong.contains("works only on what stands directly in a Stack"), "{wrong}");
}

const WHITE: &str = "Tint(light: 0xFFFFFF, dark: 0xFFFFFF)";
const BLACK: &str = "Tint(light: 0x000000, dark: 0x000000)";

// @spec PLACE-002, PLACE-027, PLACE-031
#[test]
fn words_are_checked_against_the_box_they_lie_in() {
    let white = format!("[Inked({WHITE})]");
    let of = |inside: &str| whole_file_problems(&format!("{}test doing [] shows [\"Hi\"]\n", front(inside)));
    let hi = format!("Words(\"Hi\", look: {white})");
    let fine = |inside: &str| whole_file_passes(&format!("{}test doing [] shows [\"Hi\"]\n", front(inside)));
    let near = |inside: &str| assert!(of(inside).contains("the words \"Hi\" cannot be read well"), "{inside}\n{}", of(inside));
    // A box with no fill has the theme's panel, whatever lies behind the button.
    near(&format!("Column(look: [Fill({BLACK})]) {{ Popup(shows: {hi}, open: it.on, close: flip(), look: [Pad(Small)]) {{ Button(label: \"a\", press: flip()) }} }}"));
    fine(&format!("Popup(shows: {hi}, open: it.on, close: flip(), look: [Fill({BLACK})]) {{ Button(label: \"a\", press: flip()) }}"));
    near(&format!("Menu(label: \"a\", look: [Fill({BLACK})]) {{ {hi} }}"));
    fine(&format!("Menu(label: \"a\", list: [Fill({BLACK})]) {{ {hi} }}"));
    // What has a place covers no more than its own room.
    near(&format!("Stack {{ Words(\"b\", look: [Placed(across: End, down: Start), Fill({BLACK})])\n{hi} }}"));
    fine(&format!("Stack {{ Words(\"b\", look: [Fill({BLACK})])\n{hi} }}"));
    // A look that cannot be read is found where it is written.
    let written = whole_file_problems(&front(&format!("Menu(label: \"a\", list: [Fill({WHITE}), Inked({WHITE})]) {{ Words(\"Hi\") }}")));
    assert!(written.contains("words in this look cannot be read well"), "{written}");
}

// @spec PLACE-040
#[test]
fn what_floats_takes_no_cell_of_a_grid() {
    let grid = "Page(title: \"T\") { Grid(columns: [Exactly(80), Exactly(80)]) {
    Popup(shows: Words(\"up\"), open: it.on, close: flip()) { Words(\"a\") }
    Shortcut(label: \"Flip\", keys: [Character(\"f\")], press: flip())
    Hint(\"why\") { Words(\"b\", look: [Narrow([Hidden])]) }
    Words(\"c\")
  } }";
    whole_file_passes(&format!("{}test Front(Try()).read() == [\"T\", \"a\", \"up\", \"Flip\", \"why\", \"c\"]\n", front(grid)).replace("\"Flip\", \"why\"", "\"why\""));
    let shown = drawn(&front(&grid.replace("it.on", "not it.on")), 40, 8);
    assert!(shown.contains("\n  a\n") || shown.contains("  a         c"), "{shown}");
}

// @spec PLACE-001, PLACE-002
#[test]
fn a_corner_in_a_terminal() {
    let view = "Stack(look: [Width(160), Height(80), Edge(paint: Accent, wide: 1)]) {
    Words(\"start\")
    Words(\"3\", look: [Placed(across: End, down: Start), Fill(Alert)])
    Words(\"mid\", look: [Placed(across: Middle, down: Middle)])
    Words(\"foot\", look: [Placed(across: Stretch, down: End), Fill(Alert)])
  }";
    assert_eq!(
        drawn(&front(view), 30, 8),
        "\
┌──────────────────┐
│start            3│
│       mid        │
│foot              │
└──────────────────┘"
    );
}

// @spec PLACE-010, PLACE-011
#[test]
fn an_edge_in_a_terminal() {
    let view = "Page(title: \"Long\") {
    Column { for at in 1 to 30 keyed at { Words(\"line {at}\") } }
    Row(look: [Pinned(Bottom), Fill(Accent)]) { Button(label: \"Pay\", press: flip()) }
    Words(\"side\", look: [Pinned(Start), Width(48)])
    Words(\"over\", look: [Pinned(Top), Width(80)])
  }";
    let shown = drawn(&front(view), 30, 8);
    let rows: Vec<&str> = shown.lines().collect();
    assert_eq!(rows.len(), 8, "{shown}");
    assert_eq!(rows[0].trim(), "over", "{shown}");
    assert!(rows[0].starts_with("          over"), "{shown}");
    assert!(rows[1].starts_with("side    Long"), "{shown}");
    assert!(rows[7].starts_with("[ Pay ]"), "{shown}");
    assert!(rows[6].contains("line 4"), "{shown}");
}

// @spec PLACE-024, PLACE-027
#[test]
fn a_popup_in_a_terminal() {
    let popup = |more: &str| {
        format!("Page(title: \"Trip\") {{
    Popup(shows: Two(), open: it.on, close: flip(){more}) {{ Button(label: \"Pick a day\", press: flip()) }}
    Words(\"below below below\")
    Words(\"more\")
  }}")
    };
    let under = drawn(&front(&popup("")), 40, 12);
    assert_eq!(
        under,
        "  Trip

  [ Pick a day ]
  ╭─────╮
  │ Mon │elow below
  │ Tue │
  ╰─────╯",
        "{under}"
    );
    let end = drawn(&front(&popup(", align: End")), 40, 12);
    assert!(end.contains("\n         ╭─────╮\n"), "{end}");
    let wide = drawn(&front(&popup(", align: Stretch")), 40, 12);
    assert!(wide.contains("\n  ╭────────────╮\n"), "{wide}");
    let side = drawn(&front(&popup(", side: End")), 40, 12);
    assert!(side.contains("  [ Pick a day ]╭─────╮\n"), "{side}");
    // With no room below there is more above.
    let low = format!("Page(title: \"T\") {{ Column {{ for at in 1 to 5 keyed at {{ Words(\"line {{at}}\") }} }} {} }}", "").replace("  }", " \n Popup(shows: Words(\"Mon\"), open: it.on, close: flip()) { Button(label: \"Pick\", press: flip()) } }");
    let above = drawn(&front(&low), 40, 9);
    assert!(above.find("│ Mon │").unwrap() < above.find("[ Pick ]").unwrap(), "{above}");
}

// @spec PLACE-028
#[test]
fn a_popup_in_plain_lines() {
    let folder = Folder::with("try.lid", day(""));
    let mut command = folder.command();
    folder.write("typed.txt", "2\n");
    let typed = std::fs::File::open(folder.0.join("typed.txt")).unwrap();
    let ran = ran(command.args(["run", "try.lid", "--on", "lines"]).stdin(typed));
    let said = ran.out;
    let at = |words: &str| said.rfind(words).unwrap_or_else(|| panic!("no {words:?} in {said}"));
    assert!(at("Pick a day") < at("Close") && at("Close") < at("Mon") && at("Mon") < at("Tue"), "{said}");
}
