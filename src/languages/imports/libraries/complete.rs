//! Fills in the typings of the libraries that a program imports.

use super::*;

/// The name and text of a library's typings, with what the typings of the packages that
/// use it have and the program's own do not. Those of a library that only packages use
/// stay theirs.
// @spec PUB-024
pub(super) fn with_brought(packs: &Packs, trees: &[tree::File], library: &Library, name: String, own: &str) -> (String, String) {
    let users: BTreeSet<usize> = imports(trees).iter().filter(|import| import.library == library).map(|import| import.package).collect();
    let mut whole = (name, own.to_string());
    for pack in users.iter().filter(|user| **user > 0).map(|user| &packs.all[*user]) {
        // A file of the package's own goes by its place on this machine.
        let theirs = Path::new(&library.name).strip_prefix(&pack.folder).map_or(library.name.clone(), |rest| rest.to_string_lossy().into_owned());
        let file = packages::typings_file(&library.language, &theirs);
        let text = fs::read_to_string(pack.folder.join(&file)).unwrap_or_default().replacen(&format!("\"{theirs}\""), &format!("\"{}\"", library.name), 1);
        if whole.1.is_empty() {
            if !users.contains(&0) {
                whole.0 = format!("{}/{file}", pack.label);
            }
            whole.1 = text;
            continue;
        }
        let known: Vec<String> = parts(&whole.1).into_iter().map(|(key, _)| key).collect();
        for (_, part) in parts(&text).into_iter().skip(1).filter(|(key, _)| !known.contains(key)) {
            whole.1 += &format!("\n{part}");
        }
    }
    whole
}

/// The parts of a typings file, each with what it is about: `fn trim` for a function.
pub(super) fn parts(text: &str) -> Vec<(String, String)> {
    let mut parts: Vec<(String, String)> = Vec::new();
    for line in text.lines().filter(|line| !line.is_empty()) {
        match parts.last_mut() {
            Some((_, part)) if !line.starts_with(|first: char| first.is_ascii_alphabetic()) => *part += &format!("{line}\n"),
            _ => parts.push((line.split(['(', '<', '{', '=']).next().unwrap_or_default().trim().to_string(), format!("{line}\n"))),
        }
    }
    parts
}

/// Names the first import that needs Clang, where there is none.
// @spec LLVM-002
fn needs_clang(files: &Files, trees: &[tree::File]) -> Result<(), String> {
    let needing = |import: &tree::Import| match &import.from {
        From::Library { library, named, .. } if ["c", "rust", "go"].contains(&library.language.as_str()) => Some((library.name.clone(), *named)),
        _ => None,
    };
    let Some((name, at)) = trees.iter().flat_map(|tree| &tree.imports).find_map(needing) else { return Ok(()) };
    let clang = format!("clang{}", std::env::consts::EXE_SUFFIX);
    if std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()).any(|folder| folder.join(&clang).is_file()) {
        return Ok(());
    }
    let problem = Problem::new(at, format!("{name} needs Clang, and it is not installed")).note(format!("try: {}", crate::compiler::output::build::INSTALL_CLANG));
    Err(crate::compiler::ast::problem::show(files, vec![problem], &vec![None; trees.len()]).trim_end().into())
}

/// Writes into the typings what the program uses and they lack, and holds the rest to
/// the libraries' own types.
// @spec IMP-001, IMP-003, IMP-007, IMP-013, IMP-014
pub fn complete(path: &str, files: &mut Files, trees: &mut Vec<tree::File>, lay_out: bool, libraries: &mut Libraries, problems: &mut Vec<Problem>) -> Result<(), String> {
    needs_clang(files, trees)?;
    let folder = Path::new(path).with_file_name("");
    let memory = Memory::of(&folder.join("typings"));
    let mut held = BTreeSet::new();
    let (c, others): (Vec<_>, Vec<_>) = libraries.all.iter().cloned().partition(|(library, _)| library.language == "c");
    for (library, at) in &c {
        complete_c(&folder, files, trees, lay_out, libraries, library, *at, problems)?;
    }
    // All Go packages are called through one bridge.
    let go: Vec<String> = others.iter().filter(|(library, _)| library.language == "go").map(|(library, _)| library.name.clone()).collect();
    let mut homes = Vec::new();
    for (library, _) in &others {
        homes.push(match library.language.as_str() {
            "rust" => Home::Rust(crates::find(library, &libraries.packages, &folder)?),
            "go" => Home::Go(modules::found(&go, &libraries.packages, &folder)?),
            "python" => Home::Python(libraries.homes["python"].clone()),
            "java" => Home::Java(libraries.homes["java"].clone(), vec![]),
            _ => Home::JavaScript(libraries.homes["js"].clone()),
        });
    }
    let olds: Vec<String> = others.iter().map(|(_, at)| files.0[*at].text.clone()).collect();
    let own = |files: &Files, trees: &[tree::File]| -> Vec<String> { (1..trees.len()).filter(|file| trees[*file].module.is_some()).map(|file| files.0[file].text.clone()).collect() };
    let texts = own(files, trees);
    // Go packages give each other values, so what one offers can need a line in another's.
    // Java's do too.
    let shares = |language: &str| ["go", "java"].contains(&language) && others.iter().filter(|(library, _)| library.language == language).count() > 1;
    let twice: Vec<_> = others.iter().zip(&homes).filter(|((library, _), _)| shares(&library.language)).collect();
    let before = twice.len();
    for (place, ((library, at), home)) in twice.into_iter().chain(others.iter().zip(&homes)).enumerate() {
        let (at, known_problems) = (*at, problems.len());
        // With all others known, what was picked without them is picked anew.
        if before > 0 && place >= before && library.language == "java" {
            put(files, trees, library, at, &olds[place - before]);
        }
        let with_others = with_others(home, files, trees, libraries);
        let home = with_others.as_ref().unwrap_or(home);
        let typings = typings_of(files, at, library);
        let mut known: Vec<String> = typings.shapes.iter().filter(|shape| shape.on.is_none()).map(|shape| shape.name.text.clone()).collect();
        known.extend(typings.held.iter().map(|held| held.name.text.clone()));
        known.extend(typings.types.iter().filter_map(|item| if let tree::ItemKind::Type(def) = &item.kind { Some(def.name.text.clone()) } else { None }));
        let names: Vec<(tree::Name, Option<tree::Name>)> = trees.iter().filter(|tree| tree.library.is_none()).flat_map(|tree| &tree.imports).filter(|import| matches!(&import.from, From::Library { library: of, .. } if of == library)).flat_map(|import| import.names.clone()).collect();
        let mut work = Work {
            library,
            wanted: names.iter().map(|(name, _)| name.text.clone()).filter(|name| !known.contains(name)).collect(),
            page: Page::of(files, &typings),
            texts: texts.iter().map(String::as_str).collect(),
            renamed: names.iter().filter_map(|(name, ours)| ours.as_ref().map(|ours| (name.text.clone(), ours.text.clone()))).collect(),
        };
        let old = files.0[at].text.clone();
        let mut new = if lay_out || old.is_empty() { work.page.text() } else { old.clone() };
        // @spec TYPING-006
        let version = fingerprint(format!("{}\0{}", home.print(), library.name));
        let renewed = lay_out && !memory.holds(&version) && work.renew(home)?;
        held.insert(version);
        // @spec TYPING-010
        if lay_out && !renewed && typings.shapes.iter().any(|shape| shape.mark == reader::Mark::Guess) {
            if let Some((page, said)) = work.loosened(|text| troubles(files, trees, libraries, library, at, text)) {
                put(files, trees, library, at, &old);
                let warnings = said.into_iter().map(|(at, what)| Problem::new(typings.shapes[at].span, format!("warning: {what}"))).collect();
                eprint!("{}", crate::compiler::ast::problem::show(files, warnings, &vec![None; trees.len()]));
                new = page.text();
                work.page = page;
            }
        }
        // A name that another library has looks missing here, until the program is checked.
        if work.is_needed() && (!work.wanted.is_empty() || troubles(files, trees, libraries, library, at, &new) > 0) {
            match work.written(home, |text| troubles(files, trees, libraries, library, at, text))? {
                Ok(text) => new = text,
                Err(lacks) if lacks.names.is_empty() && lacks.several.is_empty() => {
                    let span = names.iter().find(|(name, _)| !known.contains(&name.text)).map_or(Span::default(), |(name, _)| name.span);
                    problems.push(Problem::new(span, format!("{} has no types to read", library.name)).note(format!("write its shapes in {}", files.0[at].name)));
                    new = old.clone();
                }
                Err(lacks) => {
                    report_lacks(lacks, home, library, &names, problems)?;
                    new = old.clone();
                }
            }
        }
        put(files, trees, library, at, &new);
        if place < before {
            problems.truncate(known_problems);
        }
    }
    let shared: Vec<String> = trees.iter().filter(|tree| tree.library.is_some()).flat_map(|tree| &tree.foreign).filter(|(_, from)| go.contains(from)).map(|(name, _)| name.clone()).collect();
    let called: BTreeSet<(String, String)> = others.iter().filter(|(library, _)| library.language == "go").flat_map(|(library, at)| calls(files, *at, library, &texts).into_iter().map(|name| (library.name.clone(), name))).collect();
    // Which types a generic function is called with is known once the program is checked.
    let opens = others.iter().any(|(library, at)| library.language == "go" && typings_of(files, *at, library).shapes.iter().any(|shape| !shape.generics.is_empty() && has_word(&texts, &shape.name.text)));
    for (((library, at), home), old) in others.iter().zip(&homes).zip(olds) {
        let with_others = with_others(home, files, trees, libraries);
        let home = with_others.as_ref().unwrap_or(home);
        let (at, native) = (*at, reader::is_native(&library.language));
        let new = files.0[at].text.clone();
        if native {
            let own: Vec<usize> = (1..trees.len()).filter(|file| trees[*file].module.is_some()).collect();
            let work = Work { library, wanted: vec![], page: Page::of(files, &typings_of(files, at, library)), texts: texts.iter().map(String::as_str).collect(), renamed: vec![] };
            problems.extend(work.shut(&own, &shared, &home.closed(library)?).into_iter().map(|(span, says)| Problem::new(span, says).note(own_file(&library.language))));
        }
        if new != old {
            write(&folder, files, at)?;
        }
        if ["python", "java"].contains(&library.language.as_str()) && how(trees, library).1 {
            libraries.together.push(library.clone());
        }
        if let Home::Java(home, _) = home {
            let names = java::types::whole_names(home, &library.name, &typings_of(files, at, library).names())?;
            libraries.unread.push((library.name.clone(), java::types::unread(home, &names)?));
            libraries.classes.push((library.clone(), names));
        }
        if library.language == "python" {
            let module = typings_of(files, at, library).module.unwrap_or_else(|| python::module_of(&library.name));
            libraries.modules.push((library.clone(), module));
        }

        // Asking takes a second, so it is done once for each text and version.
        let print = fingerprint(format!("{}\0{}\0{new}", home.print(), library.name));
        if (lay_out || native) && problems.is_empty() && !memory.holds(&print) {
            hold_to_own_types(files, at, library, home, native, problems)?;
        }
        held.insert(print);
        if native && problems.is_empty() {
            build_native(home, library, at, &others, files, trees, &texts, &called, opens, libraries)?;
        }
    }
    if lay_out && problems.is_empty() && !held.is_empty() {
        memory.keep(held);
    }
    // @spec IMP-044
    if problems.is_empty() {
        for ((library, at), home) in others.iter().zip(&homes).filter(|(_, home)| matches!(home, Home::JavaScript(_) | Home::Python(_) | Home::Java(..))) {
            let text = files.0[*at].text.clone();
            if troubles(files, trees, libraries, library, *at, &text) > 0 {
                let with_others = with_others(home, files, trees, libraries);
                trees[*at].forms = typer::forms(files, &typings_of(files, *at, library), with_others.as_ref().unwrap_or(home), library, &files.0[*at].name)?;
            }
        }
    }
    rename_errors(files, trees, libraries, problems);
    Ok(())
}

/// Reports the names that a program imports and a library lacks, or has and Lidra cannot call.
fn report_lacks(lacks: typer::Lacks, home: &Home, library: &Library, names: &[(tree::Name, Option<tree::Name>)], problems: &mut Vec<Problem>) -> Result<(), String> {
    let shut = home.closed(library)?;
    for (name, modules) in &lacks.several {
        for span in names.iter().filter(|(known, _)| known.text == *name).map(|(known, _)| known.span) {
            let (says, more) = typer::in_modules(library, name, modules);
            problems.push(Problem::new(span, says).note(more));
        }
    }
    for (name, has) in lacks.names {
        // @spec RUST-008
        if let Some((_, _, why)) = shut.iter().find(|(on, known, _)| on.is_empty() && *known == name) {
            let span = names.iter().find(|(known, _)| known.text == name).map_or(Span::default(), |(known, _)| known.span);
            problems.push(Problem::new(span, typer::closed(library, &name, why)).note(own_file(&library.language)));
            continue;
        }
        for (span, _) in names.iter().filter(|(known, _)| known.text == name).map(|(known, _)| (known.span, ())) {
            problems.push(Problem::new(span, typer::lacks(library, &name, &has)).note(format!("try: lidra guide {} {}", library.language, library.name)));
        }
    }
    Ok(())
}

/// Reports where a library's typings and its own types say something else.
fn hold_to_own_types(files: &Files, at: usize, library: &Library, home: &Home, native: bool, problems: &mut Vec<Problem>) -> Result<(), String> {
    for (span, says) in typer::differs(files, &typings_of(files, at, library), home, library)? {
        problems.push(match says {
            Some(says) => {
                let problem = Problem::new(span, format!("{}'s own types say otherwise", library.name)).note(format!("they say: {says}"));
                if native { problem } else { problem.note("try: own \"why this line is right\"") }
            }
            None => Problem::new(span, format!("this line is what {}'s own types say, so it needs no own", library.name)),
        });
    }
    Ok(())
}

/// Builds what calls a Rust or Go library, with the glue that the program's calls need.
/// One of Go whose generic functions are called waits until the program is checked.
#[allow(clippy::too_many_arguments)]
fn build_native(home: &Home, library: &Library, at: usize, others: &[(Library, usize)], files: &Files, trees: &[tree::File], texts: &[String], called: &BTreeSet<(String, String)>, opens: bool, libraries: &mut Libraries) -> Result<(), String> {
    let with_glue;
    let home = match home {
        Home::Go(found) if !opens => {
            with_glue = Home::Go(found.glued(&called, &BTreeSet::new())?);
            &with_glue
        }
        Home::Rust(found) => {
            with_glue = Home::Rust(found.glued(&calls(files, at, library, &texts).into_iter().collect())?);
            &with_glue
        }
        home => home,
    };
    let (direct, together, access) = how(trees, library);
    let built = match home {
        Home::Rust(found) => found.build(library, direct, together, access, libraries.how)?,
        Home::Go(found) => {
            // Those that run in the same place reach what any of them may.
            let same: Vec<(String, bool, String)> = others.iter().filter(|(other, _)| other.language == "go").map(|(other, _)| (other, how(trees, other))).filter(|(_, (other, ..))| *other == direct).map(|(other, (_, together, access))| (other.name.clone(), together, access)).collect();
            let together = same.iter().any(|(_, together, _)| *together);
            let reach: Vec<(String, String)> = same.into_iter().map(|(name, _, access)| (name, access)).collect();
            if opens {
                let waiting = libraries.waiting.get_or_insert_with(|| Waiting { found: found.clone(), called: called.clone(), imports: vec![] });
                waiting.imports.push(Reached { library: library.clone(), direct, together, reach });
                return Ok(());
            }
            found.build(library, direct, together, &reach, libraries.how)?
        }
        Home::JavaScript(_) | Home::Python(_) | Home::Java(..) => unreachable!("an engine runs these as they are"),
    };
    libraries.keep(built);
    Ok(())
}

/// Names in a row, with an `or` before the last.
pub(super) fn any_of(names: &[String]) -> String {
    match names {
        [before @ .., last] if !before.is_empty() => format!("{} or {last}", before.join(", ")),
        _ => names.concat(),
    }
}

/// The functions of a library that the program calls and that take one of its own or may
/// wait, by the names that a bridge has for them.
// @spec GLUE-018
pub(super) fn calls(files: &Files, at: usize, library: &Library, texts: &[String]) -> Vec<String> {
    let typings = typings_of(files, at, library);
    let takes = typings.shapes.iter().filter(|shape| (library.language == "rust" || shape.params.iter().any(|param| reader::typings::function_in(&param.kind).is_some())) && has_word(texts, &shape.name.text));
    takes.map(reader::typings::own_name).collect()
}

pub(super) fn has_word(texts: &[String], name: &str) -> bool {
    texts.iter().any(|text| text.split(|letter: char| !letter.is_alphanumeric() && letter != '_').any(|word| word == name))
}

/// A home of Java libraries, with the types that the program has from all of them by now.
// @spec JAVA-019
pub(super) fn with_others(home: &Home, files: &Files, trees: &[tree::File], libraries: &Libraries) -> Option<Home> {
    let Home::Java(folder, _) = home else { return None };
    let mut others: Vec<String> = Vec::new();
    for import in imports(trees).iter().filter(|import| import.library.language == "java") {
        others.extend(import.names.iter().map(|(name, _)| format!("{}{}@{}", java::types::OTHER, name.text, import.library.name)));
    }
    for (library, at) in libraries.all.iter().filter(|(library, _)| library.language == "java") {
        for (name, whole, from) in typings_of(files, *at, library).names() {
            let place = whole.map_or_else(|| format!("@{}", from.as_ref().unwrap_or(&library.name)), |whole| format!("={whole}"));
            others.push(format!("{}{name}{place}", java::types::OTHER));
        }
    }
    others.sort();
    others.dedup();
    Some(Home::Java(folder.clone(), others))
}

/// The same for a C library, going by its header. Then builds what calls it.
// @spec CLIB-001, CLIB-021, CLIB-022
#[allow(clippy::too_many_arguments)]
pub(super) fn complete_c(folder: &Path, files: &mut Files, trees: &mut [tree::File], lay_out: bool, libraries: &mut Libraries, library: &Library, at: usize, problems: &mut Vec<Problem>) -> Result<(), String> {
    let typings = typings_of(files, at, library);
    let found = clang::find(library, &libraries.packages, folder, typings.header.as_deref())?;
    let known = |name: &str| {
        let records = typings.types.iter().filter_map(|item| if let tree::ItemKind::Type(def) = &item.kind { Some(&def.name.text) } else { None });
        typings.shapes.iter().filter(|shape| shape.on.is_none()).map(|shape| &shape.name.text).chain(typings.held.iter().map(|held| &held.name.text)).chain(records).any(|known| known == name)
    };
    let mut names: Vec<(String, Span)> = Vec::new();
    for import in trees.iter().flat_map(|tree| &tree.imports).filter(|import| matches!(&import.from, From::Library { library: of, .. } if of == library)) {
        for (name, _) in &import.names {
            if !known(&name.text) && !names.iter().any(|(other, _)| *other == name.text) {
                names.push((name.text.clone(), name.span));
            }
        }
    }
    let old = files.0[at].text.clone();
    let more = match clang::wanted(library, &found, &typings, &names) {
        Ok(more) => more,
        Err(wrong) => {
            problems.extend(wrong);
            return Ok(());
        }
    };
    let mut new = if old.is_empty() { format!("typings for c \"{}\"\n{more}", library.name) } else { old.clone() + &more };
    put(files, trees, library, at, &new);
    if lay_out || !more.is_empty() {
        new = Page::of(files, &typings_of(files, at, library)).text();
        put(files, trees, library, at, &new);
    }
    if new != old {
        write(folder, files, at)?;
    }
    let typings = typings_of(files, at, library);
    let wrong = clang::differs(library, &found, files, &typings);
    if !wrong.is_empty() || !problems.is_empty() {
        problems.extend(wrong);
        return Ok(());
    }
    let of_it = |import: &Import| import.library == library;
    let mut errors: Vec<String> = imports(trees).into_iter().filter(of_it).flat_map(|import| import.says).filter_map(|says| if let SaysKind::Error { theirs, .. } = &says.kind { Some(theirs.clone()) } else { None }).collect();
    errors.sort();
    errors.dedup();
    let (direct, together, access) = how(trees, library);
    match clang::build(library, &found, &typings, &errors, direct, together, access, libraries.how)? {
        Ok(mut built) => {
            if libraries.race && !matches!(built.place, Place::Sealed(_)) {
                built.watch = Some(clang::watch(&built, &found)?);
            }
            if let Some(old) = &found.locked {
                let sealed = matches!(built.place, Place::Sealed(_));
                match &built.place {
                    // @spec LIB-013
                    Place::Helper(_, why) if old.sealed && !together => {
                        let span = trees.iter().flat_map(|tree| &tree.imports).find_map(|import| match &import.from {
                            From::Library { library: of, named, .. } if of == library => Some(*named),
                            _ => None,
                        });
                        let (why, more) = why.split_once("\n  ").unwrap_or((why, ""));
                        let mut problem = Problem::new(span.unwrap_or_default(), format!("{} was sealed into the program, and now cannot be, since {why}", library.name));
                        if !more.is_empty() {
                            problem = problem.note(more.to_string());
                        }
                        problems.push(problem.note(format!("or, to run it in a helper: take the word sealed out of its line in {}", packages::LOCK)));
                    }
                    _ => sources::lock(if folder.as_os_str().is_empty() { Path::new(".") } else { folder }, &library.name, Some(&sources::Locked { sealed, ..old.clone() }))?,
                }
            }
            libraries.built.push(built);
        }
        Err(wrong) => problems.extend(wrong),
    }
    Ok(())
}

/// What a library's imports say: whether it is called directly, whether it may run
/// several calls at once, and what it may reach.
pub(super) fn how(trees: &[tree::File], library: &Library) -> (bool, bool, String) {
    let (mut direct, mut together, mut access) = (false, false, BTreeSet::new());
    for says in imports(trees).into_iter().filter(|import| import.library == library).flat_map(|import| import.says) {
        match &says.kind {
            SaysKind::Unsafe(_) => direct = true,
            SaysKind::Together => together = true,
            SaysKind::Access(kinds) => access.extend(kinds.iter().map(|kind| kind.text.clone())),
            SaysKind::AccessEverything(_) => drop(access.insert("everything".into())),
            _ => {}
        }
    }
    (direct, together, access.into_iter().collect::<Vec<_>>().join(" "))
}

/// The way to call what Lidra cannot call by itself.
pub(super) fn own_file(language: &str) -> String {
    format!("try: a small {} file beside the program with a function that calls it", packages::language_name(language))
}

pub(super) fn write(folder: &Path, files: &Files, at: usize) -> Result<(), String> {
    if !files.0[at].name.starts_with(OWN) {
        return Ok(());
    }
    let place = folder.join(&files.0[at].name);
    fs::create_dir_all(place.with_file_name("")).and_then(|()| fs::write(&place, &files.0[at].text)).map_err(|why| format!("Lidra could not write {}: {why}", place.display()))?;
    crate::say(&format!("Wrote {}", files.0[at].name));
    Ok(())
}

pub(super) fn typings_of(files: &Files, at: usize, library: &Library) -> reader::Typings {
    if files.0[at].text.is_empty() { Default::default() } else { reader::typings(&files.0[at].text, at, library).0 }
}
