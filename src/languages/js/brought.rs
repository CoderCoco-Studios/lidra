//! Views that a file in JavaScript draws: `import view`. docs/intent/brought

use crate::compiler::check::checker::Checker;
use crate::languages::imports::packages;
use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::source::{Files, Span};
use crate::compiler::ast::tree::{self, Brought, ItemKind};
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

/// What puts a file and all it imports into one.
const ESBUILD: &str = "0.28.2";

/// The devices that a browser can give to a frame, by its own names.
const DEVICES: [&str; 14] = ["camera", "microphone", "geolocation", "accelerometer", "gyroscope", "magnetometer", "bluetooth", "usb", "serial", "hid", "midi", "gamepad", "display-capture", "xr-spatial-tracking"];

/// Every `import view` of the program, each with the number of its file.
fn all(trees: &mut [tree::File]) -> impl Iterator<Item = (usize, &mut Brought)> {
    trees.iter_mut().enumerate().flat_map(|(file, tree)| {
        tree.items.iter_mut().filter_map(move |item| match &mut item.kind {
            ItemKind::Function(function) => function.brought.as_mut().map(|brought| (file, brought)),
            _ => None,
        })
    })
}

/// The devices that the views of these files may ask for, each with the view's name.
pub fn devices<'t>(trees: &'t [tree::File], files: &[usize]) -> Vec<(&'t str, &'t tree::Device)> {
    let functions = files.iter().flat_map(|file| &trees[*file].items).filter_map(|item| if let ItemKind::Function(function) = &item.kind { Some(function) } else { None });
    functions.flat_map(|function| function.brought.iter().flat_map(|brought| &brought.devices).map(|device| (function.name.text.as_str(), device))).collect()
}

/// Whether some file for a view names this package.
pub fn names_package(files: &Files, trees: &[tree::File], package: &str) -> bool {
    let brought = trees.iter().zip(&files.0).flat_map(|(tree, file)| tree.items.iter().filter_map(move |item| match &item.kind {
        ItemKind::Function(function) => Some(file.folder.join(function.brought.as_ref()?.file.plain()?)),
        _ => None,
    }));
    brought.filter_map(|file| fs::read_to_string(file).ok()).any(|code| ['"', '\''].iter().any(|quote| code.contains(&format!("{quote}{package}{quote}")) || code.contains(&format!("{quote}{package}/"))))
}

/// Puts the file of each view into one with all that it imports.
// @spec BRING-003, BRING-004
pub fn join(files: &Files, trees: &mut [tree::File], home: Option<&PathBuf>, problems: &mut Vec<Problem>) -> Result<(), String> {
    for (file, brought) in all(trees) {
        let name = brought.file.plain().unwrap_or_default();
        let mut wrong = |what: String| problems.push(Problem::new(brought.file.span, what));
        let whole = files.0[file].folder.join(&name);
        if Path::new(&name).components().any(|part| !matches!(part, Component::Normal(_) | Component::CurDir)) {
            wrong(format!("{name} is outside the program's folder, so it cannot be packed"));
        } else if !whole.is_file() {
            wrong(format!("there is no file {name} to draw this view"));
        } else if !whole.extension().is_some_and(|kind| kind == "js" || kind == "mjs") {
            wrong(format!("a view is drawn by a file in JavaScript, whose name ends with .js, and this is {name}"));
        } else {
            match joined(&whole, home)? {
                Ok(made) => brought.made = Some(made),
                Err(why) => wrong(format!("{name} cannot draw a view in a page: {why}")),
            }
        }
    }
    Ok(())
}

/// One file with all of it, in the cache. The inner error is one in the JavaScript.
fn joined(file: &Path, home: Option<&PathBuf>) -> Result<Result<PathBuf, String>, String> {
    let folder = packages::cache().join("views");
    let cannot = |why: std::io::Error| format!("Lidra could not write in {}: {why}", folder.display());
    fs::create_dir_all(&folder).map_err(cannot)?;
    let half = folder.join(format!("half-{}", std::process::id()));
    let facts = half.with_extension("json");
    let mut command = Command::new(tool()?);
    command.arg(file).args(["--bundle", "--format=esm", "--platform=browser", "--target=es2022", "--minify-whitespace", "--minify-syntax", "--log-level=error", "--color=false"]);
    command.arg(format!("--outfile={}", half.display())).arg(format!("--metafile={}", facts.display()));
    if let Some(home) = home {
        command.env("NODE_PATH", home.join("node_modules"));
    }
    let done = command.output().map_err(|why| format!("Lidra could not start esbuild: {why}"))?;
    if !done.status.success() {
        return Ok(Err(first_error(&String::from_utf8_lossy(&done.stderr))));
    }
    let code = fs::read(&half).map_err(cannot)?;
    let says = fs::read_to_string(&facts).map_err(cannot)?;
    let _ = fs::remove_file(&facts);
    let offers = says.split("\"exports\": [").nth(1).and_then(|rest| rest.split(']').next()).unwrap_or_default();
    if !offers.contains("\"view\"") {
        let _ = fs::remove_file(&half);
        return Ok(Err("it has no function view to call.\n  try: export function view(place) { return { show(inputs) {}, gone() {} } }".into()));
    }
    let made = folder.join(format!("{}.js", &crate::shared::fingerprint::sha256(&code)[..32]));
    crate::shared::names::moved(&half, &made).map_err(cannot)?;
    Ok(Ok(made))
}

/// What esbuild says first, with where: `✘ [ERROR] words`, and below it `file:line:column:`.
fn first_error(says: &str) -> String {
    let mut lines = says.lines().skip_while(|line| !line.contains("[ERROR] "));
    let what = lines.next().and_then(|line| line.split("[ERROR] ").nth(1)).unwrap_or_else(|| says.trim()).to_string();
    let at = lines.map(str::trim).find(|line| line.ends_with(':'));
    let at = at.and_then(|line| line.trim_end_matches(':').rsplit_once(':')).map(|(at, _)| at.rsplit('/').next().unwrap_or(at));
    let built_in = if says.contains("is built into node") { ". That is a part of Node, which no page has" } else { "" };
    at.map_or(format!("{what}{built_in}"), |at| format!("{what} ({at}){built_in}"))
}

/// esbuild, fetched once for the machine.
fn tool() -> Result<PathBuf, String> {
    let system = match std::env::consts::OS {
        "macos" => "darwin",
        "windows" => "win32",
        other => other,
    };
    let chip = match std::env::consts::ARCH {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    };
    let name = format!("@esbuild/{system}-{chip}");
    let home = packages::cache().join("views").join(format!("esbuild-{ESBUILD}"));
    crate::languages::imports::typer::fetched(&home, "esbuild, to put JavaScript together", |half| packages::npm(half, &["install", &format!("{name}@{ESBUILD}")]).map(|_| ()))?;
    let inside = home.join("node_modules").join(name);
    Ok(if cfg!(windows) { inside.join("esbuild.exe") } else { inside.join("bin/esbuild") })
}

impl<'a> Checker<'a> {
    /// Gives an imported view its `look`, and its file a place in the program.
    // @spec BRING-001
    pub fn brought_head(&mut self, brought: &'a Brought, params: &mut Vec<ParamInfo>) {
        let of = self.world.list(self.core_type("Trait"));
        let start = Value::new(Kind::List(vec![]), of.clone(), brought.span);
        params.push(ParamInfo { name: "look".into(), of, start: Some(start), loose: false, choices: vec![] });
        if let Some(made) = brought.made.as_ref().filter(|made| !self.world.packed.contains(made)) {
            self.world.packed.push(made.clone());
        }
    }

    /// Checks what an imported view is given, its goal and its devices.
    // @spec BRING-002, BRING-010
    pub fn brought_inputs(&mut self, tree: &'a tree::Function, params: &[ParamInfo]) {
        let Some(brought) = &tree.brought else { return };
        let name = &tree.name.text;
        let goals = &self.world.trees[self.file].goals;
        if !goals.iter().any(|goal| goal.name.text == brought.goal.text) {
            let problem = Problem::new(brought.goal.span, format!("there is no goal called {}", brought.goal.text));
            self.problems.push(problem.suggest(&brought.goal.text, goals.iter().map(|goal| goal.name.text.as_str())));
        }
        if !tree.params.iter().zip(params).any(|(written, param)| written.name.text == "label" && param.of == Type::Text) {
            self.report(tree.name.span, format!("{name} needs an input label: Text, which tells people who cannot see it what it is"));
        }
        for (written, param) in tree.params.iter().zip(params) {
            if param.name == "look" {
                self.report(written.name.span, format!("every view has a look, so {name} does not list it"));
            } else if !self.crosses(&param.of) {
                let of = self.world.a(&param.of);
                self.report(written.name.span, format!("{} is {of}, and JavaScript is given only data, or a function from one value of data to an Action", param.name));
            }
        }
        for (at, device) in brought.devices.iter().enumerate() {
            let asked = device.name.plain().unwrap_or_default();
            if !DEVICES.contains(&asked.as_str()) {
                let problem = Problem::new(device.name.span, format!("no browser has a device called {asked}"));
                self.problems.push(problem.suggest(&asked, DEVICES).note(format!("it has {}", DEVICES.join(", "))));
            } else if brought.devices[..at].iter().any(|other| other.name.plain().as_ref() == Some(&asked)) {
                self.report(device.name.span, format!("{name} asks for {asked} already"));
            }
            if device.why.is_empty() {
                self.report(device.why.span, format!("this does not say why {name} needs {asked}"));
            }
        }
    }

    /// Whether this can go to JavaScript, or be called from there.
    fn crosses(&self, of: &Type) -> bool {
        let is_data = |of: &Type| self.world.broken(of, Promise::Data).is_none();
        match of {
            Type::Function(function) => function.fails.is_empty() && function.params.len() == 1 && is_data(&function.params[0].1) && function.result == self.action(),
            of => is_data(of),
        }
    }

    /// The code of an imported view: a frame, with what its JavaScript is given.
    // @spec BRING-001, BRING-010
    pub fn brought_view(&mut self, span: Span, brought: &'a Brought, params: &[ParamInfo], locals: &[LocalId]) -> Body {
        self.place.about.iter_mut().for_each(|about| about.used = true);
        let words = |text: &str| Value::new(Kind::Text(vec![TextPart::Plain(text.into())]), Type::Text, span);
        let numbers = self.world.list(Type::Num(Num::Float32));
        let (mut inputs, mut label) = (Vec::new(), Value::wrong(span));
        let Some((look, given)) = locals.split_last() else { return Body { lines: vec![] } };
        for (param, id) in params.iter().zip(given) {
            let args = vec![words(&param.name), self.known_local(*id, span)];
            if param.name == "label" {
                label = args[1].clone();
            }
            inputs.push(match &param.of {
                Type::Made(id, _) if *id == self.world.known.bytes => self.core("holds_bytes", args, span),
                of if *of == numbers => self.core("holds_numbers", args, span),
                Type::Function(function) if function.params.len() == 1 => self.core_with("hears_as", &[function.params[0].1.clone()], args, span),
                of => self.core_with("holds", std::slice::from_ref(of), args, span),
            });
        }
        let at = brought.made.as_ref().and_then(|made| self.world.packed.iter().position(|known| known == made)).unwrap_or_default();
        let devices = brought.devices.iter().map(|device| words(&device.name.plain().unwrap_or_default())).collect();
        let args = vec![
            label,
            Value::new(Kind::Number(at.to_string()), Type::INT, span),
            Value::new(Kind::List(devices), self.world.list(Type::Text), span),
            Value::new(Kind::List(inputs), self.world.list(self.core_type("Input")), span),
            self.known_local(*look, span),
        ];
        let value = self.core("framed", args, span);
        Body { lines: vec![Line { span, kind: LineKind::Value(value) }] }
    }
}
