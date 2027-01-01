//! What a program's libraries need on a machine, and the modules they serve.

use super::*;

impl Libraries {
    /// What stands for the libraries themselves.
    pub fn prints(&self) -> String {
        self.built.iter().map(|built| format!("\0{}", built.print)).collect()
    }

    pub(super) fn built(&self, library: &Library) -> Option<&clang::Built> {
        self.built.iter().find(|built| built.library == *library)
    }

    /// Where each C library runs.
    // @spec LIB-011, LIB-012, CLIB-025
    pub(super) fn places(&self, checked: &Checked) -> String {
        let mut lines = String::new();
        for built in &self.built {
            let says = self.says(checked, &built.library);
            let limited = says.iter().any(|says| matches!(says, SaysKind::Access(_) | SaysKind::AccessNone));
            let name = shown(&built.library);
            lines += &match &built.place {
                Place::Sealed(_) => format!("\n{name} is sealed into the program"),
                Place::Direct(_) => {
                    // @spec WASM-041
                    let but = if matches!(built.inside, Some(Ok(Inside::Sealed(_)))) { ". As WebAssembly it is sealed all the same" } else { "" };
                    format!("\n{name} runs directly in the program{}{but}", if limited { ", and nothing holds it to its access lines" } else { "" })
                }
                Place::Helper(_, why) => {
                    let (why, more) = why.split_at(why.find('\n').unwrap_or(why.len()));
                    format!("\n{name} runs in a helper, since {why}{}{more}", if limited { ". Nothing holds it to its access lines" } else { "" })
                }
            };
        }
        lines
    }

    /// The C libraries that are watched for data races, and where each is imported first.
    pub fn watched(&self, checked: &Checked) -> Vec<(&clang::Built, Span)> {
        let place = |of: &Library| imports(checked.world.trees).iter().find(|import| import.library == of).map_or(Span::default(), |import| import.span);
        self.built.iter().filter(|built| built.watch.as_ref().is_some_and(|watch| watch.helper().is_some())).map(|built| (built, place(&built.library))).collect()
    }

    /// Warns of sorts that cross to the program and back for each comparison.
    // @spec GLUE-022
    pub fn slow_sorts(&self, checked: &Checked) -> Vec<Problem> {
        let world = &checked.world;
        let apart = |span: &Span, name: &str| {
            let of = world.functions.iter().filter(|function| function.name == name).find_map(|function| world.trees[function.file].library.as_ref().filter(|library| imports(world.trees).iter().any(|import| import.library == *library && import.span.file == span.file)));
            of.and_then(|library| self.built(library)).is_some_and(|built| matches!(built.place, clang::Place::Helper(..)))
        };
        let warn = |(span, name): &(Span, String)| Problem::new(*span, format!("warning: {name} runs in a helper, so each time it compares two things it crosses to this program and back, about 30 microseconds")).note("for a long list, Lidra's own sorted_by needs no library");
        checked.sorts.iter().filter(|(span, name)| apart(span, name)).map(warn).collect()
    }

    /// Whether each library was watched for data races, and why not.
    // @spec RACE-022
    pub fn races(&self) -> String {
        if !self.race {
            return String::new();
        }
        self.all.iter().map(|(library, _)| {
            let name = &library.name;
            let watch = self.built(library).map(|built| &built.watch);
            match watch {
                None if library.language != "js" => format!("\n{name} was not watched for data races, since Lidra can watch only C, and {} libraries are not", packages::language_name(&library.language)),
                None => format!("\n{name} needs no watching for data races, since JavaScript has one thread"),
                Some(None) => format!("\n{name} needs no watching for data races, since it is sealed"),
                Some(Some(Watch::Detector(_))) => format!("\n{name} was watched for data races"),
                Some(Some(Watch::Valgrind(_))) => format!("\n{name} was watched for data races by Valgrind, which can only warn"),
                Some(Some(Watch::No(why))) => format!("\n{name} was not watched for data races, since {why}"),
            }
        }).collect()
    }

    pub fn has(&self, language: &str) -> bool {
        self.all.iter().any(|(library, _)| library.language == language)
    }

    /// Whether some library runs in this engine.
    pub(super) fn has_engine(&self, engine: &str) -> bool {
        self.all.iter().any(|(library, _)| self.engine_of(library) == engine)
    }

    pub(super) fn need(&self, language: &str) -> Option<&packages::Need> {
        let runtime = packages::runtime_of(language)?;
        self.packages.needs.iter().find(|need| need.runtime == runtime)
    }

    /// What the program needs on a machine that runs it.
    // @spec PKG-027
    pub fn summary(&self, checked: &Checked) -> String {
        let places = self.places(checked);
        let reached = self.reached(checked);
        let mut lines = places;
        for engine in &ENGINES {
            let names: Vec<&str> = reached.iter().filter(|library| self.engine_of(library) == engine.language).map(|library| library.name.as_str()).collect();
            let Some(need) = self.need(engine.language).filter(|_| !names.is_empty()) else { continue };
            lines += &self.needed(engine, need, &names);
        }
        lines
    }

    pub(super) fn needed(&self, engine: &Engine, need: &packages::Need, names: &[&str]) -> String {
        let mut lines = format!("\nNeeds {} {}{}, for {}", packages::runtime_name(&need.runtime), need.version, if need.exactly { " exactly" } else { "" }, names.join(", "));
        // @spec JAVA-012
        if engine.language == "java" {
            lines += &format!("\nJava can no longer refuse a library anything, so nothing holds {} to what its import says of access", names.join(", "));
            // @spec JAVA-024
            for (name, classes) in self.unread.iter().filter(|(name, classes)| names.contains(&name.as_str()) && !classes.is_empty()) {
                lines += &format!("\nKotlin's notes in {} of {name} are of a version that Lidra does not know, so every input has to be given", classes.join(", "));
            }
        }
        if engine.language != "js" {
            return lines;
        }
        // @spec JS-023
        let access = self.access(engine.language);
        let here = packages::version_here("node").and_then(|version| version.split('.').next()?.parse::<u32>().ok());
        if here.is_some_and(|here| here < 25) && !access.iter().any(|kind| kind == "Network" || kind == "everything") {
            lines += &format!("\nNode here cannot refuse the network, so nothing holds {} back from it. Node 25 can", names.join(", "));
        }
        lines
    }

    /// The packages, with the modules that import them.
    // @spec PKG-013, JS-024, TYPING-034
    pub fn intent(&self, checked: &Checked, files: &Files) -> String {
        if self.own.packages.is_empty() && self.all.is_empty() {
            return String::new();
        }
        let mut lines = String::from("\npackages");
        let imports = imports(checked.world.trees);
        // @spec LIB-009
        let unsafe_of = |language: &str, name: &str| {
            let says = imports.iter().filter(|import| import.library.language == language && import.library.name == name).flat_map(|import| import.says);
            let why = says.filter_map(|says| if let SaysKind::Unsafe(why) = &says.kind { why.plain() } else { None });
            why.map(|why| format!("\n    unsafe: {why}")).collect::<String>()
        };
        // @spec PUB-023
        for package in self.own.packages.iter().filter(|package| package.language == LIDRA) {
            let trees = checked.world.trees;
            let all = trees.iter().filter(|tree| tree.package == 0).flat_map(|tree| tree.imports.iter().map(move |import| (tree, import)));
            let of_it: Vec<(&str, usize)> = all
                .filter_map(|(tree, import)| {
                    let From::Package { name, file: Some(file), .. } = &import.from else { return None };
                    let by = tree.module.as_ref().map_or("", |module| module.name.text.as_str());
                    (*name == package.name).then_some((by, *file))
                })
                .collect();
            let mut modules: Vec<&str> = of_it.iter().map(|(by, _)| *by).collect();
            modules.dedup();
            lines += &format!("\n  {LIDRA} {} {} for {}", package.name, package.version, if modules.is_empty() { "another program".into() } else { modules.join(", ") });
            let mut brings: Vec<&Library> = of_it.iter().flat_map(|(_, file)| packs::brought(trees, *file)).filter_map(|import| if let From::Library { library, .. } = &import.from { Some(library) } else { None }).collect();
            brings.sort_by_key(|library| (&library.language, &library.name));
            brings.dedup();
            for library in brings {
                let what = self.reach(trees, library).map_or("is sealed into the program".into(), |(what, _)| what);
                lines += &format!("\n    brings {} {}, which {what}", library.language, shown(library));
            }
            if let Some(why) = &package.scripts {
                lines += &format!("\n    scripts: {why}");
            }
        }
        for package in self.own.packages.iter().filter(|package| package.language != LIDRA) {
            let mut modules: Vec<&str> = imports.iter().filter(|import| import.library.language == package.language && packages::package_in(&self.packages, &package.language, &import.library.name) == package.name).map(|import| import.by).collect();
            modules.dedup();
            let modules = if modules.is_empty() { "another program".into() } else { modules.join(", ") };
            lines += &format!("\n  {} {} {} for {modules}", package.language, package.name, if package.system { "from system" } else { &package.version });
            lines += &unsafe_of(&package.language, &package.name);
            if let Some(why) = &package.scripts {
                lines += &format!("\n    scripts: {why}");
            }
            for (library, at) in self.all.iter().filter(|(library, _)| library.language == package.language && packages::package_in(&self.packages, &package.language, &library.name) == package.name) {
                let counted = crate::languages::imports::unsure::counted(&typings_of(files, *at, library));
                let of = if library.name == package.name { String::new() } else { format!(" of {}", library.name) };
                if !counted.is_empty() {
                    lines += &format!("\n    typings{of}: {counted}");
                }
            }
        }
        for (library, _) in self.all.iter().filter(|(library, _)| packages::is_beside(&library.language, &library.name) && imports.iter().any(|import| import.package == 0 && import.library == library)) {
            let mut modules: Vec<&str> = imports.iter().filter(|import| import.library == library).map(|import| import.by).collect();
            modules.dedup();
            lines += &format!("\n  {} {} for {}{}", library.language, library.name, modules.join(", "), unsafe_of(&library.language, &library.name));
        }
        for engine in ENGINES.iter().filter(|engine| self.has_engine(engine.language)) {
            let access = self.access(engine.language);
            // @spec JAVA-012
            let reach = match engine.language {
                "java" => "anything, since nothing holds it back".into(),
                PAGE => {
                    lines += "\n  js on the page may reach: all of it, and the network";
                    continue;
                }
                _ if access.is_empty() => "nothing outside themselves".into(),
                _ => access.join(", "),
            };
            lines += &format!("\n  {} together may reach: {reach}", engine.language);
        }
        lines
    }
}
