//! Checks goals, rules and choices, and adds them to what is reported.

use super::*;

impl<'a> Checker<'a> {
    // @spec LANG-003, LANG-004, LANG-011, LANG-012, APP-021, STR-002, STR-020
    pub(super) fn intent(&mut self) {
        let trees = self.world.trees;
        for (file, tree) in trees.iter().enumerate().skip(1) {
            let Some(module) = &tree.module else { continue };
            let before = self.problems.len();
            self.case_of(if module.app { "an app" } else { "a module" }, &module.name, true);
            let wanted = format!("{}.lid", file_for(&module.name.text));
            if self.world.files.0[file].name.rsplit('/').next() != Some(&wanted) {
                self.report(module.name.span, format!("this file holds {}, so its name should be {wanted}", module.name.text));
            }
            if let Some(why) = &module.why {
                self.is_reason(why, &format!("{} {}", module.word(), module.name.text));
            }
            self.module_above(module, tree.package);
            let is_above = |other: &tree::File| {
                let above = other.head().and_then(|head| head.above.as_ref());
                other.package == tree.package && above.is_some_and(|above| above.text == module.name.text)
            };
            if self.problems.len() == before && tree.is_bare() && !trees.iter().skip(1).any(is_above) {
                self.report(module.name.span, format!("{} holds no code, and no other module is in it", module.name.text));
            }
            for reasons in &tree.reasons {
                if let Some(goal) = &reasons.goal {
                    self.is_reason(goal, &format!("the goal of {}", reasons.name.text));
                }
            }
            // @spec STR-084
            let mut promises: HashMap<&str, &str> = HashMap::new();
            for promise in tree.promises() {
                let name = &promise.name;
                self.case_of(&format!("a {}", promise.kind), name, false);
                if let Some(earlier) = promises.get(name.text.as_str()) {
                    self.report(name.span, format!("there is already a {earlier} called {}", name.text));
                }
                promises.entry(&name.text).or_insert(promise.kind);
                self.is_reason(&promise.why, &format!("{} {}", promise.kind, name.text));
            }
        }
    }

    /// Follows the modules above one, which must exist and never come back to it.
    fn module_above(&mut self, module: &tree::Module, package: usize) {
        let Some(above) = &module.above else { return };
        let modules: Vec<&tree::Module> = self
            .world
            .trees
            .iter()
            .skip(1)
            .filter(|tree| tree.package == package)
            .filter_map(tree::File::head)
            .collect();
        let mut seen = vec![module.name.text.as_str()];
        let mut next = Some(above);
        while let Some(at) = next {
            if at.text == module.name.text {
                let through = if above.text == module.name.text { String::new() } else { format!(", through {}", above.text) };
                self.report(above.span, format!("{} would be in itself{through}", module.name.text));
                return;
            }
            if seen.contains(&at.text.as_str()) {
                return;
            }
            seen.push(&at.text);
            let found = modules.iter().find(|other| other.name.text == at.text);
            if found.is_none() && std::ptr::eq(at, above) {
                let problem = Problem::new(above.span, format!("there is no module or app called {} in this folder", above.text));
                let others = modules.iter().map(|other| other.name.text.as_str()).filter(|name| *name != module.name.text);
                self.problems.push(problem.suggest(&above.text, others));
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
                let trees = self.world.trees;
                let is_known = trees
                    .iter()
                    .skip(1)
                    .filter(|tree| tree.package == trees[self.file].package)
                    .filter_map(tree::File::head)
                    .any(|module| module.name.text == above);
                if is_known && !is_above(trees, self.file, above) {
                    self.report(name.span, format!("this file is not in {above}, so its rules are not kept here"));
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
