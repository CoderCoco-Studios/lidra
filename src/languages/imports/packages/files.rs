//! The JavaScript files of the program itself, and the folder that Node runs them from.

use super::*;

/// The JavaScript files of the program that its imports name, and those that these need.
pub fn js_files(folder: &Path, files: &[&str]) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut own: BTreeMap<PathBuf, Vec<u8>> = BTreeMap::new();
    let mut names: Vec<PathBuf> = files.iter().filter(|name| is_js_file(name)).filter_map(|name| within(Path::new(""), name)).collect();
    while let Some(name) = names.pop() {
        if own.contains_key(&name) {
            continue;
        }
        let Ok(text) = fs::read(folder.join(&name)) else { continue };
        // A file may import another that is in the program's folder, and have its types beside it.
        let code = String::from_utf8_lossy(&text);
        for piece in code.split(['"', '\'', '`']).filter(|piece| is_js_file(piece) && !piece.contains(char::is_whitespace)) {
            let Some(other) = within(name.parent().unwrap_or(Path::new("")), piece) else { continue };
            let ends = ["", ".js", ".cjs", ".json", "/index.js"].map(|end| PathBuf::from(format!("{}{end}", other.display())));
            names.extend(ends.into_iter().find(|other| folder.join(other).is_file()));
        }
        for (ending, types) in [("js", "d.ts"), ("mjs", "d.mts"), ("cjs", "d.cts")] {
            if name.extension().is_some_and(|kind| kind == ending) {
                names.push(name.with_extension(types));
            }
        }
        own.insert(name, text);
    }
    own
}

/// A folder for the Node of a program that has files of its own: they stand beside the
/// helper, above the packages that they use.
// @spec IMP-046
pub fn with_files(home: PathBuf, folder: &Path, files: &[&str]) -> Result<PathBuf, String> {
    let own = js_files(folder, files);
    if own.is_empty() {
        return Ok(home);
    }
    let mut all = home.to_string_lossy().into_owned().into_bytes();
    own.iter().for_each(|(name, text)| all.extend([name.to_string_lossy().as_bytes(), b"\0", text, b"\0"].concat()));
    let place = cache().join("js").join(format!("own-{}", &fingerprint(all)[..16]));
    // Node before 22.7 reads a file that ends with .js as its package says.
    let is_module = |(name, text): (&PathBuf, &Vec<u8>)| name.extension().is_some_and(|kind| kind == "js") && String::from_utf8_lossy(text).lines().any(|line| line.starts_with("export ") || line.starts_with("import "));
    let kind = if own.iter().any(is_module) { "module" } else { "commonjs" };
    crate::languages::c::seal::filled(&place, |half| {
        let cannot = |why: std::io::Error| format!("Lidra could not write in {}: {why}", half.display());
        for (name, text) in &own {
            let to = half.join(name);
            fs::create_dir_all(to.with_file_name("")).and_then(|()| fs::write(to, text)).map_err(cannot)?;
        }
        fs::write(half.join("package.json"), format!("{{\"private\": true, \"type\": \"{kind}\"}}")).map_err(cannot)?;
        fs::copy(home.join(HELPER_FILE), half.join(HELPER_FILE)).map_err(cannot)?;
        let packages = home.join("node_modules");
        if packages.exists() {
            linked(&packages, &half.join("node_modules")).map_err(cannot)?;
        }
        Ok(Ok::<(), ()>(()))
    })?
    .expect("what goes wrong here is told above");
    super::real_path(&place).map_err(|why| why.to_string())
}

/// Where a file that another in this folder names is in the program's folder.
pub fn within(folder: &Path, name: &str) -> Option<PathBuf> {
    let mut found = folder.to_path_buf();
    for part in Path::new(name).components() {
        match part {
            Component::Normal(part) => found.push(part),
            Component::CurDir => {}
            Component::ParentDir if found.pop() => {}
            _ => return None,
        }
    }
    Some(found)
}

/// The same files in another folder, without room of their own where the disk can do so.
pub(super) fn linked(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let (from, to) = { let entry = entry?; (entry.path(), to.join(entry.file_name())) };
        if from.ends_with(".bin") {
            continue;
        } else if from.is_dir() {
            linked(&from, &to)?;
        } else if fs::hard_link(&from, &to).is_err() {
            fs::copy(&from, &to)?;
        }
    }
    Ok(())
}
