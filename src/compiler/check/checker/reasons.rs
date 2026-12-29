//! Checks goals, rules and choices, and adds them to what is reported.

use super::*;

impl<'a> Checker<'a> {
    // @spec LANG-003, LANG-004, LANG-010, LANG-011, LANG-012, APP-021, STR-002, STR-020, STR-021
    pub(super) fn intent(&mut self) {
        let trees = self.world.trees;
        let mut goals: HashMap<(usize, &str), usize> = HashMap::new();
        for (file, tree) in trees.iter().enumerate().skip(1) {
            let Some(module) = &tree.module else { continue };
            let mut promises: HashMap<&str, &str> = HashMap::new();
            for goal in &tree.goals {
                self.case_of("a goal", &goal.name, true);
                if let Some(earlier) = goals.get(&(tree.package, goal.name.text.as_str())) {
                    let place = if *earlier == file { String::new() } else { format!(" in {}", self.world.files.0[*earlier].name) };
                    self.report(goal.name.span, format!("there is already a goal called {}{place}", goal.name.text));
                } else {
                    goals.insert((tree.package, &goal.name.text), file);
                    let above = |other: &&tree::Goal| other.above.as_ref().is_some_and(|above| above.text == goal.name.text);
                    if goal.name.text != module.goal.text && !trees.iter().filter(|other| other.package == tree.package).flat_map(|tree| &tree.goals).any(|other| above(&other)) {
                        self.report(goal.name.span, format!("no code uses goal {}", goal.name.text));
                    }
                }
                self.is_reason(&goal.why, &format!("goal {}", goal.name.text));
            }
            for reasons in &tree.reasons {
                if let Some(goal) = &reasons.goal {
                    self.is_reason(goal, &format!("the goal of {}", reasons.name.text));
                }
            }
            // @spec STR-084
            for promise in tree.promises() {
                let name = &promise.name;
                self.case_of(&format!("a {}", promise.kind), name, false);
                if let Some(earlier) = promises.get(name.text.as_str()) {
                    self.report(name.span, format!("there is already a {earlier} called {}", name.text));
                }
                promises.entry(&name.text).or_insert(promise.kind);
                self.is_reason(&promise.why, &format!("{} {}", promise.kind, name.text));
            }
            self.case_of(if module.app { "an app" } else { "a module" }, &module.name, true);
            let wanted = format!("{}.lid", file_for(&module.name.text));
            if self.world.files.0[file].name.rsplit('/').next() != Some(&wanted) {
                self.report(module.name.span, format!("this file holds {}, so its name should be {wanted}", module.name.text));
            }
            if !tree.goals.iter().any(|goal| goal.name.text == module.goal.text) {
                let problem = Problem::new(module.goal.span, format!("there is no goal called {}", module.goal.text));
                self.problems.push(problem.suggest(&module.goal.text, tree.goals.iter().map(|goal| goal.name.text.as_str())));
            }
        }
        for tree in trees.iter().skip(1).filter(|tree| tree.module.is_some()) {
            tree.goals.iter().for_each(|goal| self.goal_above(goal, tree.package));
        }
    }

    /// Follows the goals above one, which must exist and never come back to it.
    pub(super) fn goal_above(&mut self, goal: &tree::Goal, package: usize) {
        let Some(above) = &goal.above else { return };
        let goals: Vec<&tree::Goal> = self.world.trees.iter().skip(1).filter(|tree| tree.package == package).flat_map(|tree| &tree.goals).collect();
        let mut seen = vec![goal.name.text.as_str()];
        let mut next = Some(above);
        while let Some(at) = next {
            if at.text == goal.name.text {
                self.report(above.span, format!("goal {} would be inside itself, through {}", goal.name.text, above.text));
                return;
            }
            if seen.contains(&at.text.as_str()) {
                return;
            }
            seen.push(&at.text);
            let found = goals.iter().find(|other| other.name.text == at.text);
            if found.is_none() && std::ptr::eq(at, above) {
                let problem = Problem::new(above.span, format!("there is no goal called {} in this folder", above.text));
                self.problems.push(problem.suggest(&above.text, goals.iter().map(|goal| goal.name.text.as_str())));
            }
            next = found.and_then(|found| found.above.as_ref());
        }
    }

    /// Checks that words give a reason: something, with nothing to insert.
    pub fn is_reason(&mut self, words: &tree::Words, of: &str) {
        if words.is_empty() {
            self.report(words.span, format!("{of} does not say why"));
        }
        for part in &words.parts {
            if let tree::Part::Insert(expr) = part {
                self.report(expr.span, "a reason is only words, so it has nothing to insert. For a plain brace, write \\{");
            }
        }
    }

    // @spec COVER-025
    pub(super) fn is_untested(&mut self, tree: &tree::Function, why: &tree::Words, mock: bool) {
        let name = &tree.name.text;
        self.is_reason(why, &format!("untested, under {name},"));
        if tree.test || mock {
            self.report(why.span, format!("{name} is only for tests, which are not counted, so it takes no untested"));
        }
        let rule = tree.keeps.iter().find(|name| promise(self.world.trees, self.file, &name.text).is_some_and(|(_, promise)| promise.kind == "rule"));
        if let Some(rule) = rule {
            self.report(why.span, format!("{name} keeps the rule {}, so a test has to run it", rule.text));
        }
    }

    /// The reasons that a function or type keeps: its goal, then its rules and choices.
    pub fn kept(&mut self, of: &Name, keeps: &[Name]) -> Vec<String> {
        // @spec STR-083
        for name in keeps {
            let Some((file, promise)) = promise(self.world.trees, self.file, &name.text) else { continue };
            let on = self.world.trees[file].reasons.iter().find(|on| on.promises.iter().any(|own| own.name.span == promise.name.span));
            if let Some(on) = on.filter(|on| on.name.span != of.span) {
                self.report(name.span, format!("{} stands on {}. A reason that more than one keeps goes at the top of the file", name.text, on.name.text));
            }
        }
        let mut reasons = self.world.goal_of(self.file, of);
        reasons.extend(self.reasons(keeps));
        reasons
    }

    /// The words of the rules and choices with these names. Reports the ones that do not exist.
    // @spec APP-022, STR-022
    pub fn reasons(&mut self, names: &[Name]) -> Vec<String> {
        let mut reasons = Vec::new();
        for name in names {
            if let Some((_, promise)) = promise(self.world.trees, self.file, &name.text) {
                reasons.push(self.world.promise(promise));
                continue;
            }
            if let Some((above, _)) = name.text.split_once('.') {
                if self.world.trees.iter().skip(1).filter(|tree| tree.package == self.world.trees[self.file].package).flat_map(|tree| &tree.goals).any(|goal| goal.name.text == above) && !is_above(self.world.trees, self.file, above) {
                    self.report(name.span, format!("{above} is not a goal above this file's own, so its rules are not kept here"));
                    continue;
                }
            }
            let known = self.world.trees[home(self.world.trees, self.file)].promises().map(|promise| promise.name.text.as_str());
            let problem = Problem::new(name.span, format!("there is no rule or choice called {}", name.text)).suggest(&name.text, known);
            self.problems.push(problem);
        }
        reasons
    }

    /// Adds these reasons to every problem found since there were this many.
    pub fn because(&mut self, before: usize, reasons: &[String]) {
        for problem in &mut self.problems[before..] {
            reasons.iter().for_each(|reason| problem.because(reason));
        }
    }
}
