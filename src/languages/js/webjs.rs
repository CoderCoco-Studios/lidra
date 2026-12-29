//! Finds out which JavaScript libraries fit a web page, and puts them into one file for it.
//! docs/intent/webjs/webjs-design.md

use crate::languages::imports::packages;
use crate::compiler::ast::problem::Problem;
use crate::shared::fingerprint::fingerprint;
use crate::compiler::ast::source::Span;
use crate::languages::imports::typer::fetched;
use crate::compiler::output::wasm::TURNS;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// What puts the libraries together.
pub const ESBUILD: &str = "esbuild@0.28.2";

/// What runs libraries in a page: it says to the program what they say.
pub const LIBRARIES: &str = concat!(include_str!("helper/shared.mjs"), include_str!("../../library/native/wasm/bytes.js"), include_str!("../../library/native/wasm/libraries.js"));
/// The same on the page itself.
const BROWSER: &str = concat!(include_str!("helper/shared.mjs"), include_str!("../../library/native/wasm/bytes.js"), include_str!("../../library/native/wasm/browser.js"));
/// The file with the libraries themselves.
const PACKAGES: &str = "packages.js";

/// What a folder needs to try libraries in Node, or to run tests with them.
const TRIED: [(&str, &str); 4] = [("libraries.js", LIBRARIES), ("turns.js", TURNS), ("as_page.mjs", include_str!("../../library/native/wasm/as_page.mjs")), ("package.json", "{\"private\": true, \"type\": \"module\"}")];
const FITS: [(&str, &str); 2] = [("fits.mjs", include_str!("../../library/native/wasm/fits.mjs")), NEEDS];
/// What says what a library needs.
pub const NEEDS: (&str, &str) = ("needs.mjs", include_str!("../../library/native/wasm/needs.mjs"));

/// The JavaScript libraries of a program.
pub struct Scripts {
    /// The folder that has their packages.
    pub home: PathBuf,
    /// What they may reach, together.
    pub access: Vec<String>,
    pub all: Vec<Script>,
}

#[derive(Clone)]
pub struct Script {
    pub name: String,
    pub span: Span,
    /// What its own import lets it reach.
    pub access: Vec<String>,
}

/// The libraries put together for a page.
pub struct Fitted {
    folder: PathBuf,
    /// What each that does not fit needs, in a few words that follow its name.
    pub lacks: BTreeMap<String, String>,
}

/// Puts the libraries together and starts them without Node, once for each version of them.
// @spec WEBJS-001, WEBJS-002, WEBJS-003
pub fn fitted(scripts: &Scripts) -> Result<Fitted, String> {
    let names: Vec<&str> = scripts.all.iter().map(|script| script.name.as_str()).collect();
    let access = format!("[{}]", scripts.access.iter().map(|kind| format!("\"{kind}\"")).collect::<Vec<_>>().join(", "));
    let own = TRIED.iter().chain(&FITS).map(|(_, code)| *code).collect::<String>();
    let print = &fingerprint(format!("{}\0{access}\0{}\0{ESBUILD}{own}", scripts.home.display(), names.join("\0")))[..16];
    let folder = packages::cache().join("page").join(print);
    if !folder.exists() {
        let esbuild = esbuild()?;
        let half = folder.with_extension(format!("half-{}", std::process::id()));
        let made = made(&half, &esbuild, scripts, &access, &names);
        // Another Lidra may have been quicker.
        if made.is_err() || fs::rename(&half, &folder).is_err() {
            let _ = fs::remove_dir_all(&half);
        }
        made?;
    }
    let said = fs::read_to_string(folder.join("lacks.txt")).map_err(|why| format!("Lidra could not read {}: {why}", folder.display()))?;
    let lacks = said.lines().filter_map(|line| line.split_once('\t')).map(|(name, what)| (name.to_string(), what.to_string())).collect();
    Ok(Fitted { folder, lacks })
}

/// The folder that has esbuild, which is fetched once.
pub fn esbuild() -> Result<PathBuf, String> {
    let folder = packages::cache().join("tools").join(ESBUILD.replace('@', "-"));
    fetched(&folder, "esbuild, to put libraries together", |half| packages::npm(half, &["install", ESBUILD]).map(|_| ()))?;
    Ok(folder)
}

fn made(folder: &Path, esbuild: &Path, scripts: &Scripts, access: &str, names: &[&str]) -> Result<(), String> {
    fs::create_dir_all(folder).map_err(|why| format!("Lidra could not make {}: {why}", folder.display()))?;
    for (name, code) in TRIED.iter().chain(&FITS) {
        write(&folder.join(name), code)?;
    }
    let mut command = Command::new("node");
    command.args(["--no-warnings", "fits.mjs"]).arg(esbuild).arg(&scripts.home).arg(access).args(names).current_dir(folder);
    packages::tool(&mut command, "node").map(|_| ())
}

pub fn write(path: &Path, what: impl AsRef<[u8]>) -> Result<(), String> {
    fs::write(path, what).map_err(|why| format!("Lidra could not write {}: {why}", path.display()))
}

impl Fitted {
    fn packages(&self) -> Result<Vec<u8>, String> {
        fs::read(self.folder.join(PACKAGES)).map_err(|why| format!("Lidra could not read {}: {why}", self.folder.display()))
    }

    /// Puts the libraries beside the tests of a program.
    // @spec WEBJS-005
    pub fn beside_tests(&self, folder: &Path) -> Result<(), String> {
        for (name, code) in TRIED {
            write(&folder.join(name), code)?;
        }
        write(&folder.join(PACKAGES), self.packages()?)
    }
}

/// What a page needs to run libraries itself: the names of two files, and what is in them.
pub struct OnPage(pub [(&'static str, Vec<u8>); 2]);

/// Puts the libraries together that run on the page itself, or says which cannot.
// @spec WEBJS-030, WEBJS-031
pub fn on_page(scripts: &Scripts) -> Result<OnPage, Vec<Problem>> {
    // What the browser has itself is there without a file.
    let all: Vec<Script> = scripts.all.iter().filter(|script| !script.name.starts_with(packages::BROWSER)).cloned().collect();
    let code = if all.is_empty() {
        b"export const load = {};\n".to_vec()
    } else {
        let at = all[0].span;
        let scripts = Scripts { home: scripts.home.clone(), access: vec!["Browser".into()], all };
        let cannot = |why: String| vec![Problem::new(at, format!("Lidra could not look at the libraries for the page: {why}"))];
        let fitted = fitted(&scripts).map_err(cannot)?;
        if !fitted.lacks.is_empty() {
            let says = |script: &Script| fitted.lacks.get(&script.name).map(|what| Problem::new(script.span, whole(&script.name, what)));
            return Err(scripts.all.iter().filter_map(says).collect());
        }
        fitted.packages().map_err(cannot)?
    };
    Ok(OnPage([("browser.js", crate::compiler::output::emit::without_remarks(BROWSER).into_bytes()), ("on_page.js", code)]))
}

/// Says what keeps a library out of a page.
fn whole(name: &str, what: &str) -> String {
    let more = if what.starts_with("needs Node's") { ", which a web page does not have" } else if what.starts_with("needs the page's") { ", and libraries run beside the page" } else { "" };
    format!("{name} {what}{more}")
}

/// Puts the libraries that a page has into its folder, and takes away those of an earlier build.
pub fn into_page(scripts: Option<Scripts>, on_page: Option<&OnPage>, folder: &Path) -> Result<(), String> {
    for name in ["browser.js", "on_page.js"] {
        let _ = fs::remove_file(folder.join(name));
    }
    for (name, code) in on_page.iter().flat_map(|found| &found.0) {
        write(&folder.join(name), code)?;
    }
    if let (None, Some(_)) = (&scripts, on_page) {
        // The program asks for these wherever it calls a library.
        write(&folder.join("libraries.js"), crate::compiler::output::emit::without_remarks(LIBRARIES))?;
        return write(&folder.join(PACKAGES), "export const access = [];\nexport const load = {};\n");
    }
    let Some(scripts) = scripts else {
        for name in ["libraries.js", PACKAGES] {
            let _ = fs::remove_file(folder.join(name));
        }
        return Ok(());
    };
    write(&folder.join("libraries.js"), crate::compiler::output::emit::without_remarks(LIBRARIES))?;
    write(&folder.join(PACKAGES), fitted(&scripts)?.packages()?)
}

/// What keeps the libraries of a program out of a page: where, in a few words, and whole.
// @spec WEBJS-002, WEBJS-021
pub fn bars(scripts: &Scripts) -> Vec<(Span, String, String)> {
    let fitted = match fitted(scripts) {
        Ok(fitted) => fitted,
        Err(why) => return vec![(scripts.all[0].span, "Lidra could not look at its libraries".into(), format!("Lidra could not look at the libraries for a web page: {why}"))],
    };
    let bar = |script: &Script| {
        let Script { name, span, access } = script;
        if let Some(what) = fitted.lacks.get(name) {
            return Some((*span, format!("{name} {what}"), whole(name, what)));
        }
        let (kind, does, what) = [("Files", "reach files", "files"), ("Programs", "run programs", "other programs")].into_iter().find(|(kind, ..)| access.iter().any(|known| known == kind))?;
        Some((*span, format!("{name} may {does}"), format!("the import of {name} says access {kind}, and a library in a web page has no way to {what}")))
    };
    scripts.all.iter().filter_map(bar).collect()
}
