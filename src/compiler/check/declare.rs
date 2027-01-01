//! Finds everything the files declare, before any code is checked.

use crate::compiler::check::checker::{home, Checker};
use crate::compiler::ast::problem::{closest, Problem};
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::{self, ItemKind, Name, SYSTEM, Role, TypeDefKind, TypeRef, TypeRefKind};
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use std::path::{Component, Path};
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

impl<'a> Checker<'a> {
    // @spec LANG-003, LANG-004, LANG-005, STR-004, STR-005, STR-006, STR-007, STR-008
    pub fn declare(&mut self) {
        let trees = self.world.trees;
        for (file, tree) in trees.iter().enumerate() {
            self.world.names.push(HashMap::new());
            self.world.cases.push(HashMap::new());
            if let Some(module) = tree.module.as_ref().filter(|module| module.app) {
                self.declare_app(file, module);
            }
            for item in &tree.items {
                self.declare_name(file, item);
            }
            if file == 0 {
                self.know_library();
            }
        }
        for (file, tree) in trees.iter().enumerate().skip(1) {
            if tree.home.is_none() {
                self.imports(file, tree);
            }
        }
        for (file, tree) in trees.iter().enumerate() {
            let Some(home) = tree.home else { continue };
            self.names_of_home(file, home, tree);
            self.imports(file, tree);
        }
        for (file, tree) in trees.iter().enumerate() {
            let Some(renamed) = &tree.renamed else { continue };
            let types: Vec<(String, Meaning)> = self.world.names[renamed.typings].iter().filter(|(_, meaning)| matches!(meaning, Meaning::Type(_))).map(|(name, meaning)| (name.clone(), *meaning)).collect();
            self.world.names[file].extend(types);
            for error in &renamed.errors {
                self.file = renamed.importer;
                if self.error_named(error).is_some() {
                    if let Some(meaning) = self.meaning(&error.text) {
                        self.world.names[file].insert(error.text.clone(), meaning);
                    }
                }
            }
        }
        self.import_circles();
        for (file, tree) in trees.iter().enumerate() {
            self.declare_types(file, tree);
        }
        self.parts();
        for file in 0..trees.len() {
            self.see_cases(file);
        }
        for id in 0..self.world.types.len() {
            self.endless_type(id);
        }
        for id in 0..self.world.functions.len() {
            self.declare_function(id);
        }
        self.declare_views();
    }

    fn declare_app(&mut self, file: usize, module: &'a tree::Module) {
        if self.world.app.is_some() {
            let first = &self.world.files.0[self.world.app.map_or(0, |app| app.file)].name;
            self.report(module.span, format!("a program has one app, and {first} already holds it"));
            return;
        }
        let info = |name: &Name, kind: TypeKind| TypeInfo { name: name.text.clone(), file, span: name.span, generics: vec![], kind, why: None, parts: vec![], rules: vec![] };
        let state = self.world.types.len();
        self.world.types.push(info(&module.name, TypeKind::Record(vec![])));
        self.world.app = Some(App { file, state, action: self.world.known.action });
        if self.world.library(&module.name.text).is_some_and(|meaning| self.world.is_fixed(meaning)) || is_basic(&module.name.text) {
            self.report(module.name.span, format!("there is already a type called {}", module.name.text));
        }
        self.world.names[file].insert(module.name.text.clone(), Meaning::Type(state));
    }

    fn declare_name(&mut self, file: usize, item: &'a tree::Item) {
        let (name, meaning, what) = match &item.kind {
            ItemKind::Type(def) => {
                let kind = match &def.kind {
                    TypeDefKind::Record(_) => TypeKind::Record(vec![]),
                    TypeDefKind::Cases(_) => TypeKind::Cases(vec![]),
                    TypeDefKind::Named { .. } => TypeKind::Named(Type::Wrong),
                    TypeDefKind::Native => TypeKind::Native,
                };
                let why = if let TypeDefKind::Named { why, .. } = &def.kind { why.as_ref() } else { None };
                self.world.types.push(TypeInfo { name: def.name.text.clone(), file, span: def.name.span, generics: vec![], kind, why, parts: vec![], rules: vec![] });
                (&def.name, Meaning::Type(self.world.types.len() - 1), "a type")
            }
            ItemKind::Error(def) => {
                self.world.errors.push(ErrorInfo { name: def.name.text.clone(), file, span: def.name.span, fields: vec![], words: &def.words, code: Code::default() });
                (&def.name, Meaning::Error(self.world.errors.len() - 1), "an error")
            }
            ItemKind::Function(tree) => {
                let id = self.new_function(file, tree, None);
                if !tree.states.is_empty() || !tree.actions.is_empty() {
                    self.world.types.push(TypeInfo { name: format!("{}__states", tree.name.text), file, span: tree.name.span, generics: vec![], kind: TypeKind::Record(vec![]), why: None, parts: vec![], rules: vec![] });
                    let state = self.world.types.len() - 1;
                    let actions = tree.actions.iter().map(|action| self.new_function(file, action, Some(id))).collect();
                    self.world.functions[id].memory = Some(ViewMemory { state, start: vec![], case: 0, actions });
                }
                let what = match tree.role {
                    Role::Function => "a function",
                    Role::Action => "an action",
                    Role::View => "a view",
                };
                if let Some((TypeRef { kind: TypeRefKind::Named { name, .. }, .. }, _)) = &tree.on {
                    self.world.methods.entry((owner_in(file, name), tree.name.text.clone())).or_default().push(id);
                    return;
                }
                if let Some((owner, _)) = &tree.of {
                    self.world.methods.entry((format!("{}.", owner_in(file, owner)), tree.name.text.clone())).or_default().push(id);
                    return;
                }
                (&tree.name, Meaning::Function(id), what)
            }
            ItemKind::Const(tree) => {
                let of = Type::Wrong;
                self.world.consts.push(ConstInfo { name: tree.name.text.clone(), file, span: tree.name.span, tree, of, code: Code::default(), calls: vec![], state: ConstState::Waiting });
                (&tree.name, Meaning::Const(self.world.consts.len() - 1), "a const")
            }
            ItemKind::Mock(tree) => {
                let info = |name: String| TypeInfo { name, file, span: tree.name.span, generics: vec![], kind: TypeKind::Record(vec![]), why: None, parts: vec![], rules: vec![] };
                self.world.types.push(info(tree.name.text.clone()));
                self.world.types.push(info(format!("{}__states", tree.name.text)));
                let of = self.world.types.len() - 2;
                let mut actions = Vec::new();
                for action in &tree.actions {
                    let id = self.new_function(file, &action.function, None);
                    self.world.functions[id].mock = Some(self.world.mocks.len());
                    actions.push(id);
                }
                self.world.mocks.push(MockInfo { tree, file, of, state: of + 1, start: vec![], actions, does: vec![] });
                (&tree.name, Meaning::Type(of), "a mock")
            }
            ItemKind::Test(_) => {
                if let Some(export) = item.export {
                    self.report(export, "a test is not something another file can use, so it is not exported");
                }
                return;
            }
        };
        if let (Some(export), ItemKind::Function(tree)) = (item.export, &item.kind) {
            if tree.role == Role::Action {
                self.report(export, "an action belongs to its app, so it is not exported");
            }
        }
        let capital = matches!(meaning, Meaning::Type(_) | Meaning::Error(_)) || what == "a view";
        self.case_of(what, name, capital);
        if file == 0 && item.export.is_some() {
            self.world.shown.insert(name.text.clone());
        }
        self.not_system(file, name);
        if file > 0 && (self.world.library(&name.text).is_some_and(|meaning| self.world.is_fixed(meaning)) || is_basic(&name.text)) {
            let already = self.world.library(&name.text).map_or("a type", |meaning| self.what(meaning));
            self.report(name.span, format!("Lidra already has {already} called {}", name.text));
            return;
        }
        if let Some(earlier) = self.world.names[file].get(&name.text) {
            let earlier = self.what(*earlier);
            self.report(name.span, format!("there is already {earlier} called {}", name.text));
            return;
        }
        if file > 0 && self.state_named(file, &name.text) {
            self.report(name.span, format!("there is already a state called {}", name.text));
        }
        self.world.names[file].insert(name.text.clone(), meaning);
    }

    pub fn new_function(&mut self, file: usize, tree: &'a tree::Function, view: Option<FunctionId>) -> FunctionId {
        self.world.functions.push(FunctionInfo {
            name: tree.name.text.clone(),
            file,
            tree,
            generics: vec![],
            params: vec![],
            result: Type::Nothing,
            fails: Fails::new(),
            calls: vec![],
            meets: vec![],
            view,
            code: Code::default(),
            memory: None,
            mock: None,
        });
        self.world.functions.len() - 1
    }

    pub fn state_named(&self, file: usize, name: &str) -> bool {
        self.world.trees[home(self.world.trees, file)].module.as_ref().is_some_and(|module| module.states.iter().any(|state| state.name.text == name))
    }

    pub fn what(&self, meaning: Meaning) -> &'static str {
        match meaning {
            Meaning::Type(_) => "a type",
            Meaning::Error(_) => "an error",
            Meaning::Const(_) => "a const",
            Meaning::Packed(_) => "a packed file",
            Meaning::Function(id) => match self.world.functions[id].tree.role {
                Role::Function => "a function",
                Role::Action => "an action",
                Role::View => "a view",
            },
        }
    }

    /// Checks whether a name starts with the right kind of letter.
    pub fn case_of(&mut self, what: &str, name: &Name, capital: bool) {
        if name.text.starts_with(|first: char| first.is_ascii_uppercase()) == capital && !name.text.starts_with('_') {
            return;
        }
        let kind = if capital { "a capital" } else { "a small letter" };
        self.report(name.span, format!("{what}'s name starts with {kind}: {}", name.text));
    }

    /// Reports something of a program that is called `system`.
    // @spec ACCESS-003
    pub fn not_system(&mut self, file: usize, name: &Name) {
        if name.text == SYSTEM && self.world.is_own(file) {
            self.report(name.span, "system is where access comes from, so nothing else is called that");
        }
    }

    fn know_library(&mut self) {
        let names = &self.world.names[0];
        let of_type = |name: &str| if let Some(Meaning::Type(id)) = names.get(name) { *id } else { usize::MAX };
        let error = |name: &str| if let Some(Meaning::Error(id)) = names.get(name) { *id } else { usize::MAX };
        self.world.known = Known {
            option: of_type("Option"),
            list: of_type("List"),
            map: of_type("Map"),
            set: of_type("Set"),
            bytes: of_type("Bytes"),
            terminal: of_type("Terminal"),
            queue: of_type("Queue"),
            locked: of_type("Locked"),
            pool: of_type("Pool"),
            reference: of_type("Ref"),
            view: of_type("View"),
            action: of_type("Action"),
            memory: of_type("Memory"),
            screen: of_type("Screen"),
            agents: of_type("Agents"),
            duration: of_type("Duration"),
            time: of_type("Time"),
            date: of_type("Date"),
            time_of_day: of_type("TimeOfDay"),
            zoned_time: of_type("ZonedTime"),
            period: of_type("Period"),
            year_month: of_type("YearMonth"),
            month_day: of_type("MonthDay"),
            year_week: of_type("YearWeek"),
            local_time: of_type("LocalTime"),
            json: of_type("Json"),
            recording: of_type("Recording"),
            divide_by_zero: error("DivideByZero"),
            not_a_number: error("NotANumber"),
            too_big: error("TooBig"),
        };
    }

    /// Gives a file beside the code a name.
    // @spec LOOK-030, LOOK-031
    fn pack(&mut self, file: usize, import: &'a tree::Import, words: &'a tree::Words) {
        const KINDS: [&str; 18] = ["png", "jpg", "jpeg", "gif", "webp", "svg", "ttf", "otf", "woff2", "mp4", "webm", "mp3", "wav", "ogg", "vtt", "wgsl", "lottie", "riv"];
        let name = self.world.why(words);
        let path = Path::new(&name);
        let whole = self.world.files.0[file].folder.join(path);
        let kind = path.extension().map(|kind| kind.to_string_lossy().to_lowercase());
        if path.components().any(|part| !matches!(part, Component::Normal(_) | Component::CurDir)) {
            self.report(import.span, format!("{name} is outside the program's folder, so it cannot be packed"));
        } else if !whole.is_file() {
            self.report(import.span, format!("there is no file {name} to pack"));
        } else if !kind.is_some_and(|kind| KINDS.contains(&kind.as_str())) {
            self.problems.push(Problem::new(import.span, format!("{name} is of a kind that Lidra does not know")).note(format!("it knows {}", KINDS.join(", "))));
        }
        let at = self.world.packed.iter().position(|known| *known == whole).unwrap_or_else(|| {
            self.world.packed.push(whole);
            self.world.packed.len() - 1
        });
        for (name, other) in &import.names {
            let here = other.as_ref().unwrap_or(name);
            self.case_of("a packed file", here, false);
            if let Some(earlier) = self.world.names[file].get(&here.text) {
                let earlier = self.what(*earlier);
                self.report(here.span, format!("there is already {earlier} called {}", here.text));
                continue;
            }
            self.world.names[file].insert(here.text.clone(), Meaning::Packed(at));
            self.imported.push((file, here.clone(), false));
        }
    }

    fn imports(&mut self, file: usize, tree: &'a tree::File) {
        for import in &tree.imports {
            let module = match &import.from {
                tree::From::Module(module) => module,
                tree::From::Tests(module) => {
                    if let Some(from) = self.world.trees.iter().position(|other| other.tests_of.as_ref().is_some_and(|other| other.text == module.text)) {
                        self.import_names(file, tree, import, from, &module.text);
                    }
                    continue;
                }
                tree::From::Packed(words) => {
                    self.pack(file, import, words);
                    continue;
                }
                tree::From::Library { .. } => {
                    self.library_import(file, import, tree);
                    continue;
                }
                // @spec PUB-011
                tree::From::Package { name, goal, file: from, .. } => {
                    self.goal_of_import(goal, tree);
                    let Some(from) = *from else { continue };
                    if self.world.trees[from].module.as_ref().is_some_and(|module| module.app) {
                        self.report(import.span, format!("{name} is an app, and nothing is imported from an app"));
                        continue;
                    }
                    self.import_names(file, tree, import, from, name);
                    continue;
                }
            };
            let from = self.world.trees.iter().position(|other| other.package == tree.package && other.module.as_ref().is_some_and(|other| other.name.text == module.text));
            // Reading the files has already reported a module that is not there.
            let Some(from) = from.filter(|from| *from > 0) else { continue };
            if self.world.trees[from].module.as_ref().is_some_and(|module| module.app) {
                self.report(import.span, format!("{} is an app, and nothing is imported from an app", module.text));
                continue;
            }
            self.import_names(file, tree, import, from, &module.text);
        }
    }

    /// Lets a tests file use every name of its program's file.
    // @spec TEST-003
    fn names_of_home(&mut self, file: usize, home: usize, tree: &'a tree::File) {
        for (name, meaning) in self.world.names[home].clone() {
            if self.world.names[file].contains_key(&name) {
                let span = tree.items.iter().filter_map(declared).find(|own| own.text == name).map_or(Span::default(), |own| own.span);
                let of = &self.world.files.0[home].name;
                self.report(span, format!("there is already {} called {name} in {of}", self.what(meaning)));
            }
            self.world.names[file].insert(name, meaning);
        }
    }

    // @spec IMP-016
    fn goal_of_import(&mut self, goal: &tree::Name, tree: &tree::File) {
        if !tree.goals.iter().any(|known| known.name.text == goal.text) {
            let problem = Problem::new(goal.span, format!("there is no goal called {}", goal.text));
            self.problems.push(problem.suggest(&goal.text, tree.goals.iter().map(|goal| goal.name.text.as_str())));
        }
    }

    // @spec IMP-016
    fn library_import(&mut self, file: usize, import: &'a tree::Import, tree: &'a tree::File) {
        let tree::From::Library { library, goal, .. } = &import.from else { return };
        if tree.library.is_none() {
            self.goal_of_import(goal, tree);
        }
        let Some(from) = self.world.trees.iter().position(|other| other.library.as_ref() == Some(library)) else { return };
        self.import_names(file, tree, import, from, &library.name);
    }

    fn import_names(&mut self, file: usize, tree: &'a tree::File, import: &'a tree::Import, from: usize, module: &str) {
        {
            for (name, other) in &import.names {
                let own = self.world.renamed(file, from).and_then(|own| self.world.names[own].get(&name.text));
                let Some(meaning) = own.or_else(|| self.world.names[from].get(&name.text)).copied() else {
                    let known: Vec<String> = self.world.names[from].keys().cloned().collect();
                    let problem = Problem::new(name.span, format!("{module} has nothing called {}", name.text));
                    self.problems.push(problem.suggest(&name.text, known.iter().map(String::as_str)));
                    continue;
                };
                let exported = self.world.trees[from].items.iter().any(|item| item.export.is_some() && declared(item).is_some_and(|known| known.text == name.text));
                if !exported && self.world.trees[from].home.is_some() {
                    self.report(name.span, format!("the tests for {module} keep {} to themselves. Put export before it there", name.text));
                    continue;
                }
                if !exported && self.world.trees[from].package != tree.package {
                    self.report(name.span, format!("{module} keeps {} to itself", name.text));
                    continue;
                }
                if !exported {
                    self.report(name.span, format!("{module} keeps {} to itself. Put export before it there", name.text));
                    continue;
                }
                let here = other.as_ref().unwrap_or(name);
                if self.world.names[file].contains_key(&here.text) {
                    // What this file declares itself keeps its name.
                    let imported = self.imported.iter().find(|(in_file, known, _)| *in_file == file && known.text == here.text);
                    let problem = if let Some((_, first, _)) = imported {
                        Problem::new(here.span, format!("{} is already imported on line {}", here.text, self.world.files.line(first.span)))
                    } else {
                        let own = tree.items.iter().filter_map(declared).find(|own| own.text == here.text).map_or(here.span, |own| own.span);
                        Problem::new(own, format!("{} is already imported on line {}", here.text, self.world.files.line(here.span)))
                    };
                    self.problems.push(problem.note(format!("try: import {} as another_name from {module}", name.text)));
                    continue;
                }
                if other.is_some() {
                    let capital = name.text.starts_with(|first: char| first.is_ascii_uppercase());
                    let what = self.what(meaning);
                    self.case_of(what, here, capital);
                }
                self.world.names[file].insert(here.text.clone(), meaning);
                self.imported.push((file, here.clone(), false));
            }
        }
    }

    /// Reports files that import each other in a circle, at the first of each circle.
    // @spec STR-010
    fn import_circles(&mut self) {
        let trees = self.world.trees;
        let holds = |package: usize, name: &str| trees.iter().skip(1).position(|tree| tree.package == package && tree.module.as_ref().is_some_and(|module| module.name.text == name)).map(|at| at + 1);
        let next = |file: usize| -> Vec<(usize, Span)> {
            let from = |import: &tree::Import| match &import.from {
                tree::From::Module(name) => holds(trees[file].package, &name.text).map(|file| (file, import.span)),
                tree::From::Package { file, .. } => file.map(|file| (file, import.span)),
                _ => None,
            };
            trees[file].imports.iter().filter_map(from).collect()
        };
        let mut done = Vec::new();
        for start in 1..trees.len() {
            for (first, span) in next(start) {
                if first == start {
                    self.report(span, "a file does not import itself");
                    continue;
                }
                // The shortest way back to the start, never through a circle already reported.
                let mut ways: VecDeque<Vec<usize>> = VecDeque::from([vec![start, first]]);
                let mut seen = vec![first];
                while let Some(way) = ways.pop_front() {
                    let last = way[way.len() - 1];
                    if last == start {
                        let names: Vec<&str> = way.iter().filter_map(|file| trees[*file].module.as_ref()).map(|module| module.name.text.as_str()).collect();
                        self.report(span, format!("files cannot import each other in a circle: {}", names.join(", ")));
                        break;
                    }
                    for (file, _) in next(last) {
                        if !done.contains(&file) && !seen.contains(&file) {
                            seen.push(file);
                            ways.push_back([way.clone(), vec![file]].concat());
                        }
                    }
                }
            }
            done.push(start);
        }
    }

    fn see_cases(&mut self, file: usize) {
        let mut types: Vec<TypeId> = self.world.names[file].values().chain(self.world.names[0].values()).filter_map(|meaning| if let Meaning::Type(id) = meaning { Some(*id) } else { None }).collect();
        types.sort_unstable();
        types.dedup();
        for id in types {
            let info = &self.world.types[id];
            // What a program does not see has cases only for Lidra's own library.
            if [self.world.known.action, self.world.known.memory].contains(&id) || file > 0 && info.file == 0 && !self.world.shown.contains(&info.name) {
                continue;
            }
            let cases: Vec<String> = self.world.cases(id).iter().map(|case| case.name.clone()).collect();
            for (index, name) in cases.into_iter().enumerate() {
                self.world.cases[file].entry(name).or_default().push((id, index));
            }
        }
    }

    // ---- Types ----

    // @spec DATA-001, DATA-003, DATA-006, APP-002
    fn declare_types(&mut self, file: usize, tree: &'a tree::File) {
        self.file = file;
        for item in &tree.items {
            if let ItemKind::Type(def) = &item.kind {
                let Some(id) = self.world.types.iter().position(|info| info.span == def.name.span && info.name == def.name.text) else { continue };
                let (scope, generics) = self.generics(&def.generics, &[]);
                // @spec REUSE-010
                for (tree, generic) in def.generics.iter().zip(&generics) {
                    if !self.world.generics[*generic].parts.is_empty() {
                        self.report(tree.promises[0].span, "only a function can ask for a type with a part");
                    }
                }
                self.world.types[id].generics = generics;
                let before = self.problems.len();
                let reasons = self.kept(&def.name, &def.keeps);
                self.scope = scope;
                let kind = match &def.kind {
                    TypeDefKind::Record(fields) => TypeKind::Record(self.fields("a field", &def.name.text, fields)),
                    TypeDefKind::Cases(cases) => {
                        let mut all: Vec<CaseInfo> = Vec::new();
                        for case in cases {
                            self.case_of("a case", &case.name, true);
                            if all.iter().any(|earlier| earlier.name == case.name.text) {
                                self.report(case.name.span, format!("{} already has a case called {}", def.name.text, case.name.text));
                                continue;
                            }
                            let fields = self.fields("a field", &case.name.text, &case.fields);
                            all.push(CaseInfo { name: case.name.text.clone(), fields });
                        }
                        TypeKind::Cases(all)
                    }
                    TypeDefKind::Named { base, .. } => TypeKind::Named(self.type_of(base)),
                    TypeDefKind::Native => TypeKind::Native,
                };
                self.world.types[id].kind = kind;
                if let TypeDefKind::Named { why: Some(why), .. } = &def.kind {
                    if why.is_empty() {
                        self.report(why.span, format!("type {} does not say what it is for", def.name.text));
                    }
                }
                self.declare_rules(file, id, def);
                self.because(before, &reasons);
                self.scope = Rc::default();
            } else if let ItemKind::Error(def) = &item.kind {
                let Some(id) = self.world.errors.iter().position(|info| info.span == def.name.span) else { continue };
                let fields = self.fields("a parameter", &def.name.text, &def.fields);
                for (field, tree) in fields.iter().zip(&def.fields) {
                    if field.name == "message" {
                        self.report(tree.name.span, "every error already has a message, which holds its words");
                    }
                }
                self.world.errors[id].fields = fields;
            }
        }
        self.declare_mocks(file);
        if let (Some(app), Some(module)) = (self.world.app.filter(|app| app.file == file), &tree.module) {
            let fields = module.states.iter().map(|state| Field { name: state.name.text.clone(), of: self.type_of(&state.kind) }).collect();
            self.world.types[app.state].kind = TypeKind::Record(fields);
        }
    }

    fn declare_rules(&mut self, file: usize, id: TypeId, def: &'a tree::TypeDef) {
        for rule in &def.rules {
            // A rule of Lidra's own with a capital is an error by that name.
            let known = file == 0 && rule.name.text.starts_with(|first: char| first.is_ascii_uppercase());
            if !known {
                self.case_of("a rule", &rule.name, false);
            }
            if self.world.types[id].rules.iter().any(|earlier| earlier.name == rule.name.text) {
                self.report(rule.name.span, format!("there is already a rule called {}", rule.name.text));
                continue;
            }
            let name = if known { rule.name.text.clone() } else { format!("{}.{}", def.name.text, rule.name.text) };
            if rule.why.is_empty() {
                self.report(rule.why.span, format!("rule {} does not say why", rule.name.text));
            }
            self.world.errors.push(ErrorInfo { name, file, span: rule.name.span, fields: vec![], words: &rule.why, code: Code::default() });
            let error = self.world.errors.len() - 1;
            if known {
                self.world.names[0].insert(rule.name.text.clone(), Meaning::Error(error));
                self.world.shown.insert(rule.name.text.clone());
            }
            self.world.types[id].rules.push(RuleInfo { name: rule.name.text.clone(), tree: rule, error, code: Code::default(), from: None });
        }
    }

    fn fields(&mut self, what: &str, owner: &str, params: &'a [tree::Param]) -> Vec<Field> {
        let mut fields: Vec<Field> = Vec::new();
        for param in params {
            self.case_of(what, &param.name, false);
            if fields.iter().any(|field| field.name == param.name.text) {
                self.report(param.name.span, format!("{owner} already has {what} called {}", param.name.text));
                continue;
            }
            if let Some(start) = &param.start {
                self.report(start.span, "only a function's parameter has a value to use when none is given");
            }
            if param.shared {
                self.report(param.name.span, format!("only a function can be lent something, and {} is {what}", param.name.text));
            }
            let of = param.kind.as_ref().map_or(Type::Wrong, |kind| self.type_of(kind));
            fields.push(Field { name: param.name.text.clone(), of });
        }
        fields
    }

    /// Whether a value of a type would hold another of the same type without end.
    // @spec DATA-005
    fn endless_type(&mut self, id: TypeId) {
        let info = &self.world.types[id];
        let Some(looped) = self.loops(id, id, &mut Vec::new()) else { return };
        if looped {
            let what = self.world.a(&Type::Made(id, vec![]));
            let span = info.span;
            self.report(span, format!("{what} would hold another {} without end. Let it end with an Option, a list or a case", self.world.types[id].name));
        }
    }

    /// Whether every value of a type holds a value of the one wanted.
    fn loops(&self, id: TypeId, wanted: TypeId, seen: &mut Vec<TypeId>) -> Option<bool> {
        if seen.contains(&id) {
            return Some(id == wanted);
        }
        seen.push(id);
        let holds = |fields: &[Field], seen: &mut Vec<TypeId>| {
            fields.iter().any(|field| match &field.of {
                Type::Made(inner, _) if *inner == wanted => true,
                Type::Made(inner, _) => self.loops(*inner, wanted, seen) == Some(true),
                _ => false,
            })
        };
        let found = match &self.world.types[id].kind {
            TypeKind::Record(fields) => holds(fields, seen),
            TypeKind::Cases(cases) => !cases.is_empty() && cases.iter().all(|case| holds(&case.fields, &mut seen.clone())),
            TypeKind::Named(Type::Made(inner, _)) => *inner == wanted || self.loops(*inner, wanted, seen) == Some(true),
            _ => false,
        };
        seen.pop();
        Some(found)
    }

    /// The names in `< >`, with an identity for each. `errors` holds the ones used after `fails`.
    fn generics(&mut self, names: &'a [tree::Generic], errors: &[String]) -> (Rc<HashMap<String, GenericId>>, Vec<GenericId>) {
        let mut scope = HashMap::new();
        let mut ids = Vec::new();
        for generic in names {
            self.case_of("a type", &generic.name, true);
            let (mut promise, mut parts) = (Promise::None, Vec::new());
            for name in &generic.promises {
                let next = match name.text.as_str() {
                    "Sent" if self.file == 0 || self.world.trees[self.file].library.is_some() => Promise::Sent,
                    "Data" => Promise::Data,
                    "Equal" => Promise::Equal,
                    "Ordered" => Promise::Ordered,
                    other if !matches!(self.meaning(other), Some(Meaning::Type(_))) => {
                        self.report(name.span, format!("a type can promise Data, Equal or Ordered, or have a part, and {other} is none of these"));
                        Promise::None
                    }
                    _ => {
                        parts.extend(self.part(name));
                        Promise::None
                    }
                };
                if next > promise {
                    promise = next;
                }
            }
            let errors = parts.is_empty() && errors.contains(&generic.name.text);
            let id = self.world.generics.len();
            self.world.generics.push(GenericInfo { name: generic.name.text.clone(), promise, parts, errors });
            if scope.insert(generic.name.text.clone(), id).is_some() {
                self.report(generic.name.span, format!("there is already a type called {} here", generic.name.text));
            }
            ids.push(id);
        }
        (Rc::new(scope), ids)
    }

    /// The type that this code names.
    // @spec LANG-022, DATA-025, DATA-042
    pub fn type_of(&mut self, tree: &'a TypeRef) -> Type {
        match &tree.kind {
            TypeRefKind::Function(tree::FunctionRef { params, result, fails }) => {
                if params.len() > 1 && params.iter().any(|(name, _)| name.is_none()) {
                    self.report(tree.span, format!("a function type with {} values names each one, such as fn(count: Int, size: Int)", params.len()));
                }
                let params = params.iter().map(|(name, of)| (name.as_ref().map_or(String::new(), |name| name.text.clone()), self.type_of(of))).collect();
                let result = result.as_ref().map_or(Type::Nothing, |result| self.type_of(result));
                let fails = self.fails(fails);
                Type::Function(FunctionType { params, result, fails }.into())
            }
            TypeRefKind::Shared(inner) => Type::Lent(self.type_of(inner).into()),
            TypeRefKind::Named { name, inside } => {
                let inner: Vec<Type> = inside.iter().map(|of| self.type_of(of)).collect();
                let plain = match name.as_str() {
                    "Bool" => Some(Type::Bool),
                    "Text" => Some(Type::Text),
                    "Range" if self.file == 0 => Some(Type::Range(Num::Int)),
                    "Error" => Some(Type::AnyError),
                    _ => Num::ALL.iter().find(|num| num.name() == name).map(|num| Type::Num(*num)),
                };
                if let Some(id) = self.scope.get(name.as_str()).copied() {
                    if self.world.generics[id].errors {
                        self.report(tree.span, format!("{name} stands for errors here, so it cannot also be a type"));
                        return Type::Wrong;
                    }
                    return Type::Generic(id);
                }
                let found = plain.or_else(|| match self.in_system(name).or_else(|| self.meaning(name)) {
                    Some(Meaning::Type(id)) => Some(Type::Made(id, vec![])),
                    Some(Meaning::Error(id)) => Some(Type::Error(id)),
                    _ => None,
                });
                let Some(found) = found else {
                    self.unknown_type(tree.span, name);
                    return Type::Wrong;
                };
                self.uses(name);
                // @spec TYPING-020
                if name == "Any" && matches!(found, Type::Made(id, _) if self.world.types[id].file == 0) && self.file > 0 && self.world.trees[self.file].library.is_none() {
                    self.report(tree.span, "Any stands only in typings files. Read the value with Any.read, and use the type that it has");
                    return Type::Wrong;
                }
                let wanted = if let Type::Made(id, _) = &found { self.count_generics(*id) } else { 0 };
                if wanted != inner.len() {
                    let what = if wanted == 1 { "one type".to_string() } else { format!("{wanted} types") };
                    let message = if wanted == 0 { format!("{name} holds no other type, so it has no < >") } else { format!("{name} says what it holds, with {what} in < >") };
                    self.report(tree.span, message);
                    return Type::Wrong;
                }
                let Type::Made(id, _) = found else { return found };
                let (map, set) = (self.world.known.map, self.world.known.set);
                if (id == map || id == set) && !inner.contains(&Type::Wrong) {
                    self.key_types.push((tree.span, id, inner[0].clone()));
                }
                Type::Made(id, inner)
            }
        }
    }

    fn count_generics(&self, id: TypeId) -> usize {
        let info = &self.world.types[id];
        self.world.trees[info.file]
            .items
            .iter()
            .find_map(|item| if let ItemKind::Type(def) = &item.kind { Some(def).filter(|def| def.name.span == info.span) } else { None })
            .map_or(0, |def| def.generics.len())
    }

    /// The kind of access that a name with `system.` before it means.
    // @spec ACCESS-001
    fn in_system(&self, name: &str) -> Option<Meaning> {
        let kind = name.strip_prefix(SYSTEM)?.strip_prefix('.')?;
        self.kind_of_access(kind).map(Meaning::Type)
    }

    /// The type of an access, by its name without `system.`.
    pub fn kind_of_access(&self, kind: &str) -> Option<TypeId> {
        match self.world.names[0].get(kind) {
            Some(Meaning::Type(id)) if self.world.is_access(*id) => Some(*id),
            _ => None,
        }
    }

    /// Reports an access that is written without `system.`, if this is one.
    // @spec ACCESS-002
    pub fn is_short_access(&mut self, span: Span, name: &str) -> bool {
        let is_one = self.kind_of_access(name).is_some();
        if is_one {
            let problem = Problem::new(span, format!("{name} comes from {SYSTEM}, and is written with it"));
            self.problems.push(problem.note(format!("try: {SYSTEM}.{name}")));
        }
        is_one
    }

    /// Reports that `system` has nothing of this name.
    pub fn not_in_system(&mut self, span: Span, name: &str) {
        let problem = Problem::new(span, format!("{SYSTEM} has no {name}"));
        let near = closest(name, ACCESS.into_iter().chain(["exit"]));
        self.problems.push(problem.note(match near {
            Some(near) => format!("try: {SYSTEM}.{near}"),
            None => format!("{SYSTEM} has {}", all_access()),
        }));
    }

    pub fn unknown_type(&mut self, span: Span, name: &str) {
        if let Some(name) = name.strip_prefix(SYSTEM).and_then(|name| name.strip_prefix('.')) {
            self.not_in_system(span, name);
            return;
        }
        if self.is_short_access(span, name) {
            return;
        }
        let mut known: Vec<String> = Num::ALL.iter().map(|num| num.name().to_string()).chain(["Bool".into(), "Text".into(), "Error".into()]).collect();
        known.extend(self.seen_names().filter(|(_, meaning)| matches!(meaning, Meaning::Type(id) if !self.world.is_access(*id))).map(|(name, _)| name.clone()));
        known.extend(self.scope.keys().cloned());
        known.sort();
        let problem = Problem::new(span, format!("there is no type called {name}"));
        self.problems.push(problem.suggest(name, known.iter().map(String::as_str)));
    }

    /// Every name that the file being checked can use.
    fn seen_names(&self) -> impl Iterator<Item = (&String, &Meaning)> {
        let library = self.world.names[0].iter().filter(|(name, _)| self.world.shown.contains(*name));
        self.world.names[self.file].iter().chain(library)
    }

    /// What a name means in the file being checked.
    pub fn meaning(&self, name: &str) -> Option<Meaning> {
        let known = self.world.names[self.file].get(name).copied();
        // The code of a library's functions is Lidra's own.
        let own = || self.world.names[0].get(name).copied().filter(|_| self.world.trees[self.file].library.is_some());
        // @spec ACCESS-002
        let needs_system = |meaning: &Meaning| matches!(meaning, Meaning::Type(id) if self.world.is_own(self.file) && self.world.is_access(*id));
        known.or_else(own).or_else(|| self.world.library(name).filter(|meaning| !needs_system(meaning)))
    }

    /// Notes that something imported is used.
    pub fn uses(&mut self, name: &str) {
        let file = self.file;
        for (_, _, used) in self.imported.iter_mut().filter(|(in_file, known, _)| *in_file == file && known.text == name) {
            *used = true;
        }
    }

    /// Notes that a type is used through one of its cases, which it has to be imported for.
    // @spec STR-006
    pub fn uses_case(&mut self, span: Span, id: TypeId) {
        let info = &self.world.types[id];
        if info.file == 0 || info.file == home(self.world.trees, self.file) || info.file == self.file {
            return;
        }
        let here = self.world.names[self.file].iter().find(|(_, meaning)| **meaning == Meaning::Type(id)).map(|(name, _)| name.clone());
        if let Some(name) = here {
            self.uses(&name);
            return;
        }
        let module = self.world.trees[info.file].module.as_ref().map_or("", |module| &module.name.text);
        let problem = Problem::new(span, format!("this is a case of {}, which this file does not import", info.name)).note(format!("try: import {} from {module}", info.name));
        self.problems.push(problem);
    }

    /// The errors named after `fails`.
    pub fn fails(&mut self, names: &'a [Name]) -> Fails {
        let mut fails = Fails::new();
        for name in names {
            if let Some(id) = self.scope.get(&name.text) {
                fails.insert(Fail::Generic(*id));
            } else if name.text == "Error" {
                self.report(name.span, "fails lists exactly which errors, and Error could be any");
            } else if let Some(id) = self.error_named(name) {
                if !fails.insert(Fail::Known(id)) {
                    self.report(name.span, format!("{} is listed twice", name.text));
                }
            }
        }
        fails
    }

    /// The error with this name. Reports it if there is none.
    pub fn error_named(&mut self, name: &Name) -> Option<ErrorId> {
        if let Some((of, rule)) = name.text.split_once('.') {
            if let Some(Meaning::Type(id)) = self.meaning(of) {
                self.uses(of);
                if let Some(rule) = self.world.types[id].rules.iter().find(|known| known.name == rule) {
                    return Some(rule.error);
                }
                let known: Vec<String> = self.world.types[id].rules.iter().map(|rule| format!("{of}.{}", rule.name)).collect();
                let problem = Problem::new(name.span, format!("{of} has no rule called {rule}"));
                self.problems.push(problem.suggest(&name.text, known.iter().map(String::as_str)));
                return None;
            }
        }
        if let Some(Meaning::Error(id)) = self.meaning(&name.text) {
            self.uses(&name.text);
            return Some(id);
        }
        let mut known: Vec<&str> = self.seen_names().filter(|(_, meaning)| matches!(meaning, Meaning::Error(_))).map(|(name, _)| name.as_str()).collect();
        known.sort_unstable();
        let problem = Problem::new(name.span, format!("there is no error called {}", name.text)).suggest(&name.text, known);
        self.problems.push(problem);
        None
    }

    // ---- Functions ----

    // @spec DATA-030, DATA-041, EXPR-076
    pub fn declare_function(&mut self, id: FunctionId) {
        let tree = self.world.functions[id].tree;
        self.file = self.world.functions[id].file;
        let mut errors = Vec::new();
        failing_names(tree, &mut errors);
        let (scope, own) = self.generics(&tree.generics, &errors);
        let mut generics = Vec::new();
        self.scope = scope;
        let mut params = Vec::new();
        if let Some((on, _)) = &tree.on {
            self.receiver(on, &mut generics);
            params.push(ParamInfo { name: "self".into(), of: self.type_of(on), start: None, loose: false, choices: vec![] });
        }
        generics.extend(own);
        if let Some(mock) = self.world.functions[id].mock {
            params.push(ParamInfo { name: String::new(), of: self.kept_by(mock), start: None, loose: false, choices: vec![] });
        }
        let what = if tree.name.text.is_empty() { "it" } else { &tree.name.text };
        for param in &tree.params {
            if param.name.text != "_" {
                self.case_of("a parameter", &param.name, false);
                if params.iter().any(|earlier: &ParamInfo| earlier.name == param.name.text) {
                    self.report(param.name.span, format!("{what} already has a parameter called {}", param.name.text));
                }
            }
            let of = param.kind.as_ref().map_or(Type::Wrong, |kind| self.type_of(kind));
            let of = if param.shared { self.lent(tree, param, of) } else { of };
            let children = tree.role == Role::View && std::ptr::eq(param, tree.params.last().unwrap_or(param)) && of == Type::Made(self.world.known.view, vec![]);
            if let (None, false, Some(earlier)) = (&param.start, children, tree.params.iter().take_while(|earlier| !std::ptr::eq(*earlier, param)).find(|earlier| earlier.start.is_some())) {
                self.report(earlier.name.span, format!("{} has a value to use when none is given, so it comes after {}", earlier.name.text, param.name.text));
            }
            let loose = param.start.is_some() && self.world.trees[self.file].library.is_some();
            params.push(ParamInfo { name: param.name.text.clone(), of, start: None, loose, choices: param.choices.clone() });
        }
        if let Some(brought) = &tree.brought {
            self.brought_head(brought, &mut params);
        }
        let result = tree.result.as_ref().map_or(if tree.role == Role::View { Type::Made(self.world.known.view, vec![]) } else { Type::Nothing }, |result| self.type_of(result));
        let mut fails = Fails::new();
        for name in &tree.fails {
            let one = self.fails(std::slice::from_ref(name));
            if one.iter().any(|fail| !fails.insert(*fail)) {
                self.report(name.span, format!("{what} lists {} twice", name.text));
            }
        }
        let info = &mut self.world.functions[id];
        (info.generics, info.params, info.result, info.fails) = (generics, params, result, fails);
        self.scopes.insert(id, self.scope.clone());
        self.scope = Rc::default();
    }

    /// The type of an input that a call lends a place, if this function can have one.
    // @spec PTR-001
    fn lent(&mut self, tree: &tree::Function, param: &tree::Param, of: Type) -> Type {
        let what = match tree.role {
            Role::Action => "an action",
            Role::View => "a view",
            Role::Function if tree.name.text == "main" && self.file > 0 => "where the program starts",
            Role::Function => {
                if let Some(start) = &param.start {
                    self.report(start.span, format!("{} is lent by the call, so it has no value to use when none is given", param.name.text));
                }
                return Type::Lent(of.into());
            }
        };
        self.report(param.name.span, format!("only a function can be lent something, and {} is {what}", tree.name.text));
        of
    }

    /// In Lidra's own library: `T` in `List<T>` before a function's name.
    fn receiver(&mut self, on: &'a TypeRef, generics: &mut Vec<GenericId>) {
        let TypeRefKind::Named { name: owner, inside, .. } = &on.kind else { return };
        for (at, inner) in inside.iter().enumerate() {
            let TypeRefKind::Named { name, .. } = &inner.kind else { continue };
            self.receiver(inner, generics);
            if self.scope.contains_key(name) || self.meaning(name).is_some() || is_basic(name) {
                continue;
            }
            let id = self.world.generics.len();
            // A Map's keys and a Set's items can always be compared.
            let promise = if at == 0 && (owner == "Map" || owner == "Set") { Promise::Equal } else { Promise::None };
            self.world.generics.push(GenericInfo { name: name.clone(), promise, parts: vec![], errors: false });
            Rc::make_mut(&mut self.scope).insert(name.clone(), id);
            generics.push(id);
        }
    }
}

/// How a type is named among those with functions of their own. Two libraries may
/// have a type of the same name.
pub fn owner_in(file: usize, name: &str) -> String {
    if file == 0 { name.to_string() } else { format!("{name} of {file}") }
}

pub fn is_basic(name: &str) -> bool {
    matches!(name, "Bool" | "Text" | "Error") || Num::ALL.iter().any(|num| num.name() == name)
}

pub fn declared(item: &tree::Item) -> Option<&Name> {
    match &item.kind {
        ItemKind::Function(tree) => Some(&tree.name),
        ItemKind::Type(def) => Some(&def.name),
        ItemKind::Error(def) => Some(&def.name),
        ItemKind::Const(tree) => Some(&tree.name),
        ItemKind::Mock(tree) => Some(&tree.name),
        ItemKind::Test(_) => None,
    }
}

/// The names that stand after `fails` anywhere in a function's first lines.
fn failing_names(tree: &tree::Function, names: &mut Vec<String>) {
    fn inside(tree: &TypeRef, names: &mut Vec<String>) {
        match &tree.kind {
            TypeRefKind::Named { inside: inner, .. } => inner.iter().for_each(|of| inside(of, names)),
            TypeRefKind::Function(tree::FunctionRef { params, result, fails }) => {
                names.extend(fails.iter().map(|name| name.text.clone()));
                params.iter().for_each(|(_, of)| inside(of, names));
                result.iter().for_each(|of| inside(of, names));
            }
            TypeRefKind::Shared(inner) => inside(inner, names),
        }
    }
    names.extend(tree.fails.iter().map(|name| name.text.clone()));
    tree.params.iter().filter_map(|param| param.kind.as_ref()).chain(&tree.result).for_each(|of| inside(of, names));
}
