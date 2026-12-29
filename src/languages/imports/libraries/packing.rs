//! What a program is built with as WebAssembly or as a package, and what stays outside.

use super::*;
use crate::compiler::steps::kinds;

impl Libraries {
    /// Whether this program says that it must be possible to build it so: as `page` or
    /// `wasm`, or for a system.
    // @spec WASM-006, SYS-031
    pub fn must_build(&self, name: &str, what: &str) -> bool {
        self.packages.program == name && self.packages.builds.iter().any(|known| known == what)
    }

    /// The version of this program, and the languages it must have a package for.
    // @spec CALLED-007, CALLED-008
    pub fn exports(&self, name: &str) -> (Option<&str>, &[(String, Option<String>)]) {
        if self.packages.program == name { (self.packages.version.as_deref(), &self.packages.exports) } else { (None, &[]) }
    }

    /// What the imports of a library say about it.
    pub(super) fn says<'t>(&self, checked: &Checked<'t>, library: &Library) -> Vec<&'t SaysKind> {
        imports(checked.world.trees).into_iter().filter(|import| import.library == library).flat_map(|import| import.says).map(|says| &says.kind).collect()
    }

    /// The libraries that the program needs beside it, so that it cannot be WebAssembly,
    /// each with where it is imported and why.
    // @spec WASM-005, WASM-040
    pub fn left_outside(&self, checked: &Checked) -> Vec<(Span, String, String)> {
        let place = |of: &Library| imports(checked.world.trees).iter().find(|import| import.library == of).map_or(Span::default(), |import| import.span);
        let why = |library: &Library| self.built(library).and_then(|built| built.inside.as_ref()?.as_ref().err().cloned());
        self.reached(checked).into_iter().filter_map(|library| Some((place(library), library.name.clone(), why(library)?))).collect()
    }

    /// What a program that is WebAssembly is built with.
    // @spec WASM-040
    pub fn inside(&self, on: Target) -> Result<Vec<String>, String> {
        let mut linked: Vec<String> = Vec::new();
        for built in &self.built {
            let parts = match &built.inside {
                Some(Ok(Inside::Sealed(whole))) => seal::linked(whole, &built.library.name, self.how.fast, seal::On::Wasm(on))?,
                Some(Ok(Inside::Direct(_, parts))) => parts.clone(),
                _ => continue,
            };
            linked.extend(parts.into_iter().filter(|part| !linked.contains(part)).collect::<Vec<_>>());
        }
        Ok(linked)
    }

    pub(super) fn keep(&mut self, mut built: clang::Built) {
        if self.race && !matches!(built.place, Place::Sealed(_)) {
            built.watch = Some(Watch::No(format!("Lidra can watch only C, and {} libraries are not", packages::language_name(&built.library.language))));
        }
        self.built.push(built);
    }

    /// Builds what calls Go's generic functions, for the types that the program calls them
    /// with, or says which ones they cannot take.
    // @spec GO-017, GO-018
    pub fn settle(&mut self, checked: &Checked) -> Result<Vec<Problem>, String> {
        let Some(Waiting { found, called, imports }) = self.waiting.take() else { return Ok(vec![]) };
        let world = &checked.world;
        let (mut problems, mut opened) = (Vec::new(), BTreeSet::new());
        for (id, types, span) in crate::compiler::output::emit::open_calls(checked, self, world.trees.len()) {
            let info = &world.functions[id];
            let Some(library) = world.trees[info.file].library.as_ref().filter(|library| library.language == "go") else { continue };
            let mut kinds = Vec::new();
            for (open, of) in found.opens(&library.name, &info.name)?.iter().zip(&types) {
                let kind = kinds::kind_of(of);
                if !open.can.iter().any(|can| can == kind) {
                    let numbers = open.can.len() == 11 && open.can.iter().any(|can| can == "Text");
                    let can = if numbers { "numbers and Text".into() } else { any_of(&open.can) };
                    let problem = Problem::new(span, format!("{} takes {can} here, and {} is {}", info.name, open.name, world.name(of)));
                    // A number with a point is a Decimal unless its type is said.
                    let float = *of == Type::DECIMAL && open.can.iter().any(|can| can == "Float");
                    problems.push(if float { problem.note("try: a Float, such as const size: Float = 1.5") } else { problem });
                } else if let (true, "closed", Some(why)) = (open.compares, kind, world.broken(of, Promise::Equal)) {
                    problems.push(Problem::new(span, format!("{} compares what it is given, and {why}", info.name)));
                }
                kinds.push(kind);
            }
            if !kinds.is_empty() {
                opened.insert(modules::Opened { library: library.name.clone(), name: info.name.clone(), kinds });
            }
        }
        if !problems.is_empty() {
            problems.dedup_by(|a, b| a.span == b.span);
            return Ok(problems);
        }
        let found = found.glued(&called, &opened)?;
        for Reached { library, direct, together, reach } in &imports {
            self.keep(found.build(library, *direct, *together, reach, self.how)?);
        }
        Ok(vec![])
    }

    /// The libraries that a package cannot bring along, each with why. Those that nobody
    /// asked about are not among them.
    // @spec CARRIED-001
    pub fn left_behind(&self, checked: &Checked) -> Vec<(Span, &Library, String)> {
        let place = |of: &Library| imports(checked.world.trees).iter().find(|import| import.library == of).map_or(Span::default(), |import| import.span);
        let why = |library: &Library| {
            let built = self.built(library)?;
            match (&built.inside, &built.place) {
                (Some(Ok(Inside::Sealed(_))), _) | (None, _) | (_, Place::Helper(..)) => None,
                (_, Place::Direct(_)) if built.linked.iter().all(|part| is_file(part) || part == "-lm") => None,
                (Some(Err(why)), _) => Some(format!("its import says unsafe and {why}")),
                _ => Some("its import says unsafe and it needs other libraries of this system".into()),
            }
        };
        self.all.iter().filter_map(|(library, _)| Some((place(library), library, why(library)?))).collect()
    }

    /// What a package for programs in other languages is built with.
    // @spec CARRIED-001
    pub fn packed(&self) -> Result<Vec<String>, String> {
        let mut linked: Vec<String> = Vec::new();
        for built in &self.built {
            let parts = match &built.inside {
                Some(Ok(Inside::Sealed(whole))) => seal::linked(whole, &built.library.name, true, seal::On::Package)?,
                _ => built.linked.iter().filter(|part| is_file(part)).cloned().collect(),
            };
            linked.extend(parts.into_iter().filter(|part| !linked.contains(part)).collect::<Vec<_>>());
        }
        Ok(linked)
    }

    /// Why a function that uses a library has to run outside WebAssembly, if it does.
    // @spec CALLED-004, CALLED-005
    pub fn outside(&self, library: &Library) -> Option<String> {
        if let Some(runtime) = packages::runtime_of(&library.language) {
            return Some(format!("which runs in {}", packages::runtime_name(runtime)));
        }
        let built = self.built(library)?;
        match &built.inside {
            Some(Err(_)) if matches!(built.place, Place::Helper(..)) => Some("which runs in a helper".into()),
            Some(Err(why)) => Some(format!("and {why}")),
            _ if built.access.is_empty() => None,
            _ => Some(format!("which may reach {}", built.access.replace(' ', ", "))),
        }
    }

    /// Puts the helpers that a package needs in a folder, and says whether there are any.
    // @spec CARRIED-003
    pub fn pack_helpers(&self, to: &Path) -> Result<bool, String> {
        let wrong = |why: std::io::Error| format!("Lidra could not write {}: {why}", to.display());
        fs::create_dir_all(to).map_err(wrong)?;
        let mut any = false;
        for built in &self.built {
            if let (Place::Helper(helper, _), false) = (&built.place, matches!(built.inside, Some(Ok(_)))) {
                fs::copy(helper, to.join(beside(&built.library))).map_err(wrong)?;
                any = true;
            }
        }
        for (language, from) in &self.homes {
            let folder = to.join(language);
            copy(from, &folder).and_then(|()| python::copy_packages(from, &folder, copy)).map_err(wrong)?;
            any = true;
        }
        Ok(any)
    }
}
