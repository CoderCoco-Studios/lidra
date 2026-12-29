//! Which libraries a program reaches, and where each of them runs.

use super::*;

impl Libraries {
    /// What the program's package file says.
    pub fn packages(&self) -> &Packages {
        &self.own
    }

    /// Where a library that a package brings runs, unless it is sealed, and what it may reach.
    pub(super) fn reach(&self, trees: &[tree::File], library: &Library) -> Option<(String, String)> {
        let (direct, _, access) = how(trees, library);
        let place = match self.built(library).map(|built| &built.place) {
            Some(Place::Sealed(_)) => return None,
            Some(Place::Helper(..)) => "runs in a helper".to_string(),
            _ if direct => return Some(("runs directly in the program".into(), "unsafe".into())),
            _ if self.on_page.contains(library) => "runs on the page".into(),
            _ => format!("runs in {}", packages::runtime_name(packages::runtime_of(&library.language).unwrap_or_default())),
        };
        let access = if access.contains("everything") { "everything".into() } else { access.replace(' ', ", ") };
        Some((if access.is_empty() { place } else { format!("may reach {access}") }, access))
    }

    /// Whether every library is sealed into the program.
    pub fn all_sealed(&self, trees: &[tree::File]) -> bool {
        self.all.iter().all(|(library, _)| self.reach(trees, library).is_none())
    }

    /// Reports the imports of Lidra packages that do not allow what the package brings.
    // @spec PUB-020
    pub fn not_allowed(&self, trees: &[tree::File]) -> Vec<Problem> {
        let own = || trees.iter().filter(|tree| tree.package == 0).flat_map(|tree| &tree.imports).filter_map(|import| if let From::Package { name, says, file: Some(file), .. } = &import.from { Some((import.span, name, says, *file)) } else { None });
        let mut problems = Vec::new();
        for (span, name, says, file) in own() {
            let why = |says: &tree::Says| if let SaysKind::AccessEverything(why) | SaysKind::Unsafe(why) | SaysKind::Device(tree::Device { why, .. }) = &says.kind { why.is_empty().then_some(why.span) } else { None };
            problems.extend(says.iter().filter_map(why).map(|span| Problem::new(span, "this does not say why")));
            let all: Vec<&SaysKind> = own().filter(|(_, other, _, _)| *other == name).flat_map(|(_, _, says, _)| says).map(|says| &says.kind).collect();
            let everything = all.iter().any(|says| matches!(says, SaysKind::AccessEverything(_)));
            let kinds: Vec<&str> = all.iter().flat_map(|says| if let SaysKind::Access(kinds) = says { &kinds[..] } else { &[] }).map(|kind| kind.text.as_str()).collect();
            // @spec BRING-011
            let allowed: Vec<String> = all.iter().filter_map(|says| if let SaysKind::Device(device) = says { device.name.plain() } else { None }).collect();
            for (view, device) in crate::languages::js::brought::devices(trees, &packs::reached(trees, file)) {
                let asked = device.name.plain().unwrap_or_default();
                if !allowed.contains(&asked) {
                    let why = device.why.plain().unwrap_or_default();
                    problems.push(Problem::new(span, format!("{name} brings {view}, which may use the {asked}, so this import has to allow it")).note(format!("try: device \"{asked}\" \"{why}\"")));
                }
            }
            let mut told: Vec<&Library> = Vec::new();
            for import in packs::brought(trees, file) {
                let From::Library { library, says: theirs, .. } = &import.from else { continue };
                if told.contains(&library) {
                    continue;
                }
                told.push(library);
                let Some((what, access)) = self.reach(trees, library) else { continue };
                let line = match access.as_str() {
                    "unsafe" if all.iter().any(|says| matches!(says, SaysKind::Unsafe(_))) => continue,
                    "unsafe" => format!("unsafe {}", reason(theirs)),
                    _ if everything => continue,
                    "everything" => format!("access everything {}", reason(theirs)),
                    "" if all.iter().any(|says| matches!(says, SaysKind::Access(_) | SaysKind::AccessNone)) => continue,
                    "" => "access none".into(),
                    access if access.split(", ").all(|kind| kinds.contains(&kind)) => continue,
                    access => {
                        let more = kinds.iter().filter(|kind| !access.split(", ").any(|known| known == **kind));
                        format!("access {}", access.split(", ").chain(more.copied()).collect::<Vec<_>>().join(", "))
                    }
                };
                problems.push(Problem::new(span, format!("{name} brings {}, which {what}, so this import has to allow it", shown(library))).note(format!("try: {line}")));
            }
        }
        problems
    }

    /// Where the packages of a language are.
    pub fn home(&self, language: &str) -> Option<&PathBuf> {
        self.homes.get(language)
    }

    /// The libraries that some code can reach a call to, starting from `main`.
    // @spec PKG-022
    pub(super) fn reached(&self, checked: &Checked) -> Vec<&Library> {
        self.among(checked, checked.world.reached())
    }

    /// The libraries that have some of these functions.
    pub(super) fn among(&self, checked: &Checked, reached: Vec<FunctionId>) -> Vec<&Library> {
        let world = &checked.world;
        self.all.iter().filter(|(library, _)| reached.iter().any(|id| world.trees[world.functions[*id].file].library.as_ref() == Some(library))).map(|(library, _)| library).collect()
    }

    /// Reports a runtime that the program needs and its packages do not name.
    // @spec PKG-028
    pub fn missing(&self, checked: &Checked) -> Vec<Problem> {
        let reached = self.reached(checked);
        let without = reached.iter().filter(|library| packages::runtime_of(self.engine_of(library)).is_some()).find(|library| self.need(&library.language).is_none());
        let Some(library) = without else { return vec![] };
        let runtime = packages::runtime_of(&library.language).unwrap_or_default();
        let span = imports(checked.world.trees).iter().find(|import| import.library == *library).map_or(Span::default(), |import| import.span);
        vec![Problem::new(span, format!("{} needs {}, and packages.lid has no line for it", library.name, packages::runtime_name(runtime))).note(format!("try: {}", packages::needs_line(runtime)))]
    }

    /// The libraries that the program needs another language's engine for, each with where
    /// it is imported and that engine's name.
    pub fn with_engines(&self, checked: &Checked) -> Vec<(Span, String, &'static str)> {
        let place = |of: &Library| imports(checked.world.trees).iter().find(|import| import.library == of).map_or(Span::default(), |import| import.span);
        self.reached(checked).into_iter().filter_map(|library| Some((place(library), library.name.clone(), packages::runtime_name(packages::runtime_of(self.engine_of(library))?)))).collect()
    }

    /// The JavaScript libraries that run beside the page, all or those that the program can
    /// reach, if there are any.
    pub fn scripts(&self, checked: &Checked, all: bool) -> Option<Scripts> {
        self.scripts_of(checked, all, "js").map(|all| Scripts { access: self.access("js"), ..all })
    }

    /// The JavaScript libraries that the program can reach, beside the page and on it, each
    /// with where it is imported.
    pub fn in_javascript(&self, checked: &Checked) -> Vec<(Span, String)> {
        let of = |engine| self.scripts_of(checked, false, engine).map_or(vec![], |scripts| scripts.all);
        of("js").into_iter().chain(of(PAGE)).map(|script| (script.span, script.name)).collect()
    }

    /// The JavaScript libraries that the program can reach and no test of it does.
    // @spec WEBJS-043
    pub fn untested_scripts(&self, checked: &Checked) -> Vec<&str> {
        let tested = self.among(checked, checked.world.reached_from(checked.tests.iter().filter(|test| test.skipped.is_none()).flat_map(|test| test.calls.clone()).collect()));
        self.reached(checked).into_iter().filter(|library| self.engine_of(library) == "js" && !tested.contains(library)).map(|library| library.name.as_str()).collect()
    }

    /// What runs a library: its language's engine, or the page.
    pub fn engine_of<'l>(&self, library: &'l Library) -> &'l str {
        if self.on_page.contains(library) { PAGE } else { &library.language }
    }

    pub(super) fn scripts_of(&self, checked: &Checked, all: bool, engine: &str) -> Option<Scripts> {
        let imports = imports(checked.world.trees);
        let reached = if all { self.all.iter().map(|(library, _)| library).collect() } else { self.reached(checked) };
        let script = |library: &Library| {
            let kinds = self.says(checked, library).into_iter().flat_map(|says| if let SaysKind::Access(kinds) = says { &kinds[..] } else { &[] });
            Script { name: library.name.clone(), span: imports.iter().find(|import| import.library == library).map_or(Span::default(), |import| import.span), access: kinds.map(|kind| kind.text.clone()).collect() }
        };
        let all: Vec<Script> = reached.into_iter().filter(|library| self.engine_of(library) == engine).map(script).collect();
        (!all.is_empty()).then(|| Scripts { home: self.homes.get("js").cloned().unwrap_or_default(), access: vec![], all })
    }

    /// Reports the libraries that cannot run on the page, and puts the others together
    /// for it.
    // @spec WEBJS-030, WEBJS-034
    pub fn look_at_page(&mut self, checked: &Checked) -> Vec<Problem> {
        let Some(scripts) = self.scripts_of(checked, true, PAGE) else { return vec![] };
        let world = &checked.world;
        let drawn = world.main().is_none_or(|main| main.params.iter().any(|param| world.name(&param.of) == "Screen"));
        if !drawn {
            let says = |script: &Script| Problem::new(script.span, format!("{} runs on the page, and this program has no Screen for a browser to draw", script.name));
            return scripts.all.iter().map(says).collect();
        }
        match webjs::on_page(&scripts) {
            Ok(found) => self.browser = Some(found),
            Err(problems) => return problems,
        }
        vec![]
    }

    /// The page's half of calling libraries there, if the program has any.
    pub fn on_page(&self) -> Option<&webjs::OnPage> {
        self.browser.as_ref()
    }

    /// Every library in machine code that the program uses, each with where it is imported.
    pub fn in_machine_code(&self, checked: &Checked) -> Vec<(Span, String)> {
        let place = |of: &Library| imports(checked.world.trees).iter().find(|import| import.library == of).map_or(Span::default(), |import| import.span);
        self.reached(checked).into_iter().filter(|library| packages::runtime_of(&library.language).is_none()).map(|library| (place(library), library.name.clone())).collect()
    }

    /// Who the app is, as the program's packages file says.
    pub fn app(&self) -> Option<&packages::App> {
        self.packages.app.as_ref()
    }

    /// The libraries that are known not to be there on a system, each with where it is
    /// imported. What works here is not in doubt.
    // @spec SYS-030
    pub fn not_there(&self, checked: &Checked, system: &str, path: &Path) -> Vec<(Span, String)> {
        if system == packages::HERE {
            return vec![];
        }
        let folder = path.parent().unwrap_or(Path::new(""));
        let missing = |library: &Library| match library.language.as_str() {
            "c" => system == "windows" && clang::is_of_the_system(&library.name, &self.packages),
            "js" => packages::is_kept_from(folder, &library.name, system),
            _ => false,
        };
        let place = |of: &Library| imports(checked.world.trees).iter().find(|import| import.library == of).map_or(Span::default(), |import| import.span);
        self.reached(checked).into_iter().filter(|library| missing(library)).map(|library| (place(library), format!("{} \"{}\"", library.language, library.name))).collect()
    }
}
