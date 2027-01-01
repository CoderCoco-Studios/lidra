//! `lidra cover --break`: changes one line at a time, and asks whether the tests notice.

use crate::compiler::output::build::{How, Workshop};
use crate::tool::changed::Changed;
use crate::compiler::check::checker::{self, Checked};
use crate::tool::cover::{Cover, Part};
use crate::compiler::output::emit::Emitter;
use crate::languages::imports::libraries::Libraries;
use crate::tool::prove::{run_only, Tested, LIMIT};
use crate::compiler::ast::source::{File, Files, Span};
use crate::compiler::check::typed::{self, *};
use crate::compiler::check::world::World;
use crate::compiler::ast::reader;
use crate::compiler::ast::tree;
use crate::Stop;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Something else to put in place of some code. Nothing leaves the code out.
struct Change {
    /// Which kind of change to try first.
    rank: usize,
    span: Span,
    new: String,
}

/// A line to break: what can be changed in it, and the tests that run it.
struct Target<'p> {
    part: &'p Part<'p>,
    line: usize,
    changes: Vec<Change>,
    tests: BTreeSet<usize>,
}

/// What came of breaking a line.
enum Came {
    Noticed,
    /// The tests passed all the same. The line as it was then, if any of it was left.
    Missed(Option<String>),
    /// No change to it is a program that the checker accepts.
    Refused,
}

/// Breaks the lines that tests run, in memory only, and lists those whose loss no test notices.
// @spec COVER-030, COVER-031, COVER-032
pub fn breaks(cover: &Cover, tested: &Tested, trees: &[tree::File], libraries: &Libraries, purposes: &[Option<String>], changed: Option<&Changed>, all: bool) -> Result<String, Stop> {
    let checked = cover.checked;
    let files = checked.world.files;
    let mut targets = Vec::new();
    for part in cover.parts.iter().filter(|part| part.untested.is_none()) {
        targets.extend(self::targets(checked, part, tested).into_iter().filter(|target| {
            all || cover.changed.is_some() || !part.keeps.is_empty() || changed.is_some_and(|changed| changed.lines(part.file, target.line, target.line).next().is_some())
        }));
    }
    if targets.is_empty() {
        return Ok(if all { "No test runs a line that can be broken." } else { "No test runs a line that can be broken and that keeps a rule or choice. Those of other code: --all" }.into());
    }
    let next = AtomicUsize::new(0);
    let came = Mutex::new(BTreeMap::new());
    let work = || -> Result<(), Stop> {
        let workshop = Workshop::new(libraries.linked())?;
        while let Some((at, target)) = Some(next.fetch_add(1, Ordering::Relaxed)).and_then(|at| Some((at, targets.get(at)?))) {
            let result = broken(files, trees, libraries, purposes, &workshop, target)?;
            came.lock().expect("no worker panics").insert(at, result);
        }
        Ok(())
    };
    let workers = std::thread::available_parallelism().map_or(1, usize::from).min(targets.len());
    std::thread::scope(|scope| {
        // Checking goes as deep as calls are nested.
        let workers: Vec<_> = (0..workers).map(|_| std::thread::Builder::new().stack_size(512 << 20).spawn_scoped(scope, work)).collect();
        workers.into_iter().try_for_each(|worker| worker.map_err(|why| format!("Lidra could not start another worker: {why}"))?.join().expect("no worker panics"))
    })?;
    Ok(told(files, &targets, &came.into_inner().expect("no worker panics")))
}

// @spec COVER-030, COVER-034
fn told(files: &Files, targets: &[Target], came: &BTreeMap<usize, Came>) -> String {
    let mut said = String::new();
    let (mut noticed, mut missed) = (0, 0);
    for (target, came) in targets.iter().zip(came.values()) {
        match came {
            Came::Noticed => noticed += 1,
            Came::Refused => {}
            Came::Missed(new) => {
                missed += 1;
                let file = &files.0[target.part.file];
                let new = new.as_deref().map_or("(left out)", str::trim);
                let still = if target.tests.len() == 1 { "1 test still passes".into() } else { format!("{} tests still pass", target.tests.len()) };
                said += &format!("{}:{}: the tests did not notice\n  {}\n  {new}     {still}\n", file.name, target.line, file.line(target.line).trim());
                target.part.keeps.iter().for_each(|kept| said += &format!("  {kept}\n"));
                said += "\n";
            }
        }
    }
    let count = noticed + missed;
    let but = if missed == 0 { String::new() } else { format!(" and missed {missed}") };
    said + &format!("Broke {count} line{}, one at a time. The tests noticed {noticed}{but}.", if count == 1 { "" } else { "s" })
}

/// Tries a line's changes until the checker accepts one, and runs the tests of the line.
// @spec COVER-032, COVER-034
fn broken(files: &Files, trees: &[tree::File], libraries: &Libraries, purposes: &[Option<String>], workshop: &Workshop, target: &Target) -> Result<Came, Stop> {
    let at = target.part.file;
    for change in &target.changes {
        let old = &files.0[at];
        let (start, end) = (change.span.start as usize, change.span.end as usize);
        let text = [&old.text[..start], &change.new, &old.text[end..]].concat();
        let (new, problem) = reader::read(&text, at, false);
        if problem.is_some() {
            continue;
        }
        let mut files = files.clone();
        files.0[at] = File::new(old.name.clone(), text);
        files.0[at].folder.clone_from(&old.folder);
        let mut trees = trees.to_vec();
        // The rest of a file may hold what its libraries say.
        trees[at].items = new.items;
        let (checked, problems) = checker::check(&files, &trees);
        if !problems.is_empty() {
            continue;
        }
        let tests: Vec<&Test> = target.tests.iter().filter_map(|test| checked.tests.get(*test)).collect();
        let mut emitter = Emitter::new(&checked.world, purposes, libraries);
        let how = How { alone: true, first: true, limit: LIMIT, ..How::default() };
        let (outcomes, _) = run_only(&mut emitter, workshop, &tests, &how)?;
        if outcomes.iter().any(|outcome| !outcome.passed()) {
            return Ok(Came::Noticed);
        }
        return Ok(Came::Missed((!change.new.is_empty()).then(|| files.0[at].line(files.line(change.span)).to_string())));
    }
    Ok(Came::Refused)
}

/// The lines of a function that tests run and that can be changed.
fn targets<'p>(checked: &Checked, part: &'p Part<'p>, tested: &Tested) -> Vec<Target<'p>> {
    let world = &checked.world;
    let info = &world.functions[part.counted.function];
    let mut finder = Finder { world, file: info.file as u32, changes: vec![], drawing: is_look(world, &info.result), look: false, keeps_one: None };
    finder.body(&mut info.code.body.clone());
    let mut lines: BTreeMap<usize, Vec<Change>> = BTreeMap::new();
    for change in finder.changes {
        // What stands on several lines counts at the first of them.
        if let Some((line, _)) = part.lines.range(..=world.files.line(change.span)).next_back() {
            lines.entry(*line).or_default().push(change);
        }
    }
    let mut targets = Vec::new();
    for (line, mut changes) in lines {
        changes.sort_by_key(|change| change.rank);
        let places: BTreeSet<usize> = part.counted.places.iter().enumerate().filter(|(_, place)| world.files.line(place.span) == line).map(|(place, _)| place).collect();
        let tests: BTreeSet<usize> = tested.seen.iter().filter(|(_, seen)| places.iter().any(|place| seen.contains(&(part.at, *place)))).map(|(test, _)| *test).collect();
        if part.lines[&line] > 0 && !tests.is_empty() {
            targets.push(Target { part, line, changes, tests });
        }
    }
    targets
}

/// The types that say how something looks, of those in Lidra's own library.
const LOOKS: [&str; 27] = [
    "View", "Element", "Tone", "Measure", "Align", "Along", "Side", "Columns", "Paint", "Shading", "Weighing", "Curve", "How", "Again", "Stage", "Trait", "Theme", "Size", "Point",
    "Leg", "Shape", "Tick", "Captions", "Controls", "Wording", "Sketch", "Node",
];

fn is_look(world: &World, of: &Type) -> bool {
    match of {
        Type::Made(id, inside) => world.types[*id].file == 0 && LOOKS.contains(&world.types[*id].name.as_str()) || inside.iter().any(|of| is_look(world, of)),
        _ => false,
    }
}

/// Finds what can be changed in a function.
struct Finder<'w> {
    world: &'w World<'w>,
    file: u32,
    changes: Vec<Change>,
    /// Whether the function draws, so that its numbers are measures.
    drawing: bool,
    /// Whether this is inside something that only says how things look, or its words.
    look: bool,
    /// A comparison that picks one of the two values it compares. When they are the same
    /// it makes no difference which, so `<` for `<=` would never be noticed.
    keeps_one: Option<Span>,
}

impl Finder<'_> {
    /// Whether a comparison picks the larger or smaller of two values, as in
    /// `if n > most { most = n }`.
    fn gives_one(&self, test: &Value, then: &Body) -> bool {
        let (Kind::Compare { left, right, .. }, [line]) = (&test.kind, then.lines.as_slice()) else { return false };
        let (LineKind::Value(value) | LineKind::Change { value, .. }) = &line.kind else { return false };
        [left, right].iter().any(|one| self.written(one.span) == self.written(value.span))
    }

    fn add(&mut self, rank: usize, span: Span, new: impl Into<String>) {
        // What an input is without being given stands with the function that takes it.
        if span.file == self.file {
            self.changes.push(Change { rank, span, new: new.into() });
        }
    }

    /// The sign between two values, if it is as expected.
    fn between(&self, left: &Value, right: &Value, sign: &str) -> Option<Span> {
        let (from, to) = (left.span.end as usize, right.span.start as usize);
        if left.span.file != right.span.file || from >= to {
            return None;
        }
        let between = &self.world.files.of(left.span).text[from..to];
        let bare = between.trim_matches(|letter: char| letter.is_whitespace() || letter == '(' || letter == ')');
        let start = from + between.find(sign)?;
        // Of `+=`, only the sign.
        (bare == sign || bare.strip_suffix('=') == Some(sign) && sign.len() == 1 && !"=<>!".contains(sign)).then(|| Span::new(left.span.file as usize, start, start + sign.len()))
    }

    fn written(&self, span: Span) -> &str {
        &self.world.files.of(span).text[span.start as usize..span.end as usize]
    }

    fn body(&mut self, body: &mut Body) {
        for line in &mut body.lines {
            let leaves = match &line.kind {
                LineKind::Change { .. } => true,
                LineKind::Value(value) => matches!(value.of, Type::Nothing | Type::Never) && matches!(value.kind, Kind::Call { .. } | Kind::CallValue { .. } | Kind::Try(_) | Kind::Fail(_) | Kind::Exit { .. } | Kind::Return(_)),
                _ => false,
            };
            if leaves && !self.drawing && !self.look {
                self.add(5, line.span, "");
            }
            match &mut line.kind {
                LineKind::Set(_, value) | LineKind::Value(value) | LineKind::Check(value) => self.value(value),
                LineKind::Change { path, value, .. } => {
                    for step in path {
                        if let typed::Step::Item(_, key) = step {
                            self.value(key);
                        }
                    }
                    self.value(value);
                }
                LineKind::For { over, body, .. } => {
                    self.value(over);
                    self.body(body);
                }
                LineKind::While { test, body } => {
                    self.value(test);
                    self.body(body);
                }
                LineKind::Swap(_) | LineKind::Step(_) => {}
            }
        }
    }

    // @spec COVER-033
    fn value(&mut self, value: &mut Value) {
        let was = self.look;
        self.look |= matches!(value.kind, Kind::Call { .. } | Kind::CallValue { .. } | Kind::Record { .. } | Kind::Case { .. } | Kind::Copy { .. }) && is_look(self.world, &value.of);
        // What picks between two looks is a look too. What picks a view is not.
        let picks = matches!(value.kind, Kind::If { .. } | Kind::Match(_) | Kind::Else(..));
        self.look |= picks && value.of != Type::Made(self.world.known.view, vec![]) && is_look(self.world, &value.of);
        if !self.look {
            self.changes_of(value);
        }
        if let Kind::Function(closure) = &value.kind {
            let look = std::mem::replace(&mut self.look, false);
            self.body(&mut closure.body.clone());
            self.look = look;
        }
        value.kind.each_mut(&mut |part| match part {
            typed::Part::Value(value) => self.value(value),
            typed::Part::Body(body) => self.body(body),
        });
        self.look = was;
    }

    fn changes_of(&mut self, value: &Value) {
        let span = value.span;
        match &value.kind {
            Kind::Compare { op, left, right } => {
                let new = match *op {
                    "<" if self.keeps_one == Some(span) => ">",
                    ">" if self.keeps_one == Some(span) => "<",
                    "<=" if self.keeps_one == Some(span) => ">=",
                    ">=" if self.keeps_one == Some(span) => "<=",
                    "==" => "!=",
                    "!=" => "==",
                    "<=" => "<",
                    ">=" => ">",
                    "<" => "<=",
                    ">" => ">=",
                    _ => return,
                };
                if let Some(span) = self.between(left, right, op) {
                    self.add(0, span, new);
                }
            }
            Kind::Both(left, right) | Kind::Either(left, right) => {
                let (old, new) = if let Kind::Both(..) = value.kind { ("and", "or") } else { ("or", "and") };
                if let Some(span) = self.between(left, right, old) {
                    self.add(1, span, new);
                }
            }
            Kind::Bool(_) if self.written(span) == "true" => self.add(2, span, "false"),
            Kind::Bool(_) if self.written(span) == "false" => self.add(2, span, "true"),
            Kind::Not(_) if self.written(span).starts_with("not ") => self.add(3, Span { end: span.start + 4, ..span }, ""),
            Kind::If { test, then, .. } if self.gives_one(test, then) => self.keeps_one = Some(test.span),
            Kind::If { test, .. } if matches!(test.kind, Kind::Call { .. } | Kind::Local(_) | Kind::Field(..)) => {
                self.add(3, test.span, format!("not {}", self.written(test.span)));
            }
            Kind::Sum { op, left, right, .. } if !self.drawing => {
                let (old, new) = match op {
                    '+' => ("+", "-"),
                    '-' => ("-", "+"),
                    '*' => ("*", "+"),
                    '/' => ("/", "*"),
                    _ => return,
                };
                if let Some(span) = self.between(left, right, old) {
                    self.add(4, span, new);
                }
            }
            _ => {}
        }
    }
}
