//! `lidra cover`: what no test runs, and how much every rule, line and branch is.

use crate::tool::changed::Changed;
use crate::compiler::check::checker::{promise, Checked};
use crate::compiler::check::intent;
use crate::compiler::check::tests::places::{missed, word, Counted, Seen, What};
use crate::tool::prove::Tested;
use crate::compiler::ast::source::Span;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

/// How many of something ran, and how many there are.
#[derive(Clone, Copy, Default)]
pub struct Share {
    pub ran: usize,
    pub of: usize,
}

impl Share {
    fn add(&mut self, ran: bool) {
        self.ran += usize::from(ran);
        self.of += 1;
    }

    /// In whole percents. It says 100 only when all of it ran.
    fn percent(self) -> usize {
        if self.of == 0 { 100 } else { self.ran * 100 / self.of }
    }

    fn told(self) -> String {
        if self.of == 0 { "none here".into() } else { format!("{:<6} {} of {}", format!("{}%", self.percent()), self.ran, self.of) }
    }
}

/// One way that a line can go.
pub struct Way {
    pub what: What,
    pub line: usize,
    /// Which of the lines' choices it belongs to.
    pub of: usize,
    /// How many tests went it.
    pub tests: usize,
    /// Whether another line that did not run says as much.
    implied: bool,
}

/// What the tests ran of one function.
pub struct Part<'c> {
    /// Where it stands among the functions that are counted.
    pub at: usize,
    pub file: usize,
    /// `fn pay`
    pub title: String,
    pub name: Span,
    /// Its rules and choices, each with its reason.
    pub keeps: Vec<String>,
    pub untested: Option<String>,
    pub calls: usize,
    /// Each line that holds a statement, with how many tests ran it.
    pub lines: BTreeMap<usize, usize>,
    pub ways: Vec<Way>,
    pub counted: &'c Counted,
}

pub struct Cover<'c> {
    pub checked: &'c Checked<'c>,
    pub parts: Vec<Part<'c>>,
    rules: Share,
    pub lines: Share,
    pub branches: Share,
    pub changed: Option<&'c Changed>,
}

impl<'c> Cover<'c> {
    // @spec COVER-011, COVER-020, COVER-022
    pub fn new(checked: &'c Checked<'c>, counted: &'c [Counted], tested: &Tested, changed: Option<&'c Changed>) -> Cover<'c> {
        let mut tests: BTreeMap<(usize, usize), usize> = BTreeMap::new();
        for place in tested.seen.values().flat_map(Seen::iter) {
            *tests.entry(*place).or_default() += 1;
        }
        let without = intent::rules_without_a_test(checked).len();
        let missed: BTreeSet<Span> = missed(checked, counted, &tested.seen).into_iter().map(|(_, rule)| rule.name.span).collect();
        let of = intent::rules(checked);
        let mut cover = Cover { checked, parts: vec![], rules: Share { ran: of - without - missed.len(), of }, lines: Share::default(), branches: Share::default(), changed };
        for (at, function) in counted.iter().enumerate() {
            cover.parts.extend(part(checked, at, function, changed, |place| tests.get(&(at, place)).copied().unwrap_or(0)));
        }
        for part in cover.parts.iter().filter(|part| part.untested.is_none()) {
            part.lines.values().for_each(|tests| cover.lines.add(*tests > 0));
            part.ways.iter().for_each(|way| cover.branches.add(way.tests > 0));
        }
        cover
    }

    // @spec COVER-020
    pub fn report(&self) -> String {
        let rules = match self.rules.of {
            0 => "none yet".into(),
            of => format!("{} of {of} have a test that runs the code that keeps them", self.rules.ran),
        };
        let of = if self.changed.is_some() { ", of what changed" } else { "" };
        format!("Rules     {rules}\nLines     {}{of}\nBranches  {}{of}{}", self.lines.told(), self.branches.told(), self.not_run())
    }

    /// The places that no test ran: first code that keeps a rule or choice, then other
    /// code, then what is marked as untested.
    // @spec COVER-020, COVER-021
    fn not_run(&self) -> String {
        let name = |part: &Part| format!("\n  {}:{} {}", self.checked.world.files.0[part.file].name, self.checked.world.files.line(part.name), part.title);
        let missing: Vec<(&Part, Vec<String>)> = self.parts.iter().filter(|part| part.untested.is_none()).map(|part| (part, self.missing(part))).filter(|(part, missing)| part.never() || !missing.is_empty()).collect();
        let (kept, other): (Vec<_>, Vec<_>) = missing.into_iter().partition(|(part, _)| !part.keeps.is_empty());
        let mut said = String::new();
        for (at, (part, missing)) in kept.iter().chain(&other).enumerate() {
            said += if at == 0 { "\n\nNever run:" } else { "" };
            said += &name(part);
            part.keeps.iter().for_each(|kept| said += &format!("\n    {kept}"));
            if at == kept.len() {
                said += "\n    Nothing here gives it a reason. Test it, or remove it.";
            }
            missing.iter().filter(|_| !part.never()).for_each(|line| said += &format!("\n    {line}"));
        }
        let untested: String = self.parts.iter().filter_map(|part| part.untested.as_ref().map(|why| format!("{}: {why}", name(part)))).collect();
        if !untested.is_empty() {
            said += &format!("\n\nUntested:{untested}");
        }
        said
    }

    /// What did not run in a function that did, in the order of its lines.
    fn missing(&self, part: &Part) -> Vec<String> {
        let code = |line: usize| self.checked.world.files.0[part.file].line(line).trim();
        let mut said: BTreeMap<usize, Vec<String>> = BTreeMap::new();
        let mut run: Option<(usize, usize)> = None;
        let mut tell = |run: Option<(usize, usize)>| {
            if let Some((first, last)) = run {
                let place = if first == last { format!("line {first}") } else { format!("lines {first} to {last}") };
                said.entry(first).or_default().push(format!("{place}: {}", code(first)));
            }
        };
        for (line, tests) in &part.lines {
            if *tests > 0 {
                tell(run.take());
            } else {
                run = Some((run.map_or(*line, |(first, _)| first), *line));
            }
        }
        tell(run);
        for way in part.ways.iter().filter(|way| way.tests == 0 && !way.implied) {
            said.entry(way.line).or_default().push(format!("line {}, {}: {}", way.line, never(way.what), code(way.line)));
        }
        said.into_values().flatten().collect()
    }

    /// Says that too little ran, if it did.
    // @spec COVER-024
    pub fn below(&self, lines: Option<u64>, branches: Option<u64>) -> Option<String> {
        let below = |share: Share, bar: Option<u64>, what: &str| {
            let bar = bar? as usize;
            (share.ran * 100 < bar * share.of).then(|| format!("Tests run {}% of the {what} ({} of {}), and {bar}% was asked for.\n", share.percent(), share.ran, share.of))
        };
        let said = [below(self.lines, lines, "lines"), below(self.branches, branches, "branches")].into_iter().flatten().collect::<String>();
        (!said.is_empty()).then(|| format!("{said}{}\n", self.not_run().replacen('\n', "", 1)))
    }

    /// The lines and branches in the LCOV format. Each count is of tests.
    // @spec COVER-023
    pub fn lcov(&self, path_of: impl Fn(&str) -> String) -> String {
        let mut said = String::new();
        let files: BTreeSet<usize> = self.parts.iter().map(|part| part.file).collect();
        for file in files {
            let parts = || self.parts.iter().filter(|part| part.file == file && part.untested.is_none());
            let _ = writeln!(said, "TN:\nSF:{}", path_of(&self.checked.world.files.0[file].name));
            let line = |part: &Part| self.checked.world.files.line(part.name);
            parts().for_each(|part| said += &format!("FN:{},{}\n", line(part), part.counted.name));
            parts().for_each(|part| said += &format!("FNDA:{},{}\n", part.calls, part.counted.name));
            let _ = writeln!(said, "FNF:{}\nFNH:{}", parts().count(), parts().filter(|part| part.calls > 0).count());
            for part in parts() {
                for (number, way) in part.ways.iter().enumerate() {
                    let before = part.ways[..number].iter().filter(|other| other.of == way.of).count();
                    let tests = if part.calls == 0 { "-".into() } else { way.tests.to_string() };
                    let _ = writeln!(said, "BRDA:{},{},{before},{tests}", way.line, way.of);
                }
            }
            let ways = || parts().flat_map(|part| &part.ways);
            let _ = writeln!(said, "BRF:{}\nBRH:{}", ways().count(), ways().filter(|way| way.tests > 0).count());
            let lines = self.lines_of(file);
            lines.iter().for_each(|(line, tests)| said += &format!("DA:{line},{tests}\n"));
            let _ = writeln!(said, "LF:{}\nLH:{}\nend_of_record", lines.len(), lines.values().filter(|tests| **tests > 0).count());
        }
        said
    }

    /// The counted lines of a file, each with how many tests ran it.
    fn lines_of(&self, file: usize) -> BTreeMap<usize, usize> {
        self.parts.iter().filter(|part| part.file == file && part.untested.is_none()).flat_map(|part| &part.lines).map(|(line, tests)| (*line, *tests)).collect()
    }

    /// One HTML file with the code, and beside each line what the tests did with it.
    // @spec COVER-023
    pub fn page(&self) -> String {
        let files = self.checked.world.files;
        let mut code = String::new();
        for file in self.parts.iter().map(|part| part.file).collect::<BTreeSet<_>>() {
            let lines = self.lines_of(file);
            let untested: BTreeSet<usize> = self.parts.iter().filter(|part| part.file == file && part.untested.is_some()).flat_map(|part| part.lines.keys().copied()).collect();
            let mut partly: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
            for way in self.parts.iter().filter(|part| part.file == file && part.untested.is_none()).flat_map(|part| &part.ways).filter(|way| way.tests == 0 && !way.implied) {
                partly.entry(way.line).or_default().push(never(way.what));
            }
            let _ = write!(code, "<h2>{}</h2>\n<table>\n", safe(&files.0[file].name));
            for (at, text) in files.0[file].text.lines().enumerate() {
                let line = at + 1;
                let (class, state) = match (lines.get(&line), partly.get(&line)) {
                    (Some(0), _) => ("never", "never run".to_string()),
                    (_, Some(ways)) => ("partly", ways.join(", ")),
                    (Some(1), None) => ("ran", "1 test".into()),
                    (Some(tests), None) => ("ran", format!("{tests} tests")),
                    (None, None) if untested.contains(&line) => ("", "untested".into()),
                    (None, None) => ("", String::new()),
                };
                let _ = writeln!(code, "<tr class=\"{class}\"><td>{line}</td><td>{state}</td><td><pre>{}</pre></td></tr>", safe(text));
            }
            code += "</table>\n";
        }
        let name = safe(&files.0[1].name);
        include_str!("cover.html").replace("{name}", &name).replace("{report}", &safe(&self.report())).replace("{code}", &code)
    }
}

impl Part<'_> {
    fn never(&self) -> bool {
        self.calls == 0
    }
}

/// What the tests ran of one function, or nothing if it is not asked about.
fn part<'c>(checked: &Checked, at: usize, counted: &'c Counted, changed: Option<&Changed>, tests: impl Fn(usize) -> usize) -> Option<Part<'c>> {
    let world = &checked.world;
    let info = &world.functions[counted.function];
    let mut lines: BTreeMap<usize, usize> = BTreeMap::new();
    for (at, place) in counted.places.iter().enumerate().filter(|(_, place)| place.what == What::Line) {
        let known = lines.entry(world.files.line(place.span)).or_default();
        *known = tests(at).max(*known);
    }
    let mut spans: Vec<(Span, bool)> = Vec::new();
    let mut ways = Vec::new();
    // A line that did not run has no way that did.
    let ran = |line: usize| lines.range(..=line).next_back().is_none_or(|(_, tests)| *tests > 0);
    for (at, place) in counted.places.iter().enumerate().filter(|(_, place)| !matches!(place.what, What::Line | What::Entry)) {
        let line = world.files.line(place.span);
        let key = (place.span, place.what == What::Case);
        let of = spans.iter().position(|known| *known == key).unwrap_or_else(|| {
            spans.push(key);
            spans.len() - 1
        });
        let first = place.first.map(|first| world.files.line(first));
        ways.push(Way { what: place.what, line, of, tests: tests(at), implied: !ran(line) || first.is_some_and(|first| lines.get(&first) == Some(&0)) });
    }
    if let Some(changed) = changed {
        let head = world.files.line(info.tree.name.span);
        let body = info.tree.body.span;
        let last = world.files.0[info.file].place(body.end as usize).0;
        // What stands on several lines counts at the first of them.
        let ours: BTreeSet<usize> = changed.lines(info.file, head, last).filter_map(|line| lines.range(..=line).next_back().map(|(line, _)| *line)).collect();
        let owner: BTreeMap<usize, Option<usize>> = ways.iter().map(|way| (way.line, lines.range(..=way.line).next_back().map(|(line, _)| *line))).collect();
        ways.retain(|way| owner[&way.line].is_some_and(|line| ours.contains(&line)));
        lines.retain(|line, _| ours.contains(line));
        if lines.is_empty() {
            return None;
        }
    }
    let keeps = info.tree.keeps.iter().filter_map(|name| promise(world.trees, info.file, &name.text)).map(|(_, promise)| world.promise(promise)).collect();
    let untested = info.tree.untested.as_ref().map(|why| world.why(why));
    Some(Part { at, file: info.file, title: format!("{} {}", word(info.tree.role), info.name), name: info.tree.name.span, keeps, untested, calls: tests(0), lines, ways, counted })
}

/// What to say of a way that no test went.
fn never(what: What) -> &'static str {
    match what {
        What::Then => "never true",
        What::Otherwise => "never false",
        What::Case => "never this case",
        What::There => "never a value before else",
        What::Missing => "never the value after else",
        What::First => "never settled by its first part",
        What::Second => "never got to its second part",
        What::Well => "never without an error to pass on",
        What::Failed => "never an error to pass on",
        What::Entry | What::Line => "never run",
    }
}

fn safe(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
