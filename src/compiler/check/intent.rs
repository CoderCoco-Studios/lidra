//! What a program is for, and which code and tests stand behind it.

use crate::compiler::check::checker::{self, Checked};
use crate::compiler::check::tests::places::{word, Counted};
use crate::compiler::check::tests::stands::leaned_on;
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::{File, ItemKind, Module, Promise, Reasons, Role, State};
use crate::compiler::check::typed::FunctionId;
use crate::compiler::check::world::{FunctionInfo, ViewMemory};
use std::collections::BTreeSet;

/// The files of a program, without Lidra's own library and the packages that it uses.
fn files<'c>(checked: &'c Checked) -> impl Iterator<Item = usize> + 'c {
    (1..checked.world.trees.len()).filter(|file| checked.world.trees[*file].module.is_some() && checked.world.trees[*file].package == 0)
}

/// Every rule and choice of a file, each with the lines of the tests that prove it.
fn promises<'c>(checked: &'c Checked, file: usize) -> impl Iterator<Item = (&'c Promise, Vec<String>)> {
    checked.world.trees[file].promises().map(move |promise| (promise, proofs(checked, file, promise)))
}

fn proofs(checked: &Checked, file: usize, promise: &Promise) -> Vec<String> {
    let proves = |proves: &Option<(usize, String)>| proves.as_ref().is_some_and(|(of, name)| *of == file && *name == promise.name.text);
    let files = checked.world.files;
    let line = |span: Span| {
        let other = if span.file as usize == file { String::new() } else { format!(" of {}", files.of(span).name) };
        format!("{}{other}", files.line(span))
    };
    checked.tests.iter().filter(|test| proves(&test.proves) && test.skipped.is_none()).map(|test| line(test.span)).collect()
}

fn why(checked: &Checked, promise: &Promise) -> String {
    checked.world.promise(promise)
}

/// Whether this is a choice that stands on a value, which promises nothing to prove.
// @spec STR-086
fn on_a_value(checked: &Checked, promise: &Promise) -> bool {
    let is_value = |reasons: &&Reasons| ["const", "var", "state"].contains(&reasons.word);
    files(checked).flat_map(|file| &checked.world.trees[file].reasons).filter(is_value).any(|reasons| reasons.promises.iter().any(|own| std::ptr::eq(own, promise)))
}

/// How many rules the program has.
pub fn rules(checked: &Checked) -> usize {
    files(checked).flat_map(|file| promises(checked, file)).filter(|(promise, _)| promise.kind == "rule").count()
}

/// Where each rule without a test is, and what to say about it.
// @spec TOOL-040, TOOL-042
pub fn rules_without_a_test(checked: &Checked) -> Vec<(Span, String)> {
    let rules = files(checked).flat_map(|file| promises(checked, file)).filter(|(promise, proofs)| promise.kind == "rule" && proofs.is_empty());
    rules.map(|(promise, _)| (promise.name.span, format!("rule {} has no test", promise.name.text))).collect()
}

// @spec APP-023, COVER-001
pub fn not_proved(checked: &Checked, not_reached: &[(Span, String)]) -> String {
    let missing = files(checked).flat_map(|file| promises(checked, file)).filter(|(promise, proofs)| proofs.is_empty() && !on_a_value(checked, promise));
    let mut lines: String = missing.map(|(promise, _)| format!("\n  {}", why(checked, promise))).collect();
    let files = checked.world.files;
    lines.extend(not_reached.iter().map(|(span, what)| format!("\n  {}:{}  {what}", files.of(*span).name, files.line(*span))));
    if lines.is_empty() { lines } else { format!("\nNot proved yet:{lines}") }
}

// @spec APP-060, STR-024, FLOW-045, FLOW-061, TOG-035
pub fn intent(checked: &Checked, every: &BTreeSet<usize>, missed: &[(&Counted, &Promise)]) -> String {
    let world = &checked.world;
    let mut lines = Vec::new();
    let all: Vec<(usize, &Module)> = world
        .trees
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(_, tree)| tree.package == 0)
        .filter_map(|(file, tree)| Some((file, File::head(tree)?)))
        .collect();
    for (file, module) in all.iter().filter(|(_, module)| module.above.is_none()) {
        // Those that are in another come under it.
        under(checked, &all, *file, module, 0, every, missed, &mut lines);
    }
    let app = world.trees.iter().filter_map(|tree| tree.module.as_ref()).find(|module| !module.states.is_empty());
    if let Some(app) = app {
        lines.push(format!("app {}", app.name.text));
        remembered(checked, &app.states, None, &mut lines);
    }
    for view in world.functions.iter().filter(|function| function.memory.is_some() && world.trees[function.file].package == 0) {
        lines.push(format!("view {}", view.name));
        remembered(checked, &view.tree.states, view.memory.as_ref(), &mut lines);
    }
    // @spec BRING-012
    for view in world.functions.iter().filter(|function| function.file > 0) {
        let of = if view.file == 1 { String::new() } else { format!(" of {}", world.files.0[view.file].name) };
        for device in view.tree.brought.iter().flat_map(|brought| &brought.devices) {
            lines.push(format!("view {}{of} may use the {}: {}", view.name, world.why(&device.name), world.why(&device.why)));
        }
    }
    lines.extend(crate::compiler::check::screens::layers::owned(checked));
    let own = files(checked).next();
    for file in files(checked) {
        let of = if Some(file) == own { String::new() } else { format!(" of {}", world.files.0[file].name) };
        for function in world.functions.iter().filter(|function| function.file == file) {
            if let Some(ends) = &function.tree.ends {
                lines.push(format!("{} {} ends: {}", word(function.tree.role), function.name, world.why(ends)));
            }
            if let Some(untested) = &function.tree.untested {
                lines.push(format!("{} {} untested: {}", word(function.tree.role), function.name, world.why(untested)));
            }
        }
        for (span, words) in &checked.bugs {
            if span.file as usize == file {
                lines.push(format!("bug on line {}{of}: {words}", world.files.line(*span)));
            }
        }
        for (span, words) in checked.shares.iter().filter(|(span, _)| span.file as usize == file) {
            lines.push(format!("shared on line {}{of}: {words}", world.files.line(*span)));
        }
    }
    lines.join("\n")
}

/// The states of the app or of a view, and the actions that change them.
// @spec VIEW-115
fn remembered(checked: &Checked, states: &[State], view: Option<&ViewMemory>, lines: &mut Vec<String>) {
    let world = &checked.world;
    let written = |span: Span| world.files.written(span);
    lines.extend(states.iter().map(|state| format!("  state {}: {}", state.name.text, written(state.kind.span))));
    let of_app: Vec<FunctionId> = world.actions.iter().copied().filter(|id| world.functions[*id].view.is_none()).collect();
    for id in view.map_or(&of_app, |view| &view.actions) {
        let action = &world.functions[*id];
        let params: Vec<String> = action.tree.params.iter().map(|param| format!("{}: {}", param.name.text, param.kind.as_ref().map_or(String::new(), |kind| written(kind.span)))).collect();
        let mut line = format!("  action {}({})", action.name, params.join(", "));
        if view.is_some() && action.result.is_value() {
            let mut reached = vec![*id];
            let mut at = 0;
            while at < reached.len() {
                let next: Vec<FunctionId> = world.functions[reached[at]].calls.iter().copied().filter(|next| !reached.contains(next)).collect();
                reached.extend(next);
                at += 1;
            }
            let named: Vec<String> = of_app.iter().filter(|id| reached.contains(id)).map(|id| world.functions[*id].name.clone()).collect();
            line += &if named.is_empty() { " gives back an action of the app".to_string() } else { format!(" gives back {}", and(&named)) };
        }
        if !action.tree.keeps.is_empty() {
            let keeps: Vec<String> = action.tree.keeps.iter().map(|name| name.text.clone()).collect();
            line += &format!(" keeps {}", and(&keeps));
        }
        lines.push(line);
    }
}

/// A module or app with its goal, what stands behind it, and those that are in it.
#[allow(clippy::too_many_arguments)]
fn under(
    checked: &Checked,
    all: &[(usize, &Module)],
    file: usize,
    module: &Module,
    deep: usize,
    every: &BTreeSet<usize>,
    missed: &[(&Counted, &Promise)],
    lines: &mut Vec<String>,
) {
    let world = &checked.world;
    let is_below = |other: &Module| other.above.as_ref().is_some_and(|above| above.text == module.name.text);
    let below: Vec<&(usize, &Module)> = all.iter().filter(|(_, other)| is_below(other)).collect();
    let part = world.trees[file].module.is_some();
    // A module of another program in the folder is only here for what is under it.
    if !part && !reaches(checked, all, module) {
        return;
    }
    let space = "  ".repeat(deep);
    let goal = module.why.as_ref().map_or(String::new(), |why| format!(": {}", world.why(why)));
    lines.push(format!("{space}{} {}{goal}", module.word(), module.name.text));
    for promise in module.promises.iter().filter(|_| part) {
        lines.push(format!("{space}  {}", why(checked, promise)));
        let keeps = |function: &&FunctionInfo| {
            function.tree.keeps.iter().any(|name| checker::promise(world.trees, function.file, &name.text).is_some_and(|(_, kept)| std::ptr::eq(kept, promise)))
        };
        let mut keeping: Vec<String> = world.functions.iter().filter(keeps).map(|function| format!("{} {}", word(function.tree.role), function.name)).collect();
        for (file, tree) in world.trees.iter().enumerate() {
            for item in &tree.items {
                let ItemKind::Type(def) = &item.kind else { continue };
                if def.keeps.iter().any(|name| checker::promise(world.trees, file, &name.text).is_some_and(|(_, kept)| std::ptr::eq(kept, promise))) {
                    keeping.push(format!("type {}", def.name.text));
                }
            }
        }
        lines.push(if keeping.is_empty() { format!("{space}    no code says it keeps this") } else { format!("{space}    kept by {}", and(&keeping)) });
        proved(checked, file, promise, &space, every, missed, lines);
    }
    if part {
        for reasons in world.trees[file].reasons.iter().filter(|reasons| reasons.within.is_none()) {
            standing(checked, file, reasons, &format!("{space}  "), every, missed, lines);
        }
    }
    for (file, module) in below {
        under(checked, all, *file, module, deep + 1, every, missed, lines);
    }
}

/// What has reasons of its own, with these, and then what is inside of it.
// @spec STR-086
fn standing(checked: &Checked, file: usize, reasons: &Reasons, space: &str, every: &BTreeSet<usize>, missed: &[(&Counted, &Promise)], lines: &mut Vec<String>) {
    let world = &checked.world;
    let goal = reasons.goal.as_ref().map_or(String::new(), |goal| format!(": {}", world.why(goal)));
    lines.push(format!("{space}{} {}{goal}", reasons.word, reasons.name.text));
    for promise in &reasons.promises {
        lines.push(format!("{space}  {}", why(checked, promise)));
        if !on_a_value(checked, promise) || !proofs(checked, file, promise).is_empty() {
            proved(checked, file, promise, space, every, missed, lines);
        }
    }
    for inside in world.trees[file].reasons.iter().filter(|inside| inside.within == Some(reasons.name.span)) {
        standing(checked, file, inside, &format!("{space}  "), every, missed, lines);
    }
}

/// The tests that prove a rule or choice.
fn proved(checked: &Checked, file: usize, promise: &Promise, space: &str, every: &BTreeSet<usize>, missed: &[(&Counted, &Promise)], lines: &mut Vec<String>) {
    let tests: Vec<usize> = checked.tests.iter().enumerate().filter(|(_, test)| test.skipped.is_none() && test.proves.as_ref().is_some_and(|(of, name)| *of == file && *name == promise.name.text)).map(|(at, _)| at).collect();
    // @spec RACE-004
    let in_every = if tests.iter().any(|test| every.contains(test)) { ", in every order" } else { "" };
    let proofs = proofs(checked, file, promise);
    // @spec COVER-001, COVER-002
    let unrun: Vec<String> = missed.iter().filter(|(_, rule)| std::ptr::eq(*rule, promise)).map(|(of, _)| &checked.world.functions[of.function]).map(|of| format!("{} {}", word(of.tree.role), of.name)).collect();
    lines.push(match proofs.len() {
        _ if !unrun.is_empty() => format!("{space}    not proved: no test of it runs {}", and(&unrun)),
        0 => format!("{space}    not proved yet"),
        1 => format!("{space}    proved by the test on line {}{in_every}", proofs[0]),
        _ => format!("{space}    proved by the tests on lines {}{in_every}", and(&proofs)),
    });
    lines.extend(leaned_on(checked, &tests).into_iter().map(|line| format!("{space}      {line}")));
}

/// Whether a module of this program is somewhere under this one.
fn reaches(checked: &Checked, all: &[(usize, &Module)], module: &Module) -> bool {
    all.iter().any(|(file, other)| {
        other.above.as_ref().is_some_and(|above| above.text == module.name.text) && (checked.world.trees[*file].module.is_some() || reaches(checked, all, other))
    })
}

/// `a, b and c`
fn and(items: &[String]) -> String {
    match items {
        [before @ .., last] if !before.is_empty() => format!("{} and {last}", before.join(", ")),
        _ => items.concat(),
    }
}

/// The tests that do not run, each with its reason.
// @spec TESTLIB-030
pub fn skipped(checked: &Checked) -> String {
    let files = checked.world.files;
    let lines: String = checked.tests.iter().filter_map(|test| test.skipped.as_ref().map(|why| format!("\n  {}:{}  {why}", files.of(test.span).name, files.line(test.span)))).collect();
    if lines.is_empty() { lines } else { format!("\nSkipped:{lines}") }
}

// @spec TOOL-001, TESTLIB-040
pub fn summary(checked: &Checked, ran: usize, left_out: usize) -> String {
    let world = &checked.world;
    let count = |number: usize, what: &str| format!("{number} {what}{}", if number == 1 { "" } else { "s" });
    let tests = checked.tests.len();
    let skipped = checked.tests.iter().filter(|test| test.skipped.is_some()).count();
    let unchanged = tests - ran - skipped - left_out;
    let how = [(ran, "run"), (unchanged, "unchanged"), (skipped, "skipped"), (left_out, "left out")].iter().filter(|(count, _)| *count > 0).map(|(count, what)| format!("{count} {what}")).collect::<Vec<_>>();
    let how = if unchanged > 0 && unchanged == tests { " (unchanged)".to_string() } else if how.is_empty() { String::new() } else { format!(" ({})", how.join(", ")) };
    let of = |role: Role| world.functions.iter().filter(|function| function.file > 0 && world.trees[function.file].library.is_none() && world.trees[function.file].package == 0 && function.tree.role == role).count();
    let apps = files(checked).filter(|file| world.trees[*file].module.as_ref().is_some_and(|module| module.app)).count();
    let modules = files(checked).count() - apps;
    let mut parts = Vec::new();
    if apps > 0 {
        parts.push(count(apps, "app"));
    }
    if modules > 0 {
        parts.push(count(modules, "module"));
    }
    parts.push(count(of(Role::Function), "function"));
    if world.app.is_some() {
        parts.push(count(of(Role::Action), "action"));
    }
    if of(Role::View) > 0 {
        parts.push(count(of(Role::View), "view"));
    }
    format!("OK: {}, {}{how}", parts.join(", "), count(tests, "test"))
}
