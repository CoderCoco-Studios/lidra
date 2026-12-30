//! What a program has of the files that it packs and of the layers that it draws on.

use super::PRINT;
use crate::compiler::check::world::World;
use crate::compiler::output::pictures::pixels;
use crate::compiler::steps::code::{call, give, letters, made, name, native, of, By, Code, Function, Item, Line, Of};
use crate::compiler::steps::lower::Maker;
use crate::languages::imports::libraries::Libraries;

/// The page's own files, in the order that the runtime asks for them.
const PAGE: [&str; 4] = [
    include_str!("../../../library/native/screens/page/page.html"),
    include_str!("../../../library/native/screens/page/page.css"),
    include_str!("../../../library/native/screens/page/page.js"),
    include_str!("../../../library/native/screens/page/frame.html"),
];

/// A function that gives one of these by its number, and else what stands for none.
fn one_of(maker: &mut Maker, called: &str, gives: Of, number: Of, all: Vec<(usize, Code)>, none: Code) {
    let arms = all.into_iter().map(|(at, value)| (at, vec![give(value)])).collect();
    let body = vec![Line::Switch { on: name("number").cast(Of::Small), arms, other: None }, give(none)];
    maker.shapes.items.insert(called.into(), Item::Function(Function::new(Some(gives), vec![(number, "number".into())], body)));
}

/// Makes the files a program packs part of it, and the function that finds one.
// @spec LOOK-032
pub fn pack(world: &World, maker: &mut Maker, libraries: &Libraries) {
    let mut names = crate::compiler::check::screens::layers::chosen(world);
    let picks = crate::compiler::check::screens::layers::lists_none(world);
    // A library that runs on the page has none in a window.
    names.retain(|layer| !picks || *layer == "page" || libraries.place_of_page().is_none());
    let in_dots = ["terminal", "phone", "native window"].iter().any(|layer| names.contains(layer));
    let (mut files, mut colors) = (Vec::new(), Vec::new());
    for (at, path) in world.packed.iter().enumerate() {
        // The checker has already said that a file is not there.
        let holds = if world.holds_packed(at) { std::fs::read(path).unwrap_or_default() } else { vec![] };
        files.push((at, maker.bytes(&holds)));
        if let Some(it) = in_dots.then(|| pixels(&holds)).flatten() {
            let dots = maker.bytes(&it.dots).through("at").cast(Of::Any);
            colors.push((at, made(Of::Native("tt_pixels"), vec![it.wide.into(), it.tall.into(), dots])));
        }
    }
    // @spec TERM-030
    one_of(maker, "packed_pixels", Of::Native("tt_pixels"), Of::Int, colors, Code::Empty(Of::Native("tt_pixels")));
    one_of(maker, "packed_bytes", native("text"), Of::Int, files, call!("text_room", 0));
    let page = [PAGE[0].to_string()].into_iter().chain(PAGE[1..].iter().map(|part| without_remarks(part))).map(String::into_bytes);
    let of_libraries = libraries.on_page().iter().flat_map(|found| &found.0).map(|(_, code)| code.clone()).collect::<Vec<_>>();
    let parts = page.chain(of_libraries).enumerate().map(|(at, part)| (at, maker.bytes(&part))).collect();
    one_of(maker, "page_part", native("text"), Of::Small, parts, call!("text_room", 0));
    layers(&names, picks, maker);
}

/// Makes what depends on the layers that the program's app lists, so that a program
/// holds only what draws on those. Where the app lists none, the program `picks` one.
// @spec TERM-001, TERM-003, WINDOW-030
pub fn layers(names: &[&str], picks: bool, maker: &mut Maker) {
    let has = |name: &str| names.contains(&name);
    let mut add = |name: &str, item: Item| maker.shapes.items.insert(name.into(), item);
    let function = |gives: Option<Of>, takes: Vec<(Of, String)>, body: Vec<Line>| Item::Function(Function::new(gives, takes, body));
    let is = |number: i32| name("layer").is(number);
    add("first_layer", Item::Flag(names[0] == "terminal"));
    let listed = Line::Table { name: "names".into(), rows: vec![names.iter().map(|name| name.to_string()).collect()] };
    add("choose_layer", function(Some(Of::Bool), vec![], vec![listed, give(call!("pick_layer", name("names").item(0), names.len(), picks))]));
    add("program_print", function(Some(native("text")), vec![], vec![give(call!("text_say", call!("text_room", 0), letters(PRINT)))]));
    // @spec PHONE-030, PHONE-031
    let none = Code::Empty(of("Option_Text"));
    let took = if has("phone") { is(4).choose(call!("nt_takes_note"), none) } else { none };
    add("take_note", function(Some(of("Option_Text")), vec![], vec![give(took)]));
    let puts = has("phone").then(|| crate::compiler::steps::code::when(is(4), vec![Line::Do(call!("nt_puts_note", "words"))]));
    add("put_note", function(None, vec![(native("text"), "words".into())], puts.into_iter().collect()));
    // Where the system has no web view, a window becomes a page.
    let last = names.iter().find(|layer| !["terminal", "window", "phone", "native window"].contains(*layer)).copied().or(has("window").then_some("page"));
    for (does, gives, takes) in [
        ("open", None, vec![(of("Crew"), "crew"), (native("text"), "name"), (of("Option_Network"), "net")]),
        ("send", None, vec![(of("Crew"), "crew"), (native("text"), "words")]),
        ("has", Some(Of::Bool), vec![(of("Crew"), "crew")]),
    ] {
        let on = |layer: &str| {
            let call = Code::Call(format!("{does}_{layer}"), takes.iter().map(|(_, name)| Code::from(*name)).collect());
            if gives.is_some() { give(call) } else { Line::Do(call) }
        };
        let usual = match (has("terminal"), last) {
            (true, Some(last)) => Line::If(is(1).by(By::Or, is(2)), vec![on("terminal")], vec![on(last)]),
            (true, None) => on("terminal"),
            (false, Some(last)) => on(last),
            (false, None) => on("phone"),
        };
        let ways = [("window", 3, "window"), ("phone", 4, "phone"), ("native window", 5, "phone")];
        let body = ways.into_iter().rev().filter(|(name, ..)| has(name)).fold(usual, |other, (_, number, layer)| Line::If(is(number), vec![on(layer)], vec![other]));
        add(&format!("{does}_layer"), function(gives.clone(), takes.iter().map(|(of, name)| (of.clone(), name.to_string())).collect(), vec![body]));
    }
}

/// The page's own code with no remarks and no spaces before its lines.
pub fn without_remarks(code: &str) -> String {
    let mut remark = false;
    let lines = code.lines().map(str::trim).filter(|line| {
        let starts = line.starts_with("/*");
        let hidden = remark || starts || line.starts_with("//");
        remark = (remark || starts) && !line.ends_with("*/");
        !hidden && !line.is_empty()
    });
    lines.collect::<Vec<_>>().join("\n")
}
