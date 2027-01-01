//! Looks, with nothing drawn: docs/intent/looks.

mod common;
use common::*;

/// Shows a view on a mock screen, and says what went wrong in its test.
fn shown(code: &str, run: &str) -> String {
    app_problems(&format!("{code}\nfn main(screen: system.Screen) {{ {run} }}\ntest doing [] shows [\"Hi\"]\n"))
}

fn fine(code: &str) {
    app_passes(&format!("{code}\nfn main(screen: system.Screen) {{ screen.run(Front) }}\ntest doing [] shows [\"Hi\"]\n"));
}

/// One `Words("Hi")` with this look, in elements with these looks.
fn words(outer: &str, inner: &str) -> String {
    format!("view Front(_: Try) {{ Column(look: {outer}) {{ Words(\"Hi\", look: {inner}) }} }}")
}

const WHITE: &str = "Tint(light: 0xFFFFFF, dark: 0xFFFFFF)";
const BLACK: &str = "Tint(light: 0x000000, dark: 0x000000)";
const GRAY: &str = "Tint(light: 0x999999, dark: 0x999999)";

// @spec LOOK-001, LOOK-002, LOOK-008, MOVE-001
#[test]
fn a_look_is_data() {
    holds(
        "const card = [Fill(Panel), Corner(12), Pad(Medium), Shade(Soft)]
const plan = [
  Like(card), Edge(paint: Soft, wide: 1), Blur(4), Fade(0.5), Letter(Exactly(18)), Weight(Bold), Inked(Ink),
  Height(80), Share(1), Stick(Top), Shift(across: 2, down: 0), Turn(3), Scale(0.98),
  Pressed([Scale(0.9)]), Hovered([Shade(Lifted)]), Focused([Shade(Flat)]), Disabled([Fade(0.2)]), Selected([Corner(2)]),
  Dark([Fade(0.9)]), Narrow([Pad(Small)]), Roomy([Pad(Exactly(30))]),
  Moves(Spring(bounce: 0.2)), Entering([Fade(0)]), Leaving([Fade(0)]), Dragged([Scale(1.05)]),
  Calm([Moves(Timed(over: 150.milliseconds, curve: Linear))]),
]
const still = [Moves(Still)]
type Kept {
  look: List<Trait>
}
fn tag(paint: Paint) -> List<Trait> { [Fill(paint), Corner(2)] }
view Named(words: Text, look: List<Trait>) { Words(words, look) }
",
        &[
            "tag(Accent) == [Fill(Accent), Corner(2)]",
            "tag(Accent) != tag(Alert)",
            "Kept(look: plan).look.count == 26",
            "still.count == 1",
            "Named(words: \"a\", look: tag(Accent)).read() == [\"a\"]",
        ],
    );
}

// @spec LOOK-005
#[test]
fn a_trait_is_written_once_in_a_list() {
    has(&problems("const twice = [Fill(Panel), Corner(2), Fill(Well)]"), "3: this look has Fill twice, and only the later one would count");
    has(&problems("const twice = [Fill(Panel), Fill(Well)]"), "  try: name the look to build on, and begin this one with Like(its_name)");
    has(&problems("const twice = [Dark([Corner(1), Corner(2)])]"), "3: this look has Corner twice, and only the later one would count");
    passes("const a = [Fill(Panel)]\nconst b = [Like(a), Like(a), Fill(Well), Dark([Fill(Panel)]), Dark([Corner(1)])]\ntest b.count == 5");
}

// @spec LOOK-007
#[test]
fn a_color_has_a_light_and_a_dark_value() {
    has(&problems("const blue = Tint(light: 0x1F5FBF)"), "3: Tint needs a value for dark");
    has(&problems("const blue = Tint(light: 0x1F5FBF, dark: 0x1000000)"), "3: a color is from 0 to 0xFFFFFF, and 0x1000000 is not");
    has(&problems("const blue = Tint(light: -1, dark: 0)"), "3: a color is from 0 to 0xFFFFFF, and -1 is not");
}

// @spec LOOK-003, LOOK-011
#[test]
fn a_hidden_element_is_not_there() {
    app_passes(
        "const away = [Hidden]
action flip() { total += 1 }
view Front(_: Try) {
  Words(\"Hi\")
  Column(look: [Like(away)]) {
    Words(\"Inside\")
    Button(label: \"Same\", press: flip())
  }
  Button(label: \"Same\", press: flip())
  Words(\"Also\", look: away)
}
test Front(Try()).read() == [\"Hi\", \"Same\"]
fn main(screen: system.Screen) { screen.run(Front) }
test doing [Press(\"Same\")] shows [\"Hi\"]
",
    );
}

// @spec LOOK-004, LOOK-012
#[test]
fn narrow_and_roomy_follow_the_width() {
    let code = "view Front(_: Try) {
  Words(\"Hi\")
  Words(\"wide\", look: [Narrow([Hidden])])
  Words(\"slim\", look: [Roomy([Hidden])])
  Words(\"both\", look: [Narrow([Roomy([Hidden])])])
}
fn main(screen: system.Screen) { screen.run(Front) }
";
    let at = |width: &str, lines: &str| format!("test {{\n  const screen = system.Screen.mock({width})\n  screen.run(Front)\n  screen.read() == {lines}\n}}\n");
    app_passes(
        &[
            code.to_string(),
            at("", "[\"Hi\", \"wide\", \"slim\", \"both\"]"),
            at("width: 599", "[\"Hi\", \"slim\", \"both\"]"),
            at("width: 600", "[\"Hi\", \"wide\", \"slim\", \"both\"]"),
            at("width: 839", "[\"Hi\", \"wide\", \"slim\", \"both\"]"),
            at("width: 840", "[\"Hi\", \"wide\", \"both\"]"),
        ]
        .concat(),
    );
}

// @spec LOOK-012, LOOK-026
#[test]
fn a_theme_moves_the_breaks() {
    app_passes(
        "const ours = standard_theme().copy(narrow: 900, roomy: 1200)
view Front(_: Try) { Words(\"Hi\")
  Words(\"wide\", look: [Narrow([Hidden])]) }
fn main(screen: system.Screen) { screen.run(Front, theme: ours) }
test {
  const screen = system.Screen.mock()
  screen.run(Front, theme: ours)
  screen.read() == [\"Hi\"]
}
",
    );
}

// @spec LOOK-013, LOOK-017
#[test]
fn the_width_is_that_of_the_nearest_frame() {
    app_passes(
        "const slim = [Narrow([Hidden])]
view Front(_: Try) {
  Column { Words(\"whole\", look: slim) }
  Column(look: [Width(300)]) { Words(\"narrow\", look: slim)
    Words(\"in it\") }
  Column(look: [Width(300), Narrow([Hidden])]) { Words(\"outer\") }
  Scroll(look: [Width(700)]) { Words(\"scrolled\", look: slim) }
  Grid(columns: [Exactly(100), Share(1)]) {
    Words(\"first\", look: slim)
    Words(\"second\", look: slim)
    Words(\"third\", look: slim)
  }
}
test Front(Try()).read() == [\"whole\", \"in it\", \"outer\", \"scrolled\", \"second\"]
",
    );
}

// @spec LOOK-010, LOOK-016, LOOK-027
#[test]
fn the_other_elements_say_what_they_are() {
    app_passes(
        "action flip() { total += 1 }
action turn(value: Decimal) { total = if value > 4 { 5 } else { 0 } }
view Front(app_now: Try) {
  Row(gap: Small, align: Middle, wrap: true) { Words(\"row\") }
  Column(align: End) { Words(\"column\") }
  Stack(align: Stretch) { Words(\"under\")
    Words(\"over\") }
  Scroll(along: Across) { Words(\"far\") }
  Tile(label: \"Card\", press: flip()) { Words(\"on it\") }
  Tile(label: \"Pick\", press: flip(), selected: Some(app_now.total > 0)) { Words(\"more\") }
  Slider(label: \"Loud\", value: app_now.total, most: 11, change: turn)
  Picture(label: \"A cat\", from: At(\"https://example.com/cat.png\"))
  Menu(\"More\") { Button(label: \"Cut\", press: flip()) }
  Hint(\"Try me\") { Words(\"hinted\") }
  if app_now.total > 1 { Sheet(title: \"Sure?\", close: Some(turn(0))) { Words(\"asked\") } }
}
test Front(Try()).read() == [
  \"row\", \"column\", \"under\", \"over\", \"far\", \"Card\", \"Pick: off\", \"Loud: 0\", \"A cat\", \"More\", \"Cut\", \"hinted\", \"Try me\",
]
fn main(screen: system.Screen) { screen.run(Front) }
test doing [Press(\"Card\")] shows [\"Pick: on\", \"Loud: 1\"]
test doing [Slide(label: \"Loud\", value: 4.5)] shows [\"Loud: 5\", \"Sure?\", \"asked\"]
test doing [Slide(label: \"Loud\", value: 11), Back] shows [\"Loud: 0\"]
",
    );
    let wrong = |line: &str| app_problems(&format!("action flip() {{ total += 1 }}\nview Front(_: Try) {{ {line} }}"));
    has(&wrong("Tile(press: flip()) { Words(\"a\") }"), "7: Tile needs a value for label");
    has(&wrong("Picture(from: At(\"a\"))"), "7: Picture needs a value for label");
    has(&wrong("Row(align: Left) { Words(\"a\") }"), "7: there is no case called Left");
}

// @spec LOOK-015
#[test]
fn a_slider_cannot_leave_its_ends() {
    let code = "action turn(value: Decimal) { total = if value > 4 { 5 } else { 0 } }";
    let found = app_problems(&format!(
        "{code}\nview Front(_: Try) {{ Slider(label: \"Loud\", value: 0, most: 11, change: turn) }}\nfn main(screen: system.Screen) {{ screen.run(Front) }}\ntest doing [Slide(label: \"Loud\", value: 12)] shows [\"Loud: 5\"]\n"
    ));
    assert!(found.contains("Loud goes from 0 to 11, and 12 is outside it"), "{found}");
}

// @spec LOOK-020, LOOK-022
#[test]
fn words_with_no_ink_stand_out_by_themselves() {
    fine(&words(&format!("[Fill({WHITE})]"), "[]"));
    fine(&words(&format!("[Fill({BLACK})]"), "[]"));
    fine(&words(&format!("[Fill({WHITE})]"), &format!("[Fill({BLACK})]")));
    fine("view Front(_: Try) { Page(title: \"T\") { Words(\"Hi\")\nWords(\"a\", tone: Danger)\nWords(\"a\", tone: Quiet)\nWords(\"a\", tone: Strong) } }");
}

// @spec LOOK-022, LOOK-003, LOOK-006
#[test]
fn a_test_fails_when_words_cannot_be_read() {
    let near = |outer: &str, inner: &str| shown(&words(outer, inner), "screen.run(Front)");
    let found = near(&format!("[Fill({WHITE})]"), &format!("[Inked({GRAY})]"));
    assert!(found.contains("the words \"Hi\" cannot be read well in light: 0x999999 on 0xFFFFFF is 2.84 to 1, and they need 4.5"), "{found}");
    let found = near("[Fill(Tint(light: 0xFFFFFF, dark: 0x000000))]", "[Inked(Tint(light: 0x000000, dark: 0x111111))]");
    assert!(found.contains("the words \"Hi\" cannot be read well in dark: 0x111111 on 0x000000"), "{found}");
    // An ink is not passed down, and a later trait wins.
    fine(&words(&format!("[Fill({WHITE}), Inked({BLACK})]"), "[]"));
    fine(&format!("const base = [Inked({GRAY})]\n{}", words(&format!("[Fill({WHITE})]"), &format!("[Like(base), Inked({BLACK})]"))));
    let dark = words(&format!("[Fill({WHITE})]"), &format!("[Inked({BLACK}), Dark([Inked({GRAY})])]"));
    let found = shown(&dark, "screen.run(Front)");
    assert!(found.contains("cannot be read well in dark"), "{found}");
}

// @spec LOOK-022
#[test]
fn large_words_may_stand_out_less() {
    let mid = "Tint(light: 0x8A8A8A, dark: 0x8A8A8A)";
    fine(&words(&format!("[Fill({WHITE})]"), &format!("[Inked({mid}), Letter(Large)]")));
    fine(&words(&format!("[Fill({WHITE})]"), &format!("[Inked({mid}), Letter(Exactly(24))]")));
    let found = shown(&words(&format!("[Fill({WHITE})]"), &format!("[Inked({mid}), Letter(Exactly(23))]")), "screen.run(Front)");
    assert!(found.contains("they need 4.5"), "{found}");
    let found = shown(&words(&format!("[Fill({WHITE})]"), &format!("[Inked({GRAY}), Letter(Huge)]")), "screen.run(Front)");
    assert!(found.contains("they need 3"), "{found}");
}

// @spec LOOK-004, LOOK-022
#[test]
fn a_chosen_tile_is_checked_as_chosen() {
    let code = |picked: bool| {
        format!(
            "action flip() {{ total += 1 }}
view Front(_: Try) {{
  Tile(label: \"Hi\", press: flip(), selected: Some({picked}), look: [Fill({BLACK}), Selected([Fill({WHITE})])]) {{ Words(\"in\", look: [Inked({WHITE})]) }}
}}"
        )
    };
    let run = |picked: bool| shown(&code(picked), "screen.run(Front)");
    assert!(run(true).contains("the words \"in\" cannot be read well"), "{}", run(true));
    assert!(!run(false).contains("cannot be read well"), "{}", run(false));
}

// @spec LOOK-023
#[test]
fn both_ends_of_a_blend_are_checked() {
    let blend = format!("[Fill(Blend(from: {BLACK}, end: {WHITE}, turn: 90))]");
    let found = shown(&words(&blend, &format!("[Inked({WHITE})]")), "screen.run(Front)");
    assert!(found.contains("0xFFFFFF on 0xFFFFFF is 1 to 1"), "{found}");
    fine(&words("[Fill(Blend(from: Paper, end: Panel, turn: 90))]", "[Inked(Ink)]"));
}

// @spec LOOK-021
#[test]
fn a_look_that_cannot_be_read_fails_the_build() {
    let of = |look: &str| problems(&format!("const tag = {look}"));
    has(&of(&format!("[Fill({WHITE}), Inked({GRAY})]")), "3: words in this look cannot be read well in light: 0x999999 on 0xFFFFFF is 2.84 to 1, and they need 4.5");
    has(
        &of(&format!("[Fill({WHITE}), Inked({BLACK}), Selected([Inked({GRAY})])]")),
        "3: words in this look cannot be read well while Selected, in light: 0x999999 on 0xFFFFFF is 2.84 to 1, and they need 4.5",
    );
    has(
        &of("[Fill(Tint(light: 0xFFFFFF, dark: 0x000000)), Inked(Ink), Hovered([Pressed([Dark([Inked(Tint(light: 0, dark: 0x111111))])])])]"),
        "3: words in this look cannot be read well while Hovered and Pressed, in dark: 0x111111 on 0x000000 is 1.11 to 1, and they need 4.5",
    );
    passes(&format!("const tag = [Fill({WHITE}), Inked({BLACK}), Narrow([Fill({BLACK}), Inked({WHITE})])]\ntest tag.count == 3"));
    // Fill and ink may come from a look with a name, and either may be missing.
    has(&problems(&format!("const base = [Fill({WHITE})]\nconst tag = [Like(base), Inked({GRAY})]\nconst alone = [Inked({GRAY})]")), "4: words in this look cannot be read well in light: 0x999999 on 0xFFFFFF is 2.84 to 1, and they need 4.5");
    passes(&format!("const tag = [Inked({GRAY})]\ntest tag.count == 1"));
}

// @spec LOOK-024
#[test]
fn words_over_a_picture_are_listed() {
    let folder = |inside: &str| {
        let code = format!("{TOP}view Over() {{\n  Stack {{\n    Picture(label: \"Cat\", from: At(\"a\"))\n    {inside}\n  }}\n}}\nview Glass() {{ Column(look: [Blur(8)]) {{ Words(\"a\", look: [Fill(Panel)]) }} }}\n");
        let folder = Folder::with(&name_of(&code), code);
        let name = folder.names().into_iter().find(|name| name.ends_with(".lid")).unwrap_or_default();
        folder.lidra(&["check", &name]).out
    };
    let out = folder("Words(\"Hi\")");
    assert!(out.contains("Not proved readable, over a picture or a blur:\n  Words"), "{out}");
    assert!(out.contains("Words (try.lid:6)"), "{out}");
    let out = folder("Column { Readout(label: \"a\", words: \"b\") }");
    assert!(out.contains("Readout"), "{out}");
    let out = folder("Column(look: [Fill(Panel)]) { Words(\"Hi\") }");
    assert!(!out.contains("Not proved readable"), "{out}");
}

// @spec LOOK-025
#[test]
fn a_paint_says_what_it_stands_out_from() {
    holds(
        "const blue = Tint(light: 0x1F5FBF, dark: 0x8AB4F8)
const on_blue = Tint(light: 0xFFFFFF, dark: 0x10233F)
",
        &[
            "on_blue.stands_out(blue)",
            "blue.stands_out(on_blue)",
            "not blue.stands_out(blue)",
            "Ink.stands_out(Paper)",
            "Paint.Soft.stands_out(Well)",
            "not Tint(light: 0xFFFFFF, dark: 0x8AB4F8).stands_out(blue)",
        ],
    );
}

// @spec LOOK-026
#[test]
fn a_theme_must_be_readable() {
    let of = |change: &str| problems(&format!("const ours = standard_theme().copy({change})\ntest ours.narrow == 600"));
    let found = of("ink: Tint(light: 0x999999, dark: 0xFFFFFF)");
    assert!(found.contains("Ink must stand out on Paper, Panel and Well"), "{found}");
    let found = of("accent: Tint(light: 0x7C7C7C, dark: 0x8AB4F8)");
    assert!(found.contains("Ink or Paper must stand out on Accent and Alert"), "{found}");
    passes("const ours = standard_theme().copy(accent: Tint(light: 0x7A1FA2, dark: 0xE1BEE7))\ntest ours.accent != standard_theme().accent");
}

/// A small picture, good enough for its name.
const PICTURE: &str = "not really a picture";

// @spec LOOK-030, LOOK-032, LOOK-033
#[test]
fn a_file_is_packed_into_the_program() {
    let code = format!(
        "{TOP}import logo from file \"art/logo.png\"
import brand from file \"brand.ttf\"

const title = [Face(brand), Letter(Large)]

view Front() {{
  Picture(label: \"Logo\", from: Packed(logo))
  Picture(label: \"Far\", from: At(\"https://example.com/a.png\"))
  Words(\"a\", look: title)
}}
test Front().read() == [\"Logo\", \"Far\", \"a\"]
test logo.bytes.count == {}
test logo != brand

fn main(terminal: system.Terminal) {{
  terminal.print(\"{{logo.bytes.count}} {{logo.bytes.count}} {{brand.bytes.count}}\")
}}
",
        PICTURE.len()
    );
    let folder = Folder::with("try.lid", code);
    std::fs::create_dir(folder.0.join("art")).expect("a folder");
    folder.write("art/logo.png", PICTURE);
    folder.write("brand.ttf", "abc");
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.out.trim(), ran.code), ("20 20 3", 0), "{}", ran.err);
    assert_eq!(folder.lidra(&["build", "try.lid"]).code, 0);
    let built = std::fs::read(folder.0.join(PROGRAM)).expect("a program");
    assert_eq!(built.windows(PICTURE.len()).filter(|part| *part == PICTURE.as_bytes()).count(), 1);
    // A test that uses a file runs again when the file changes.
    folder.write("art/logo.png", "shorter");
    let again = folder.lidra(&["check", "try.lid"]);
    assert_eq!(again.code, 1, "{}", again.out);
}

// @spec LOOK-031
#[test]
fn a_packed_file_must_be_there() {
    let of = |name: &str| {
        let folder = Folder::with("try.lid", format!("{TOP}import logo from file \"{name}\"\ntest logo == logo\n"));
        folder.write("notes.xyz", "a");
        plain(&folder.lidra(&["check", "try.lid"]).err)
    };
    has(&of("logo.png"), "3: there is no file logo.png to pack");
    has(&of("../logo.png"), "3: ../logo.png is outside the program's folder, so it cannot be packed");
    has(&of("/tmp/logo.png"), "3: /tmp/logo.png is outside the program's folder, so it cannot be packed");
    has(&of("notes.xyz"), "3: notes.xyz is of a kind that Lidra does not know");
}
