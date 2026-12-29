//! Asks a library what it offers, with the tools of its language.

use super::*;

/// Asks what a library offers under these names, or all of it. Gives nothing for a
/// library without types.
// @spec JS-001, TYPING-001, TYPING-002
pub fn offer(home: &Home, library: &Library, names: &[String], called: &BTreeSet<String>) -> Result<Option<Offer>, String> {
    let home = match home {
        Home::JavaScript(folder) => folder,
        Home::Python(folder) => return ask(&crate::languages::python::tools()?, folder, library, names, called, false),
        Home::Java(folder, others) => return ask(Path::new(""), folder, library, &if names.is_empty() { vec![] } else { [names, others].concat() }, called, false),
        Home::Rust(found) => return Ok(Some(found.offer(names))),
        Home::Go(found) => return Ok(Some(found.offer(&library.name, names)?)),
    };
    let tools = tools()?;
    if let Some(offer) = ask(&tools, home, library, names, called, false)? {
        return Ok(Some(offer));
    }
    let Some((folder, by)) = community(home, library)? else { return Ok(None) };
    Ok(ask(&tools, &folder, library, names, called, false)?.map(|offer| Offer { by: Some(by), ..offer }))
}

/// The same, and from the library's code where nobody wrote its types down.
// @spec TYPING-003, TYPING-004, TYPING-005
pub(super) fn offer_or_guess(home: &Home, library: &Library, names: &[String], called: &BTreeSet<String>) -> Result<Option<Offer>, String> {
    match (offer(home, library, names, called)?, home) {
        (None, Home::Python(home)) => ask(&crate::languages::python::tools()?, home, library, names, called, true),
        (None, Home::JavaScript(home)) => ask(&tools()?, home, library, names, called, true),
        (found, _) => Ok(found),
    }
}

/// Stands for whatever a type has, for a reader.
pub(super) const ALL: &str = "*";

pub(super) fn ask(tools: &Path, from: &Path, library: &Library, names: &[String], called: &BTreeSet<String>, guess: bool) -> Result<Option<Offer>, String> {
    let called: Vec<&str> = called.iter().map(String::as_str).collect();
    // Types and errors that Lidra has itself.
    let known = crate::LIBRARY.lines().filter_map(|line| line.strip_prefix("type ").or(line.strip_prefix("error "))).filter_map(|line| words_in(line).next());
    let taken = known.chain(["Any", "Text", "Bool", "Int", "Float", "List", "Map", "Set", "Option"]).collect::<Vec<_>>().join(",");
    let is_python = library.language == "python";
    let words = [names.join(","), called.join(","), taken, WORDS.join(","), if guess { "guess" } else if called.contains(&ALL) { "all" } else { "" }.into()];
    let said = match library.language.as_str() {
        "python" => crate::languages::python::types(tools, from, &library.name, &words)?,
        "java" => crate::languages::java::types::types(from, &library.name, &words)?,
        _ => packages::tool(Command::new("node").arg(tools.join("typer.cjs")).arg(tools.join("node_modules/typescript")).arg(from).arg(&library.name).args(&words), "node")?,
    };
    let mut offer = Offer::default();
    for line in said.lines() {
        let parts: Vec<&str> = line.split('\t').collect();
        let text = |at: usize| parts.get(at).unwrap_or(&"").to_string();
        match parts[0] {
            "none" => return Ok(None),
            "guess" => offer.guessed = true,
            "lacks" => offer.lacks.push((text(1), parts[2..].iter().map(|name| name.to_string()).collect())),
            // @spec PY-003
            "module" => offer.module = Some(text(1)),
            "by" => offer.by = Some(text(1)),
            "several" => offer.several.push((text(1), parts[2..].iter().map(|name| name.to_string()).collect())),
            "modules" => offer.modules = parts[1..].iter().map(|name| name.to_string()).collect(),
            // @spec PY-007
            "freed" => offer.freed.push((text(1), text(2))),
            "cases" => offer.types.push((text(1), Body::Cases(parts[2..].iter().map(|name| (name.to_string(), vec![])).collect()))),
            "from" => offer.from.push((text(1), text(2))),
            "named" => offer.whole.push((text(1), text(2))),
            "held" => offer.types.push((text(1), Body::Held)),
            "record" => offer.types.push((text(1), Body::Record(vec![]))),
            "field" => {
                if let Some((_, Body::Record(fields))) = offer.types.last_mut() {
                    fields.push((text(1), text(2)));
                }
            }
            "guessed" => offer.shapes.last_mut().into_iter().for_each(|shape| shape.guessed = true),
            "shape" => offer.shapes.push(Offered { on: text(1).trim_end_matches('.').into(), of: text(1).ends_with('.'), name: text(2), theirs: text(3), guessed: guess, generics: vec![], inputs: vec![], gives: None }),
            "input" => {
                let how = [("needed", How::Needed), ("named", How::Named), ("open", How::Open), ("either", How::Either), ("each", if is_python || library.language == "java" { How::Some } else { How::Each })].into_iter().find(|(word, _)| *word == parts[3]).map_or(How::Option, |(_, how)| how);
                let kinds = parts[4..].iter().map(|kind| kind.to_string()).collect();
                // Python writes a name of two words as Lidra does.
                let known = if is_python { text(1) } else { reader::camel(&text(1)) };
                let theirs = if how != How::Named && known == text(2) { String::new() } else { text(2) };
                if let Some(shape) = offer.shapes.last_mut() {
                    shape.inputs.push(Input { name: text(1), theirs, how, kinds });
                }
            }
            "gives" => {
                if let Some(shape) = offer.shapes.last_mut() {
                    shape.gives = Some(text(1)).filter(|kind| !kind.is_empty());
                }
            }
            "generics" => {
                if let Some(shape) = offer.shapes.last_mut() {
                    shape.generics = parts[1..].iter().map(|name| name.to_string()).collect();
                }
            }
            _ => {}
        }
    }
    Ok(Some(offer))
}

/// The folder with TypeScript in it, fetched once for the machine.
// @spec JS-005
pub(super) fn tools() -> Result<PathBuf, String> {
    let print = &crate::shared::fingerprint::fingerprint(format!("{TYPER}{TYPESCRIPT:?}"))[..16];
    let home = packages::cache().join("types").join(format!("typescript-{print}"));
    fetched(&home, "TypeScript, to read types", |half| {
        packages::npm(half, &[&["install"][..], &TYPESCRIPT].concat())?;
        fs::write(half.join("typer.cjs"), TYPER).map_err(|why| why.to_string())
    })?;
    Ok(home)
}

/// Makes a folder of the cache if it is not there. Made beside and then renamed.
pub fn fetched(home: &Path, what: &str, make: impl FnOnce(&Path) -> Result<(), String>) -> Result<(), String> {
    if home.exists() {
        return Ok(());
    }
    eprintln!("Fetching {what}");
    let half = home.with_extension(format!("half-{}", std::process::id()));
    let made = fs::create_dir_all(&half).and_then(|()| fs::write(half.join("package.json"), "{\"private\": true}")).map_err(|why| format!("Lidra could not write in {}: {why}", half.display())).and_then(|()| make(&half));
    if made.is_err() || crate::shared::names::moved(&half, home).is_err() {
        let _ = fs::remove_dir_all(&half);
    }
    made
}

/// The types that the community wrote for a library: their folder, and their package.
// @spec TYPING-002
pub(super) fn community(home: &Path, library: &Library) -> Result<Option<(PathBuf, String)>, String> {
    let package = packages::package_of(&library.name);
    if packages::is_standard(&library.language, &library.name) {
        return Ok(None);
    }
    let name = format!("@types/{}", package.trim_start_matches('@').replace('/', "__"));
    let ours = read_version(&home.join("node_modules").join(&package))?;
    let folder = packages::cache().join("types").join(format!("{}-{ours}", packages::file_name(&name)));
    let nothing = folder.join("nothing");
    fetched(&folder, &format!("{name}, if there is one"), |half| {
        let major = ours.split('.').next().unwrap_or_default();
        let found = packages::npm(half, &["install", &format!("{name}@{major}")]).or_else(|_| packages::npm(half, &["install", &name]));
        match found {
            Err(why) if !why.contains("E404") => Err(why),
            Err(_) => fs::write(half.join("nothing"), "").map_err(|why| why.to_string()),
            Ok(_) => Ok(()),
        }
    })?;
    if nothing.exists() {
        return Ok(None);
    }
    let version = read_version(&folder.join("node_modules").join(&name))?;
    Ok(Some((folder, format!("{name} {version}"))))
}

pub(super) fn read_version(folder: &Path) -> Result<String, String> {
    let said = packages::tool(Command::new("node").arg("-p").arg("require(process.argv[1]).version").arg(folder.join("package.json")), "node")?;
    Ok(said.trim().to_string())
}
