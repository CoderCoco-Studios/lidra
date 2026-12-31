//! Checks looks, and what a program's screen needs from what draws it.

use crate::compiler::check::checker::{Checked, Checker};
use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::{self, Arg, Expr, ExprKind, LineKind as Written};
use crate::compiler::check::typed::*;
use crate::compiler::check::world::Meaning;

/// What an element or trait needs from a layer.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Needs {
    /// A layer without it draws the nearest plain thing.
    Finish,
    /// A layer without it cannot show it.
    Substance,
}

/// Any view that JavaScript draws.
const BROUGHT: &str = "a view drawn by JavaScript";

/// The elements and traits that not every layer has. Any other needs nothing.
// @spec LAYER-020, MOVE-046, LONG-008
const NEEDS: [(&str, Needs); 24] = [
    ("Shade", Needs::Finish),
    ("Blur", Needs::Finish),
    ("Blend", Needs::Finish),
    ("Face", Needs::Finish),
    ("Letter", Needs::Finish),
    ("Turn", Needs::Finish),
    ("Scale", Needs::Finish),
    ("Fade", Needs::Finish),
    ("Hovered", Needs::Finish),
    ("Moves", Needs::Finish),
    ("Entering", Needs::Finish),
    ("Leaving", Needs::Finish),
    ("Calm", Needs::Finish),
    ("Same", Needs::Finish),
    ("Tied", Needs::Finish),
    ("Stages", Needs::Finish),
    ("Dragged", Needs::Finish),
    ("Video", Needs::Substance),
    ("Sound", Needs::Substance),
    (BROUGHT, Needs::Substance),
    ("Drag", Needs::Substance),
    ("Picker", Needs::Substance),
    ("frame", Needs::Substance),
    ("given", Needs::Substance),
];

/// What an element holds itself, since it changes faster than code can answer.
// @spec VIEW-045
const OWNS: [(&str, &str); 7] = [
    ("Field", "text and cursor"),
    ("Slider", "value while it is held"),
    ("Scroll", "place"),
    ("Feed", "place"),
    ("Drag", "place while it is held"),
    ("Video", "position, and whether it is playing"),
    ("Sound", "position, and whether it is playing"),
];

/// A line for each kind of element used that holds something itself.
// @spec VIEW-045
pub fn owned(checked: &Checked) -> Vec<String> {
    let used = |name: &str| checked.drawn.iter().any(|(known, _)| known == name);
    OWNS.iter().filter(|(name, _)| used(name)).map(|(name, what)| format!("{name} keeps its own {what}")).collect()
}

/// What the system's own controls do not show yet.
// @spec NATIVE-030
const CONTROLS_LACK: &[&str] = &["Blur", "Hovered", "Entering", "Leaving", "Same", "Tied", "Stages", "Dragged", "Video", "Sound", BROUGHT, "Drag", "Picker", "given"];

struct Layer {
    name: &'static str,
    lacks: &'static [&'static str],
}

/// Every layer, with what it lacks. A page in a browser has it all.
// @spec LAYER-020, TERM-030, WINDOW-001
const LAYERS: [Layer; 5] = [
    Layer { name: "page", lacks: &[] },
    Layer {
        name: "terminal",
        lacks: &["Shade", "Blur", "Face", "Letter", "Turn", "Scale", "Fade", "Hovered", "Moves", "Entering", "Leaving", "Calm", "Same", "Tied", "Stages", "Dragged", "Video", "Sound", BROUGHT],
    },
    Layer { name: "window", lacks: &[BROUGHT] },
    Layer { name: "phone", lacks: CONTROLS_LACK },
    Layer { name: "native window", lacks: CONTROLS_LACK },
];

/// Whether a program uses substance that a window lacks and a page has.
// @spec WINDOW-030
pub fn needs_browser(drawn: &[(String, Span)]) -> bool {
    drawn.iter().any(|(used, _)| used == BROUGHT)
}

/// Whether the app lists no layer, so that the program picks one when it starts.
pub fn lists_none(world: &crate::compiler::check::world::World) -> bool {
    world.trees[1].module.as_ref().is_none_or(|module| module.layers.is_empty())
}

/// Has an app that lists no layer list the one that `--on` asks for, or the page where its
/// project builds nothing else.
// @spec WINDOW-032, PKG-047
pub fn ask_for(trees: &mut [tree::File], given: &[String]) {
    let asked = match given {
        [on, native, window, ..] if on == "--on" && native == "native" && window == "window" => "native window",
        [on, lines, ..] if on == "--on" && lines == "lines" => "terminal",
        [on, layer, ..] if on == "--on" => layer,
        _ => return,
    };
    if let Some(module) = trees[1].module.as_mut().filter(|module| module.app && module.layers.is_empty() && LAYERS.iter().any(|layer| layer.name == asked)) {
        module.layers.push(tree::Name { text: asked.into(), ..module.name.clone() });
    }
}

/// The layers the program runs on. It opens on the first of those that its app lists, or
/// else on one of these.
// @spec TERM-001, WINDOW-033
pub fn chosen<'w>(world: &crate::compiler::check::world::World<'w>) -> Vec<&'w str> {
    let named: Vec<&str> = world.trees[1].module.iter().flat_map(|module| &module.layers).map(|name| name.text.as_str()).collect();
    match (named.is_empty(), world.needs_browser) {
        (false, _) => named,
        (true, true) => vec!["page"],
        (true, false) => vec!["window", "page"],
    }
}

/// Says which of the listed layers do not exist, and what is used that one lacks.
// @spec TERM-001, TERM-002
pub fn listed(trees: &[tree::File], drawn: &[(String, Span)]) -> Vec<Problem> {
    let mut problems = Vec::new();
    for module in trees.iter().filter_map(|tree| tree.module.as_ref()) {
        for (at, name) in module.layers.iter().enumerate() {
            let Some(layer) = LAYERS.iter().find(|layer| layer.name == name.text) else {
                let [rest @ .., last] = &LAYERS.map(|layer| layer.name);
                let names = format!("{} or {last}", rest.join(", "));
                problems.push(Problem::new(name.span, format!("there is no layer called {}. An app runs on {names}", name.text)));
                continue;
            };
            if module.layers[..at].iter().any(|other| other.text == name.text) {
                problems.push(Problem::new(name.span, format!("{} is already in this list", name.text)));
                continue;
            }
            let cannot = |used: &str| layer.lacks.contains(&used) && NEEDS.contains(&(used, Needs::Substance));
            for (used, span) in drawn.iter().filter(|(used, _)| cannot(used)) {
                // One that the app does not list stands where its name is.
                let why = if name.span == module.name.span { "--on asks for" } else { "this app says it runs on" };
                problems.push(Problem::new(*span, format!("{used} cannot be shown on {}, which {why}", layer.name)));
            }
        }
    }
    problems
}

impl<'a> Checker<'a> {
    /// Checks a look written as a list, and has the build try it.
    // @spec LOOK-005, LOOK-021, MOVE-007
    pub fn look(&mut self, look: &Value) {
        let Kind::List(traits) = &look.kind else { return };
        let mut seen: Vec<&str> = Vec::new();
        let names: Vec<String> = traits.iter().map(|one| self.trait_name(one)).collect();
        for (one, name) in traits.iter().zip(&names) {
            if ["Tied", "Stages"].contains(&name.as_str()) {
                self.goes_between(one, name);
            }
            if AGAIN.contains(&name.as_str()) || name.is_empty() {
                continue;
            }
            if seen.contains(&name.as_str()) {
                let problem = Problem::new(look.span, format!("this look has {name} twice, and only the later one would count"));
                self.problems.push(problem.note("try: name the look to build on, and begin this one with Like(its_name)"));
                break;
            }
            seen.push(name);
            if ["Entering", "Leaving", "Dragged"].contains(&name.as_str()) && self.stands_in(one, name) {
                self.report(one.span, format!("{name} stands inside itself here"));
            }
        }
        if self.is_known(look) {
            // The whole look is tried, and not the parts of it.
            let within = |inner: &Value| inner.span.file == look.span.file && inner.span.start >= look.span.start && inner.span.end <= look.span.end;
            self.looks.retain(|inner| !within(inner));
            self.looks.push(look.clone());
        }
    }

    fn trait_name(&self, value: &Value) -> String {
        let (Kind::Case { case, .. }, Type::Made(id, _)) = (&value.kind, &value.of) else { return String::new() };
        self.world.cases(*id)[*case].name.clone()
    }

    /// Whether a trait with this name is written among the traits that one holds.
    fn stands_in(&self, one: &Value, name: &str) -> bool {
        let Kind::Case { fields, .. } = &one.kind else { return false };
        let inside = fields.iter().filter_map(|field| if let Kind::List(traits) = &field.kind { Some(traits) } else { None });
        inside.flatten().any(|inner| self.trait_name(inner) == name || self.stands_in(inner, name))
    }

    /// Refuses, in a look that is reached bit by bit, what has no half way.
    // @spec LONG-007
    fn goes_between(&mut self, one: &Value, name: &str) {
        let (Kind::Case { fields, .. } | Kind::Record { fields, .. }) = &one.kind else { return };
        for field in fields {
            let Kind::List(items) = &field.kind else { continue };
            for item in items {
                let inner = self.trait_name(item);
                if matches!(item.kind, Kind::Record { .. }) || inner == "Like" {
                    self.goes_between(item, name);
                } else if !inner.is_empty() && !BETWEEN.contains(&inner.as_str()) {
                    self.report(item.span, format!("{name} goes from one look to another bit by bit, and {inner} has no half way"));
                }
            }
        }
    }

    // @spec LOOK-007
    pub fn color(&mut self, given: &[Value]) {
        for value in given {
            let digits = match &value.kind {
                Kind::Number(digits) => digits.clone(),
                Kind::Negative(inner) => match &inner.kind {
                    Kind::Number(digits) => format!("-{digits}"),
                    _ => continue,
                },
                _ => continue,
            };
            let number = digits.strip_prefix("0x").map_or_else(|| digits.parse(), |hex| i128::from_str_radix(hex, 16));
            if !number.is_ok_and(|number| (0..=0xFF_FFFF).contains(&number)) {
                let written = self.world.files.written(value.span);
                self.report(value.span, format!("a color is from 0 to 0xFFFFFF, and {written} is not"));
            }
        }
    }

    /// A call for each look that sets both ink and fill, which ends when some mix of
    /// its variants cannot be read.
    // @spec LOOK-021
    pub fn looks_to_read(&mut self) -> Vec<Value> {
        let looks = std::mem::take(&mut self.looks);
        let sets = |look: &Value, name: &str| self.stands_in(&Value::new(Kind::Case { case: 0, fields: vec![look.clone()] }, look.of.clone(), look.span), name);
        let (both, _): (Vec<Value>, Vec<Value>) =
            looks.into_iter().partition(|look| ["Inked", "Fill"].iter().all(|name| sets(look, name) || sets(look, "Like")) && (sets(look, "Inked") || sets(look, "Fill")));
        let themed = self.themed;
        both.into_iter()
            .map(|look| {
                let span = look.span;
                self.core("look_reads", vec![look, Value::new(Kind::Bool(themed), Type::Bool, span)], span)
            })
            .collect()
    }

    /// Looks at the keys of a shortcut, as far as they are written here.
    // @spec TERM-042, TERM-043
    fn keys(&mut self, args: &[Arg], span: Span) {
        if !chosen(&self.world).contains(&"terminal") {
            return;
        }
        let given = |wanted: &str| args.iter().find(|arg| arg.name.as_ref().is_some_and(|name| name.text == wanted)).map(|arg| &arg.value.kind);
        let Some(ExprKind::List(keys)) = given("keys") else { return };
        let mut names = Vec::new();
        let mut letter = None;
        for key in keys {
            match &key.kind {
                ExprKind::Name(name) => names.push(name.as_str()),
                ExprKind::Call { on, args } => {
                    let ExprKind::Name(name) = &on.kind else { return };
                    names.push(name);
                    if let (ExprKind::Text(words), "Character") = (&args[0].value.kind, name.as_str()) {
                        letter = words.plain().map(|words| words.to_lowercase());
                    }
                }
                _ => return,
            }
        }
        let has = |name: &str| names.contains(&name);
        if has("ControlKey") && names.len() == 2 && letter.as_deref() == Some("c") {
            self.report(span, "Control and c always close an app in a terminal, so no Shortcut can have them there");
            return;
        }
        let plain = names.iter().filter(|name| !["ShiftKey", "ControlKey", "AltKey", "CommandKey"].contains(name)).count();
        let moves = ["ArrowLeft", "ArrowRight", "ArrowUp", "ArrowDown", "Home", "EndKey", "PageUp", "PageDown", "Delete"].iter().any(|name| has(name));
        let sent = match letter.as_deref() {
            // Control with one of these is Tab, Enter, a new line or Backspace.
            Some(letter) if has("ControlKey") => !has("ShiftKey") && letter.len() == 1 && letter.chars().all(|one| one.is_ascii_alphabetic() && !"imjh".contains(one)),
            Some(_) => !has("ShiftKey"),
            None if moves => true,
            None if has("Tab") => !has("ControlKey") && !has("AltKey"),
            None => !has("ShiftKey") && !has("ControlKey"),
        };
        if plain != 1 || has("CommandKey") || !sent {
            let label = match given("label") {
                Some(ExprKind::Text(words)) => words.plain().unwrap_or_default(),
                _ => "Shortcut".into(),
            };
            self.unsent.push((label, span));
        }
    }

    /// Notes that a view which JavaScript draws is used here.
    // @spec BRING-005
    pub fn used_brought(&mut self, span: Span) {
        self.drawn.push((BROUGHT.to_string(), span));
    }

    /// Notes what a program uses of Lidra's own elements and traits.
    pub fn used_of_screens(&mut self, name: &str, args: &[Arg], span: Span) {
        if self.file == 0 {
            return;
        }
        if name == "Shortcut" {
            self.keys(args, span);
        }
        // What only some uses of an element ask of a layer.
        let asks = [("Drawing", "frame"), ("Landing", "given")];
        let asked = asks.iter().find(|(of, word)| *of == name && args.iter().any(|arg| arg.name.as_ref().is_some_and(|name| name.text == *word)));
        for name in [Some(name), asked.map(|(_, word)| *word)].into_iter().flatten() {
            if NEEDS.iter().any(|(known, _)| *known == name) || OWNS.iter().any(|(known, _)| *known == name) {
                self.drawn.push((name.to_string(), span));
            }
        }
    }
}

/// The traits that have something between one value and another.
const BETWEEN: [&str; 15] = ["Fill", "Inked", "Edge", "Corner", "Shade", "Blur", "Fade", "Letter", "Weight", "Pad", "Width", "Height", "Shift", "Turn", "Scale"];

/// The traits that one list may hold several times.
const AGAIN: [&str; 12] = ["Tied", "Like", "Pressed", "Hovered", "Focused", "Disabled", "Selected", "Dark", "Narrow", "Roomy", "InTerminal", "InWindow"];

// @spec LAYER-021
pub fn summary(checked: &Checked) -> String {
    let world = &checked.world;
    let screen = Type::Made(world.known.screen, vec![]);
    if !world.main().is_some_and(|main| main.params.iter().any(|param| param.of == screen)) {
        return String::new();
    }
    let place = |span: Span| format!("{}:{}", world.files.of(span).name, world.files.line(span));
    let uses: Vec<(&str, String)> = checked.drawn.iter().map(|(name, span)| (name.as_str(), place(*span))).collect();
    fits(&LAYERS, &uses)
}

/// The shortcuts of an app in a terminal that some terminals cannot send.
// @spec TERM-043
pub fn unsent(checked: &Checked) -> String {
    let files = checked.world.files;
    let all: Vec<String> = checked.unsent.iter().map(|(label, span)| format!("{label} ({}:{})", files.of(*span).name, files.line(*span))).collect();
    if all.is_empty() { String::new() } else { format!("\nSome terminals cannot tell these keys from others: {}.", all.join(", ")) }
}

/// What each layer can show of what is used, and where.
fn fits(layers: &[Layer], uses: &[(&str, String)]) -> String {
    let needs = |name: &str| NEEDS.iter().find(|(known, _)| *known == name).map(|(_, needs)| *needs);
    let lacking = |layer: &Layer, kind: Needs| -> Vec<String> {
        uses.iter().filter(|(name, _)| layer.lacks.contains(name) && needs(name) == Some(kind)).map(|(name, at)| format!("{name} ({at})")).collect()
    };
    let shows: Vec<String> = layers
        .iter()
        .map(|layer| {
            let missing = lacking(layer, Needs::Substance);
            if missing.is_empty() { format!("{} yes", layer.name) } else { format!("{} no: {}", layer.name, missing.join(", ")) }
        })
        .collect();
    let mut said = format!("\nLayers: {}.", shows.join(". "));
    for layer in layers {
        let dropped = lacking(layer, Needs::Finish);
        if !dropped.is_empty() {
            said += &format!("\nFinish dropped on {}: {}.", layer.name, dropped.join(", "));
        }
    }
    said
}

/// The words that lie over a picture or a blur with no fill between, as far as the
/// code of the views says.
// @spec LOOK-024
pub fn over_pictures(checked: &Checked) -> String {
    let mut scan = Scan { checked, seen: vec![], found: vec![] };
    for view in checked.world.functions.iter().filter(|function| function.file > 0 && function.tree.role == tree::Role::View) {
        scan.block(&view.tree.body, view.file, false, false);
    }
    scan.found.sort_by_key(|(span, _)| *span);
    scan.found.dedup();
    let files = checked.world.files;
    let lines: String = scan.found.iter().map(|(span, name)| format!("\n  {name} ({}:{})", files.of(*span).name, files.line(*span))).collect();
    if lines.is_empty() { lines } else { format!("\nNot proved readable, over a picture or a blur:{lines}") }
}

struct Scan<'c> {
    checked: &'c Checked<'c>,
    /// The program's own views already looked into, with a picture behind them.
    seen: Vec<usize>,
    found: Vec<(Span, String)>,
}

impl<'c> Scan<'c> {
    /// Looks at some lines, and tells whether they lay a picture down.
    fn block(&mut self, block: &'c tree::Block, file: usize, over: bool, stacked: bool) -> bool {
        let (mut under, mut lays) = (over, false);
        for line in &block.lines {
            let laid = match &line.kind {
                Written::For { body, .. } => self.block(body, file, under, stacked),
                Written::View { view, children, .. } => self.shown(view, children.as_ref(), file, under),
                Written::Expr(expr) => self.shown(expr, None, file, under),
                _ => false,
            };
            under |= stacked && laid;
            lays |= laid;
        }
        lays
    }

    fn shown(&mut self, expr: &'c Expr, children: Option<&'c tree::Block>, file: usize, over: bool) -> bool {
        let (name, args): (&str, &[Arg]) = match &expr.kind {
            ExprKind::Name(name) => (name, &[]),
            ExprKind::Call { on, args } => match &on.kind {
                ExprKind::Name(name) => (name, args),
                _ => return false,
            },
            ExprKind::If { then, other, .. } => {
                let laid = self.block(then, file, over, false);
                return other.as_ref().is_some_and(|other| self.block(other, file, over, false)) || laid;
            }
            ExprKind::Match { branches, .. } => return branches.iter().map(|branch| self.block(&branch.body, file, over, false)).fold(false, |all, one| all || one),
            _ => return false,
        };
        if let Some(Meaning::Function(id)) = self.checked.world.names[file].get(name) {
            let view = &self.checked.world.functions[*id];
            if view.file > 0 {
                if over && !self.seen.contains(id) {
                    self.seen.push(*id);
                    self.block(&view.tree.body, view.file, true, false);
                }
                if let Some(children) = children {
                    self.block(children, file, over, false);
                }
                return false;
            }
        }
        let arg = |wanted: &str| args.iter().find(|arg| arg.name.as_ref().map_or(matches!(&arg.value.kind, ExprKind::Name(name) if name == wanted), |name| name.text == wanted)).map(|arg| &arg.value);
        let (fills, blurs) = match arg("look") {
            Some(look) => (self.sets(look, "Fill", file), self.sets(look, "Blur", file)),
            None => {
                let quiet = matches!(arg("tone").map(|tone| &tone.kind), Some(ExprKind::Name(tone)) if tone == "Quiet");
                (["Field", "Tile", "Sheet", "Menu", "Hint", "Page"].contains(&name) || name == "Button" && !quiet, false)
            }
        };
        // A popup's look is that of the box beside what is in its block.
        if name == "Popup" {
            if let Some(shows) = arg("shows") {
                self.shown(shows, None, file, blurs && !fills);
            }
            if let Some(children) = children {
                self.block(children, file, over, false);
            }
            return false;
        }
        let over = !fills && (blurs || over);
        if over && ["Words", "Readout", "Button", "Toggle", "Field", "Slider", "Page", "Sheet", "Menu", "Hint"].contains(&name) {
            self.found.push((expr.span, name.to_string()));
        }
        if let Some(children) = children {
            // What opens from a menu lies on a panel of its own.
            self.block(children, file, over && name != "Menu", name == "Stack");
        }
        ["Picture", "Video", "Drawing"].contains(&name)
    }

    /// Whether a look, as written, holds this trait outside any variant.
    fn sets(&self, look: &Expr, name: &str, file: usize) -> bool {
        match &look.kind {
            ExprKind::List(traits) => traits.iter().any(|one| match &one.kind {
                ExprKind::Call { on, args } => match &on.kind {
                    ExprKind::Name(known) if known == name => true,
                    ExprKind::Name(known) if known == "Like" => args.iter().any(|arg| self.sets(&arg.value, name, file)),
                    _ => false,
                },
                _ => false,
            }),
            ExprKind::Name(known) => match self.checked.world.names[file].get(known) {
                Some(Meaning::Const(id)) => {
                    let info = &self.checked.world.consts[*id];
                    self.sets(&info.tree.value, name, info.file)
                }
                _ => false,
            },
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // @spec LAYER-020, LAYER-021
    #[test]
    fn a_layer_says_what_it_cannot_show() {
        let layers = [Layer { name: "all", lacks: &[] }, Layer { name: "plain", lacks: &["Blur", "Shade", "Video"] }];
        let uses = |names: &[&'static str]| names.iter().enumerate().map(|(at, name)| (*name, format!("a.lid:{at}"))).collect::<Vec<_>>();
        assert_eq!(fits(&layers, &uses(&["Scale"])), "\nLayers: all yes. plain yes.");
        assert_eq!(fits(&layers, &uses(&["Blur", "Video"])), "\nLayers: all yes. plain no: Video (a.lid:1).\nFinish dropped on plain: Blur (a.lid:0).");
    }

    // @spec LOOK-014, LAYER-013, LAYER-025
    #[test]
    fn the_library_tells_nothing_of_the_screen_it_is_on() {
        let library = include_str!("../../../library/screens.lid");
        let given = |start: &str| library.lines().filter_map(|line| line.strip_prefix(start)).map(|line| line.split('(').next().unwrap_or_default().to_string()).collect::<Vec<_>>();
        assert_eq!(given("export fn "), ["standard_theme", "Paint.stands_out"]);
        assert_eq!(given("fn Screen."), ["read", "drawn"]);
        assert_eq!(given("fn View."), ["read", "drawn"]);
        assert_eq!(given("fn Theme."), [""; 0]);
        assert!(LAYERS.iter().all(|layer| !library.to_lowercase().contains(&format!("on the {}", layer.name))));
    }

    // @spec LAYER-020, MEDIA-030
    #[test]
    fn what_a_program_cannot_do_without_is_substance() {
        let layer = |lacks| [Layer { name: "plain", lacks }];
        for (name, lacks) in [("Video", &["Video"]), ("Sound", &["Sound"]), ("Picker", &["Picker"]), ("given", &["given"]), ("frame", &["frame"])] {
            assert_eq!(fits(&layer(lacks), &[(name, "a.lid:1".into())]), format!("\nLayers: plain no: {name} (a.lid:1)."));
        }
    }

    // @spec LAYER-020
    #[test]
    fn what_needs_something_is_in_the_library() {
        let library = include_str!("../../../library/screens.lid");
        for (name, _) in NEEDS.iter().filter(|(name, _)| *name != BROUGHT) {
            assert!(["(", ":", "\n"].iter().any(|after| library.contains(&format!(" {name}{after}"))), "{name}");
        }
    }
}

/// Warns of what a phone loses when it ends the app: only data can be written down.
// @spec PHONE-034
pub fn lost(checked: &crate::compiler::check::checker::Checked) -> Vec<Problem> {
    let world = &checked.world;
    let mut problems = Vec::new();
    if !chosen(world).contains(&"phone") {
        return problems;
    }
    let states = world.trees[1].module.iter().flat_map(|module| &module.states).map(|state| ("all that the app remembers", state));
    let of_app = world.app.map(|app| app.state);
    let views = world.functions.iter().filter(|function| function.memory.is_some()).flat_map(|view| view.tree.states.iter().zip(std::iter::repeat(view)));
    let held = |id, name: &str| world.fields(id, &[]).unwrap_or_default().into_iter().find(|field| field.name == name).map(|field| field.of);
    let app = states.filter_map(|(what, state)| Some((what, state, held(of_app?, &state.name.text)?)));
    let views = views.filter_map(|(state, view)| Some(("what every view remembers", state, held(view.memory.as_ref()?.state, &state.name.text)?)));
    for (what, state, of) in app.chain(views) {
        if let Some(why) = world.json_trouble(&of, crate::compiler::check::world::Promise::Data) {
            problems.push(Problem::new(state.name.span, format!("warning: when a phone ends this app, {what} is lost, since the app is kept as JSON. {why}")));
        }
    }
    problems
}
