//! Puts the libraries beside a built program, and tells its C about them.

use super::*;
use crate::compiler::steps::code::{call, letters, made, name, Code, Function, Item, Line, Of};

impl Libraries {
    pub(super) fn access(&self, language: &str) -> Vec<String> {
        let mut access: Vec<String> = self.access.iter().filter(|(of, _)| of == language).map(|(_, kind)| kind.clone()).collect();
        access.sort();
        access.dedup();
        access
    }

    /// The programs that stand beside a built program and run its libraries.
    pub fn helpers(&self, checked: &Checked, program: &Path) -> Vec<PathBuf> {
        let reached = self.reached(checked);
        let helped = reached.iter().filter_map(|library| self.built(library)).filter(|built| matches!(built.place, Place::Helper(..)));
        let mut files: Vec<PathBuf> = helped.map(|built| helper_of(program, &built.library)).collect();
        files.dedup();
        files
    }

    /// Puts the packages beside a built program, and says what else it needs.
    // @spec PKG-030, IMP-042
    pub fn beside(&self, checked: &Checked, program: &Path) -> Result<String, String> {
        let mut needs = Vec::new();
        let reached = self.reached(checked);
        // @spec CLIB-024
        for built in reached.iter().filter_map(|library| self.built(library)) {
            if self.packages.packages.iter().any(|package| package.system && package.language == built.library.language && package.name == built.library.name) {
                needs.push(built.library.name.clone());
            }
            let Place::Helper(helper, _) = &built.place else { continue };
            let file = helper_of(program, &built.library);
            if needs.iter().any(|need| need.contains(&*file.file_name().unwrap_or_default().to_string_lossy())) {
                continue;
            }
            let shown = file.file_name().unwrap_or_default().to_string_lossy().into_owned();
            // An older copy may be running, and a running program cannot be written over.
            let _ = fs::remove_file(&file);
            fs::copy(helper, &file).map_err(|why| format!("Lidra could not write {shown}: {why}"))?;
            needs.push(format!("the file {shown} beside the program"));
        }
        let mut parts = Vec::new();
        for engine in ENGINES.iter().filter(|engine| reached.iter().any(|library| self.engine_of(library) == engine.language)) {
            let Some(need) = self.need(engine.language) else { continue };
            let mut name = program.with_extension("").into_os_string();
            name.push(format!(".{}", engine.language));
            let folder = PathBuf::from(name);
            let shown = folder.file_name().unwrap_or_default().to_string_lossy().into_owned();
            if folder.exists() {
                if !folder.join(engine.helper).exists() {
                    return Err(format!("The program needs its packages in {shown}, and that holds something else."));
                }
                fs::remove_dir_all(&folder).map_err(|why| format!("Lidra could not write {shown}: {why}"))?;
            }
            let from = &self.homes[engine.language];
            copy(from, &folder).and_then(|()| python::copy_packages(from, &folder, copy)).map_err(|why| format!("Lidra could not write {shown}: {why}"))?;
            parts.push(format!("{}{} {}{}, and the folder {shown} beside the program", if need.exactly { "exactly " } else { "" }, packages::runtime_name(&need.runtime), need.version, if need.exactly { "" } else { " or newer" }));
        }
        let more = if needs.is_empty() { String::new() } else { format!("\nAnother machine needs {}.", needs.join(", and ")) };
        Ok(if parts.is_empty() { more } else { format!("\nAnother machine needs {}.{more}", parts.join(". It needs ")) })
    }

    /// What every program with these libraries inside is built with.
    pub fn linked(&self) -> Vec<String> {
        let mut linked: Vec<String> = Vec::new();
        for part in self.built.iter().flat_map(|built| &built.linked) {
            // Sealed libraries share a part.
            if !is_file(part) || !linked.contains(part) {
                linked.push(part.clone());
            }
        }
        linked
    }

    /// What the runtime that calls C libraries has to know of them, and the functions of the
    /// program that they call.
    pub fn setup_c(&self, host: Host) -> (Vec<(String, Item)>, Vec<String>) {
        // How each is called: by what, and whether that keeps it apart.
        let called = |built: &clang::Built| -> Option<(String, bool)> {
            match (host, &built.place, &built.inside) {
                (Host::Wasm | Host::Package, _, Some(Ok(Inside::Sealed(whole)))) => Some((whole.entry.clone(), true)),
                (Host::Program | Host::Package, Place::Direct(entry), _) | (Host::Wasm, _, Some(Ok(Inside::Direct(entry, _)))) => Some((entry.clone(), false)),
                (Host::Program, Place::Sealed(entry), _) => Some((entry.clone(), true)),
                _ => None,
            }
        };
        let letter = || Of::Fixed(Of::Byte.into());
        let answers = || [Of::Byte.at().at(), Of::Int.at()];
        let function = |takes: Vec<Of>, body| Function::new(None, takes.into_iter().zip(["a", "b", "c", "d", "e", "f", "g", "h"]).map(|(of, name)| (of, name.to_string())).collect(), body);
        let (mut items, mut rows, mut asks) = (Vec::new(), Vec::new(), Vec::new());
        for (at, built) in self.built.iter().enumerate() {
            // Go packages that run in the same place are one library to the program.
            let is_same = |other: &clang::Built| other.library.language == built.library.language && other.print == built.print && matches!(other.place, Place::Direct(_)) == matches!(built.place, Place::Direct(_));
            let same = self.built.iter().position(is_same).unwrap_or_default();
            let of = if built.library.language == "go" { "Go" } else { &built.library.name };
            let helper = match (host, &built.place) {
                (Host::Program, Place::Helper(helper, _)) => helper.to_string_lossy().into_owned(),
                (Host::Package, Place::Helper(..)) => beside(&built.library),
                _ => String::new(),
            };
            let watched = built.watch.as_ref().and_then(Watch::helper).map(|helper| helper.to_string_lossy()).unwrap_or_default();
            let entry = called(built);
            let [direct, sealed] = [false, true].map(|apart| entry.as_ref().filter(|(_, is_apart)| *is_apart == apart).map_or(Code::None, |(entry, _)| name(entry.as_str()).cast(Of::Native(if apart { "cc_sealed" } else { "cc_direct" }).at())));
            // @spec CLIB-023
            rows.push(vec![
                letters(&built.print),
                letters(reader::typings::stands_for(&built.library)),
                letters(of),
                letters(beside(&built.library)),
                letters(&helper),
                letters(watched.as_bytes()),
                letters(&built.access),
                if built.together && !matches!(entry, Some((_, true))) { 4 } else { 1 }.into(),
                same.into(),
                i32::from(built.glued).into(),
                direct,
                sealed,
            ]);
            let Some((entry, apart)) = entry else { continue };
            let takes = if apart { [vec![letter(), letter(), Of::Int], answers().into(), vec![letter(), Of::Any, Of::Byte.at()]].concat() } else { [vec![letter()], answers().into()].concat() };
            items.push((entry.clone(), Item::Outside { does: function(takes, vec![]), here: false }));
            let ask = format!("{entry}_ask");
            if built.glued && !asks.contains(&ask) {
                let takes = [vec![letter(), Of::Int], answers().into()].concat();
                items.push((ask.clone(), Item::Outside { does: function(takes, vec![Line::Do(call!("cc_asked", at, "a", "b", "c", "d"))]), here: true }));
                asks.push(ask);
            }
        }
        // A row is never empty in C.
        let count = rows.len().max(1);
        if rows.is_empty() {
            rows.push([vec![letters(""); 7], vec![1.into(), 0.into(), 0.into(), Code::None, Code::None]].concat());
        }
        items.extend([("cc_count".into(), Item::Known(Of::Small, count.into())), ("cc_state".into(), Item::Cell(Of::Row(Of::Native("cc_known").into(), count))), ("cc_libraries".into(), Item::Rows("cc_library", rows))]);
        (items, asks)
    }

    /// Whether some library calls functions of the program.
    pub fn glued(&self) -> bool {
        self.built.iter().any(|built| built.glued)
    }

    /// What the runtime that talks to the engines has to know of the program.
    pub fn setup(&self, program: &str, host: Host) -> Vec<(&'static str, Item)> {
        let mut rows = Vec::new();
        for engine in self.engines() {
            let need = self.need(engine.language);
            let home = match self.homes.get(engine.language) {
                Some(_) if host == Host::Package => engine.language.into(),
                home => home.map(|home| home.to_string_lossy().into_owned()).unwrap_or_default(),
            };
            let commands = (0..3).map(|at| engine.commands.get(at).map_or(Code::None, letters)).collect();
            rows.push(vec![
                letters(engine.language),
                letters(engine.title),
                letters(engine.install),
                made(Of::Row(Of::Fixed(Of::Byte.into()).into(), 3), commands),
                letters(engine.helper),
                letters(need.map_or("0", |need| &need.version)),
                letters(&home),
                letters(self.access(engine.language).join(" ")),
                letters(self.loaded(engine.language)),
                Code::Bool(need.is_some_and(|need| need.exactly)),
                if engine.language == PAGE { Code::None } else { name(format!("{}_starts", engine.language)) },
            ]);
        }
        vec![
            ("far_program", Item::Known(Of::Fixed(Of::Byte.into()), letters(program))),
            ("far_count", Item::Known(Of::Small, rows.len().into())),
            ("far_all", Item::Rows("far_facts", rows)),
            ("page_free", Item::Flag(self.browser.is_some())),
        ]
    }

    /// The engines that the program has, in the order that its C knows them. There is
    /// always one, since C has no empty list.
    pub(super) fn engines(&self) -> Vec<&'static Engine> {
        ENGINES.iter().filter(|engine| engine.language == "js" || self.has_engine(engine.language)).collect()
    }

    /// The language of each engine that the program has libraries for, and its place.
    pub fn started(&self) -> Vec<(usize, &'static str)> {
        self.engines().into_iter().map(|engine| engine.language).enumerate().filter(|(_, language)| *language != PAGE && self.has_engine(language)).collect()
    }

    /// Where the page stands among the engines, if some library runs there.
    pub fn place_of_page(&self) -> Option<usize> {
        self.engines().iter().position(|engine| engine.language == PAGE)
    }

    /// What an engine loads when it starts, as JSON.
    pub(super) fn loaded(&self, language: &str) -> String {
        let of_it = self.all.iter().filter(|(library, _)| self.engine_of(library) == language);
        let names: Vec<String> = match language {
            "java" => self.classes.iter().map(|(library, names)| {
                let names: Vec<String> = names.iter().map(|(name, whole)| format!("\"{name}\":\"{whole}\"")).collect();
                format!("{{\"name\":\"{}\",\"classes\":{{{}}},\"together\":{}}}", library.name, names.join(","), self.together.contains(library))
            }).collect(),
            "python" => self.modules.iter().map(|(library, module)| format!("{{\"name\":\"{module}\",\"of\":\"{}\",\"together\":{}}}", library.name, self.together.contains(library))).collect(),
            _ => of_it.map(|(library, _)| format!("\"{}\"", library.name)).collect(),
        };
        format!("[{}]", names.join(","))
    }
}
