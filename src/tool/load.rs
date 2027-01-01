//! Gets a program ready to check: reads its file and every file it imports, with Lidra's own library.

use crate::compiler::ast::layout;
use crate::compiler::ast::problem;
use crate::compiler::ast::reader;
use crate::compiler::ast::source;
use crate::compiler::ast::tree;
use crate::compiler::check::checker;
use crate::compiler::check::world;
use crate::languages::c::clang;
use crate::languages::imports::libraries;
use crate::languages::imports::lidra::packs;
use crate::languages::imports::packages;
use crate::languages::js::brought;
use crate::{say, tests_beside, Stop, TESTS};
use libraries::Libraries;
use problem::{show, Problem};
use source::{File, Files, Span};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Reads Lidra's own library, the file given, and every file it imports, each put
/// in Lidra's layout first if `lay_out`.
// @spec STR-001, TOOL-013
pub fn load(path: &str, files: &mut Files, lay_out: bool, race: bool, how: clang::For) -> Result<(Vec<tree::File>, Libraries), Stop> {
    files.0.push(File::new(name_of(path), open(path)?));
    let mut trees = Vec::new();
    let mut problems = Vec::new();
    let mut paths = vec![path.to_string(), path.to_string()];
    // For each file, the one whose tests it holds, if it holds any.
    let mut homes = vec![None, None];
    // The package that each file is in, by its place among them.
    let packs = packs::Packs::of(&Path::new(path).with_file_name(""))?;
    let mut within = vec![0, 0];
    let mut next = 0;
    while next < files.0.len() {
        let home = homes[next];
        let read = |text: &str| if home.is_some() { reader::read_tests(text, next) } else { reader::read(text, next, next == 0) };
        let (mut tree, mut problem) = read(&files.0[next].text);
        // @spec TEST-002
        if let (Some(home), None) = (home, &problem) {
            let name = trees.get(home).and_then(|tree: &tree::File| tree.module.as_ref()).map_or("Shop", |module| module.name.text.as_str());
            if tree.tests_of.as_ref().is_none_or(|of| of.text != name) {
                let span = tree.tests_of.as_ref().map_or(Span::new(next, 0, 0), |of| of.span);
                problem = Some(Problem::new(span, "a tests file starts with the name of the file beside it").note(format!("try: tests for {name}")));
            }
        }
        if lay_out && next > 0 && within[next] == 0 && problem.is_none() {
            if let Some(laid) = put_in_layout(&paths[next], &files.0[next], &tree)? {
                files.0[next] = laid;
                tree = read(&files.0[next].text).0;
            }
        }
        tree.home = home;
        tree.package = within[next];
        if within[next] > 0 {
            packs::without_tests(&mut tree);
        }
        // @spec TEST-001
        if next > 0 && home.is_none() && within[next] == 0 {
            let tests = tests_beside(&paths[next]);
            if Path::new(&tests).exists() {
                files.0.push(File::new(name_of(&tests), open(&tests)?));
                paths.push(tests);
                homes.push(Some(next));
                within.push(0);
            }
        }
        let own = &packs.all[0].packages;
        // @spec PUB-002
        if next == 1 && tree.module.as_ref().is_some_and(|module| module.name.text == own.program) {
            for (module, _) in own.publishes.iter().flat_map(|publishes| &publishes.modules) {
                let there = packs.all[0].file(module);
                if there.exists() {
                    known_file(files, &mut paths, &mut homes, &mut within, &there, &packs.all[0], 0)?;
                }
            }
        }
        // @spec STR-025
        if let Some(module) = tree.module.as_ref().filter(|_| next == 1 && tree.is_bare()) {
            for under in files_under(&Path::new(path).with_file_name(""), &module.name.text) {
                known_file(files, &mut paths, &mut homes, &mut within, &under, &packs.all[0], 0)?;
            }
        }
        for import in &mut tree.imports {
            // What stands beside a package's file is in the package's folder.
            if let (tree::From::Library { library, .. }, 1..) = (&mut import.from, within[next]) {
                if packages::is_beside(&library.language, &library.name) {
                    // @spec PUB-025
                    if packages::runtime_of(&library.language).is_some() {
                        problems.push(Problem::new(import.span, format!("{} brings {}, and a package cannot bring a file of {} yet", packs.all[within[next]].name, library.name, packages::language_name(&library.language))));
                    }
                    library.name = crate::languages::c::header::written(&packs.all[within[next]].folder.join(&library.name));
                }
            }
            let tree::From::Package { name, module, named, file, .. } = &mut import.from else { continue };
            // @spec PUB-011
            let Some(at) = packs.find(within[next], name) else {
                if !packs.unread {
                    problems.push(Problem::new(import.span, format!("{name} is not in {}", packages::FILE)).note(format!("try: lidra add {} {name}", packages::LIDRA)));
                }
                continue;
            };
            let pack = &packs.all[at];
            let offers = pack.offers();
            let wanted = module.as_deref().unwrap_or(offers[0]);
            if !offers.contains(&wanted) {
                problems.push(Problem::new(*named, format!("{name} has no module called {wanted}. It offers {}", packs::and(&offers))));
                continue;
            }
            *file = Some(known_file(files, &mut paths, &mut homes, &mut within, &pack.file(wanted), pack, at)?);
        }
        for import in &tree.imports {
            let (tree::From::Module(module) | tree::From::Tests(module)) = &import.from else { continue };
            let other = Path::new(&paths[next]).with_file_name(packs::file_of(&module.text));
            let other = other.to_string_lossy().into_owned();
            let wanted = if let tree::From::Tests(_) = &import.from { tests_beside(&other) } else { other.clone() };
            if is_among(&paths, &wanted) {
                continue;
            }
            if let Some(missing) = [&other, &wanted].into_iter().rev().find(|path| !Path::new(path).exists()) {
                problems.push(Problem::new(module.span, format!("there is no file {} beside this one", name_of(missing))));
                continue;
            }
            if !is_among(&paths, &other) {
                let at = within[next];
                known_file(files, &mut paths, &mut homes, &mut within, Path::new(&other), &packs.all[at], at)?;
            }
        }
        files.0[next].folder = Path::new(&paths[next]).with_file_name("");
        trees.push(tree);
        problems.extend(problem);
        next += 1;
    }
    let mut libraries = Libraries::default();
    if problems.is_empty() {
        let name = trees.get(1).and_then(|tree: &tree::File| tree.module.as_ref()).map_or("", |module| module.name.text.as_str());
        let listed = how.listed && packs.all[0].packages.builds_of(name).iter().any(|what| ["page", "wasm"].contains(&what.as_str()));
        let how = clang::For { wasm: how.wasm || listed, ..how };
        libraries = libraries::load(path, &packs, files, &mut trees, lay_out, race, how, &mut problems)?;
    }
    if problems.is_empty() {
        rules_of_imports(&mut trees);
        for (at, pack) in packs.all.iter().enumerate() {
            modules_above(&pack.folder, at, files, &mut trees);
        }
        libraries::complete(path, files, &mut trees, lay_out, &mut libraries, &mut problems)?;
        if problems.is_empty() {
            problems = libraries.not_allowed(&trees);
        }
    }
    if problems.is_empty() {
        brought::join(files, &mut trees, libraries.home("js"), &mut problems)?;
    }
    if problems.is_empty() {
        return Ok((trees, libraries));
    }
    if trees.len() == files.0.len() {
        modules_above(&packs.all[0].folder, 0, files, &mut trees);
    }
    let purposes = purposes(files, &trees);
    Err(Stop::Problems(show(files, problems, &purposes)))
}

/// Whether a file is one of the program's. Two paths are the same file whichever way their slashes lean.
fn is_among(paths: &[String], path: &str) -> bool {
    paths[1..].iter().any(|known| Path::new(known) == Path::new(path))
}

/// The place of a file among those of the program, which it joins if it is not there yet.
fn known_file(files: &mut Files, paths: &mut Vec<String>, homes: &mut Vec<Option<usize>>, within: &mut Vec<usize>, path: &Path, pack: &packs::Pack, at: usize) -> Result<usize, Stop> {
    let path = path.to_string_lossy().into_owned();
    if let Some(known) = paths.iter().skip(1).position(|known| Path::new(known) == Path::new(&path)) {
        return Ok(known + 1);
    }
    let name = if at == 0 { name_of(&path) } else { format!("{}/{}", pack.label, name_of(&path)) };
    files.0.push(File::new(name, open(&path)?));
    paths.push(path);
    homes.push(None);
    within.push(at);
    Ok(files.0.len() - 1)
}

/// Puts the rules under an import with those of the file.
// @spec IMP-011
fn rules_of_imports(trees: &mut [tree::File]) {
    for tree in trees {
        let Some(module) = &mut tree.module else { continue };
        for import in &tree.imports {
            let (tree::From::Library { says, .. } | tree::From::Package { says, .. }) = &import.from else { continue };
            module.promises.extend(says.iter().filter_map(|says| if let tree::SaysKind::Rule(rule) = &says.kind { Some(rule.clone()) } else { None }));
        }
    }
}

/// Writes a file in Lidra's layout, unless it is already.
// @spec LANG-060, LANG-064
fn put_in_layout(path: &str, file: &File, tree: &tree::File) -> Result<Option<File>, Stop> {
    let laid = layout::layout(&file.text, tree);
    if laid == file.text {
        return Ok(None);
    }
    fs::write(path, &laid).map_err(|why| format!("Lidra could not write {path}: {why}"))?;
    let changed = layout::changed(&file.text, &laid);
    say(&format!("Put {} in Lidra's layout: {changed} line{} changed.", file.name, if changed == 1 { "" } else { "s" }));
    Ok(Some(File::new(file.name.clone(), laid)))
}

/// Reads the first line of every file that holds a module above one of the program's.
// @spec STR-020
fn modules_above(folder: &Path, at: usize, files: &mut Files, trees: &mut Vec<tree::File>) {
    let mut tried: Vec<String> = Vec::new();
    loop {
        let heads = || trees.iter().filter(|tree| tree.package == at).filter_map(tree::File::head);
        let mut missing = heads().filter_map(|module| module.above.as_ref()).filter(|above| !heads().any(|module| module.name.text == above.text));
        let Some(name) = missing.find(|above| !tried.contains(&above.text)).map(|above| above.text.clone()) else { return };
        let path = folder.join(packs::file_of(&name));
        tried.push(name);
        // Another program's file may be half written, and that is no problem of this one.
        let Ok(text) = open(&path.to_string_lossy()) else { continue };
        let (tree, _) = reader::read(&text, files.0.len(), false);
        files.0.push(File::new(name_of(&path.to_string_lossy()), text));
        trees.push(tree::File { around: tree.module, package: at, ..tree::File::default() });
    }
}

/// The files of a folder whose modules are in this one, directly or through others.
// @spec STR-025
fn files_under(folder: &Path, module: &str) -> Vec<PathBuf> {
    let here = if folder.as_os_str().is_empty() { Path::new(".") } else { folder };
    let mut names: Vec<String> = fs::read_dir(here)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.retain(|name| name.ends_with(".lid") && !name.ends_with(TESTS) && !name.ends_with(".types.lid"));
    names.sort();
    let heads: Vec<(PathBuf, tree::Module)> = names
        .into_iter()
        .filter_map(|name| {
            let path = folder.join(name);
            let text = open(&path.to_string_lossy()).ok()?;
            Some((path, reader::read(&text, 0, false).0.module?))
        })
        .collect();
    let mut under = Vec::new();
    let mut waiting = vec![module];
    while let Some(above) = waiting.pop() {
        for (path, head) in heads.iter().filter(|(_, head)| head.above.as_ref().is_some_and(|name| name.text == above)) {
            if head.name.text != module && !under.contains(path) {
                under.push(path.clone());
                waiting.push(&head.name.text);
            }
        }
    }
    under
}

/// The goal that each file serves, as messages show it.
// @spec TOOL-011
pub fn purposes(files: &Files, trees: &[tree::File]) -> Vec<Option<String>> {
    (0..trees.len())
        .map(|file| {
            let (module, why) = checker::goal_served(trees, checker::home(trees, file))?;
            Some(format!("  {} {}: {}\n", module.word(), module.name.text, world::reason(files, why)))
        })
        .collect()
}

// @spec TOOL-020
fn open(file: &str) -> Result<String, Stop> {
    if Path::new(file).extension().is_none_or(|ending| ending != "lid") {
        return Err(format!("A Lidra file's name ends in .lid, and {file} does not.").into());
    }
    let bytes = fs::read(file).map_err(|why| match why.kind() {
        ErrorKind::NotFound => format!("There is no file called {file}."),
        _ => format!("{file} could not be read: {why}"),
    })?;
    String::from_utf8(bytes).map_err(|_| format!("{file} is not UTF-8 text.").into())
}

pub fn name_of(path: &str) -> String {
    path.rsplit(['/', '\\']).next().unwrap_or(path).to_string()
}
