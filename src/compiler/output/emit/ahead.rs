//! The runtime that is built once, ahead of the programs that use it.

use super::*;
use crate::compiler::ast::reader;
use crate::compiler::ast::source::{File, Files};
use crate::compiler::check::checker;
use crate::compiler::output::llvm::ready::{Library, Made, Ready};
use std::collections::BTreeSet;

/// A program with nothing of its own, for which the whole runtime is made.
const PLAIN: &str = "goal Plain \"Hold the runtime.\"\nmodule Plain for Plain\n\nfn main(terminal: system.Terminal) {}\n";

/// What takes the place of a compiler's own files where the tool links.
const START: &str = include_str!("../../../library/native/core/start.c");

impl Emitter<'_> {
    /// The runtime for programs such as this one.
    // @spec LLVM-020
    pub(super) fn ahead(&self, defines: &str, purpose: &Purpose, library: Library) -> Result<Ready, String> {
        // It can have tasks and share lists, and a program without them links nothing of theirs.
        let defines = &format!("{defines}{TASKS}{SHARES}");
        let purpose = Purpose { tasks: true, shows: None, ..purpose.clone() };
        let sections: String = self.written.runtime().collect::<BTreeSet<_>>().into_iter().collect();
        Ready::of(&[defines, if purpose.wasm { "wasm" } else { "" }, BASE, START, &sections], !self.libraries.linked().is_empty(), library, || {
            let core = &self.world.files.0[0];
            let files = Files(vec![core.clone(), File::new("plain.lid".into(), PLAIN.into())]);
            let trees: Vec<_> = files.0.iter().enumerate().map(|(at, file)| reader::read(&file.text, at, at == 0).0).collect();
            let (checked, _) = checker::check(&files, &trees);
            let libraries = Libraries::default();
            let mut plain = Emitter::new(&checked.world, &[self.maker.purposes.first().cloned(), None], &libraries);
            plain.written.takes_after(&self.written);
            plain.runtime_of(defines, purpose)
        })
    }

    /// The whole runtime, in C and in LLVM's form, with what each program fills in.
    fn runtime_of(&mut self, defines: &str, purpose: Purpose) -> Made {
        for given in ["Terminal", "Screen", "Agents"] {
            self.main_of_test(given);
        }
        self.main_of_program();
        self.seen(vec![]);
        self.put("one_test", code::Item::Function(Function::new(None, vec![(code::Of::Int, "number".into())], vec![])));
        self.put("whole_program", code::Item::Function(Function::new(Some(code::Of::Small), vec![], vec![code::give(0)])));
        let mut open: HashSet<String> = self.maker.shapes.items.changed.iter().cloned().collect();
        self.maker.shapes.library_names();
        (0..self.world.errors.len()).for_each(|id| {
            self.maker.error(id);
        });
        let library = self.maker.library_functions();
        self.maker.work();
        let names = self.written.names();
        let order = self.reach(names.into_iter().chain(library.iter().map(String::as_str)));
        // Each program has its own actions, and its own values that its views remember.
        let known = &self.world.known;
        let each = [known.action, known.memory].map(|id| format!("_{}", self.world.types[id].name));
        open.extend(order.iter().filter(|name| each.iter().any(|end| name.strip_suffix(end.as_str()).is_some_and(|part| !part.contains('_') || part.starts_with("json_")) || name.starts_with("action_"))).cloned());
        let own = Around::default().own;
        let joined = self.joined("", &order, purpose, Built::Ahead(&open));
        let c = self.runtime_in_c(defines, "", own, &order, &joined);
        let holds = joined.has.into_iter().filter(|name| !open.contains(name)).map(|name| (name.clone(), self.told(&name, NO_TEST))).collect();
        Made { c: c + START, llvm: joined.program, holds, open }
    }
}
