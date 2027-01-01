//! Compares two versions of a package written in Lidra: what those who use it would notice,
//! and the lowest version number that says so. Its design is in docs/intent/publishing.

use crate::languages::imports::packages::{Packages, Version, LIDRA};
use crate::languages::imports::lidra::packs::{file_of, offered, shown, words};
use crate::compiler::ast::tree::{self, From, ItemKind, SaysKind, TypeDefKind};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

/// How much a change means to a program that uses the package.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Weight {
    Adds,
    Breaks,
}

pub struct Change {
    pub weight: Weight,
    pub says: String,
}

/// What a package offers in one version.
#[derive(Default)]
pub struct Offer {
    /// Each rule by its module and name, and its words.
    rules: BTreeMap<(String, String), String>,
    things: BTreeMap<(String, String), Thing>,
    allows: Allows,
    modules: BTreeSet<String>,
}

/// Something that is exported.
struct Thing {
    /// Without the errors that a function fails with.
    shape: String,
    fails: Vec<String>,
    exits: Vec<String>,
    /// The types of other packages in it, each with that package and the version that counts.
    others: Vec<(String, String, (u32, u32))>,
}

/// What the imports of a package have to allow.
#[derive(Default)]
struct Allows {
    kinds: BTreeSet<String>,
    everything: bool,
    direct: bool,
    /// Whether anything runs outside the program.
    outside: bool,
    devices: BTreeSet<String>,
    scripts: BTreeSet<String>,
}

impl Offer {
    /// Reads what the package in a folder offers.
    pub fn of(folder: &Path, packages: &Packages) -> Offer {
        let mut offer = Offer::default();
        for (at, module) in offered(packages).into_iter().enumerate() {
            let code = fs::read_to_string(folder.join(file_of(module))).unwrap_or_default();
            // The first one goes by the package's name, whatever its own is.
            let module = if at == 0 { String::new() } else { module.to_string() };
            offer.modules.insert(module.clone());
            offer.module(&module, &code, packages);
        }
        offer.allows = Allows::of(folder, packages);
        offer
    }

    fn module(&mut self, module: &str, code: &str, packages: &Packages) {
        let tree = crate::compiler::ast::reader::read(code, 0, false).0;
        let key = |name: &str| (module.to_string(), name.to_string());
        self.rules.extend(tree.promises().filter(|promise| promise.kind == "rule").map(|promise| (key(&promise.name.text), words(&promise.why))));
        let mut foreign = BTreeMap::new();
        for import in &tree.imports {
            let From::Package { name, .. } = &import.from else { continue };
            let Some(line) = packages.packages.iter().find(|package| package.language == LIDRA && package.name == *name).and_then(|package| Version::read(&package.version)) else { continue };
            foreign.extend(import.names.iter().map(|(theirs, ours)| (ours.as_ref().unwrap_or(theirs).text.clone(), (name.clone(), line.line()))));
        }
        for item in tree.items.iter().filter(|item| item.export.is_some()) {
            let Some(name) = crate::compiler::check::declare::declared(item) else { continue };
            if let ItemKind::Type(def) = &item.kind {
                self.rules.extend(def.rules.iter().map(|rule| (key(&rule.name.text), words(&rule.why))));
            }
            let thing = Thing::of(code, item, &foreign);
            self.things.insert(key(&name.text), thing);
        }
    }
}

impl Thing {
    fn of(code: &str, item: &tree::Item, foreign: &BTreeMap<String, (String, (u32, u32))>) -> Thing {
        let flat = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ").replace("( ", "(").replace(", )", ")").replace(" )", ")").replace(",)", ")");
        let until = |end: u32| flat(code[item.span.start as usize..end as usize].trim_start().trim_start_matches("export ").trim_end().trim_end_matches('='));
        let (mut fails, mut exits) = (Vec::new(), Vec::new());
        let shape = match &item.kind {
            ItemKind::Function(function) => {
                let whole = shown(code, item).0;
                fails = function.fails.iter().map(|name| name.text.clone()).collect();
                exits = function.exits.iter().map(crate::compiler::ast::layout::exit_codes).collect();
                let end = if !fails.is_empty() {
                    whole.rfind("fails ")
                } else if !exits.is_empty() {
                    whole.rfind("exits ")
                } else {
                    None
                };
                flat(&whole[..end.unwrap_or(whole.len())])
            }
            // The words of an error are for people, and a value is what the code inside says.
            ItemKind::Error(def) => until(def.words.span.start),
            ItemKind::Const(def) => match &def.kind {
                Some(kind) => until(kind.span.end),
                None => format!("const {}{}", def.name.text, kind_of(&code[def.value.span.start as usize..def.value.span.end as usize])),
            },
            // Its rules are compared by their words.
            ItemKind::Type(def) if !def.rules.is_empty() && !matches!(def.kind, TypeDefKind::Native) => {
                let mut def = def.clone();
                def.rules.clear();
                flat(&crate::compiler::ast::layout::type_shown(code, &def))
            }
            _ => flat(&shown(code, item).0),
        };
        let named: BTreeSet<&str> = shape.split(|letter: char| !letter.is_alphanumeric() && letter != '_').chain(fails.iter().map(String::as_str)).collect();
        let others = named.into_iter().filter_map(|name| foreign.get(name).map(|(package, line)| (name.to_string(), package.clone(), *line))).collect();
        Thing { shape, fails, exits, others }
    }
}

/// What a value without a written type looks like: enough to see a number become a text.
fn kind_of(value: &str) -> &str {
    match value.trim_start_matches('-').chars().next() {
        Some('"') => ": Text",
        Some('0'..='9') if value.trim_end_matches(|letter: char| letter.is_ascii_alphanumeric()).ends_with('.') => ": a number with a point",
        Some('0'..='9') => ": Int",
        _ => "",
    }
}

impl Allows {
    /// Reads it from the imports of all files that are not only tests. A library in C, Rust
    /// or Go is sealed as a rule, and then its access is nothing to allow.
    // @spec PUB-031
    fn of(folder: &Path, packages: &Packages) -> Allows {
        let mut allows = Allows { scripts: packages.packages.iter().filter(|package| package.scripts.is_some()).map(|package| package.name.clone()).collect(), ..Allows::default() };
        let folder = if folder.as_os_str().is_empty() { Path::new(".") } else { folder };
        for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.ends_with(".lid") || name.ends_with(".tests.lid") || name == crate::languages::imports::packages::FILE {
                continue;
            }
            let tree = crate::compiler::ast::reader::read(&fs::read_to_string(entry.path()).unwrap_or_default(), 0, false).0;
            let tree = std::slice::from_ref(&tree);
            allows.devices.extend(crate::languages::js::brought::devices(tree, &[0]).into_iter().filter_map(|(_, device)| device.name.plain()));
            for import in &tree[0].imports {
                let (says, engine) = match &import.from {
                    From::Library { library, says, .. } => (says, crate::languages::imports::packages::runtime_of(&library.language).is_some()),
                    From::Package { says, .. } => (says, true),
                    _ => continue,
                };
                for says in says {
                    match &says.kind {
                        SaysKind::Unsafe(_) => allows.direct = true,
                        // A package's own import of another one that uses it.
                        SaysKind::Device(device) => drop(allows.devices.insert(device.name.plain().unwrap_or_default())),
                        SaysKind::AccessEverything(_) if engine => (allows.everything, allows.outside) = (true, true),
                        SaysKind::AccessNone if engine => allows.outside = true,
                        SaysKind::Access(kinds) if engine => {
                            allows.outside = true;
                            allows.kinds.extend(kinds.iter().map(|kind| kind.text.clone()));
                        }
                        _ => {}
                    }
                }
            }
        }
        allows
    }

    /// The lines that a program must have now and did not need before.
    fn beyond(&self, old: &Allows) -> Vec<String> {
        let mut lines = Vec::new();
        let kinds: Vec<&str> = self.kinds.iter().filter(|kind| !old.everything && !old.kinds.contains(*kind)).map(String::as_str).collect();
        if self.everything && !old.everything {
            lines.push("access everything".into());
        } else if !kinds.is_empty() {
            lines.push(format!("access {}", kinds.join(", ")));
        } else if self.outside && !old.outside {
            lines.push("access none".into());
        }
        if self.direct && !old.direct {
            lines.push("unsafe".into());
        }
        lines.extend(self.devices.difference(&old.devices).map(|device| format!("device \"{device}\"")));
        lines.extend(self.scripts.difference(&old.scripts).map(|name| format!("scripts, for {name}")));
        lines
    }
}

/// What changed from one version to the next, what breaks programs first, rules before all.
// @spec PUB-030, PUB-031, PUB-033
pub fn changes(old: &Offer, new: &Offer) -> Vec<Change> {
    use Weight::{Adds, Breaks};
    let mut all: Vec<Change> = Vec::new();
    let mut say = |weight, says: String| all.push(Change { weight, says });
    let gone = |module: &str| !new.modules.contains(module);
    for (key, was) in &old.rules {
        match new.rules.get(key) {
            _ if gone(&key.0) => {}
            None => say(Breaks, format!("rule {} is gone: \"{was}\"", key.1)),
            Some(is) if is != was => say(Breaks, format!("rule {}: \"{was}\" is now \"{is}\"", key.1)),
            _ => {}
        }
    }
    for line in new.allows.beyond(&old.allows) {
        say(Breaks, format!("a program must now allow it: {line}"));
    }
    for module in old.modules.iter().filter(|module| gone(module)) {
        say(Breaks, format!("module {module} is gone"));
    }
    for (key, was) in &old.things {
        let name = |thing: &Thing| format!("{} {}", thing.shape.split_whitespace().next().unwrap_or_default(), key.1);
        let Some(is) = new.things.get(key) else {
            if !gone(&key.0) {
                say(Breaks, format!("{} is gone", name(was)));
            }
            continue;
        };
        if was.shape != is.shape {
            say(Breaks, format!("{} is now {}", was.shape, is.shape));
        }
        let more: Vec<&str> = is.fails.iter().filter(|error| !was.fails.contains(error)).map(String::as_str).collect();
        let less: Vec<&str> = was.fails.iter().filter(|error| !is.fails.contains(error)).map(String::as_str).collect();
        if !more.is_empty() {
            say(Breaks, format!("{}: also fails {}", name(is), more.join(", ")));
        }
        if !less.is_empty() {
            say(Breaks, format!("{}: no longer fails {}", name(is), less.join(", ")));
        }
        // @spec ACCESS-009
        if was.exits != is.exits {
            let now = if is.exits.is_empty() { "no longer exits".into() } else { format!("now exits {}", is.exits.join(", ")) };
            say(Breaks, format!("{}: {now}", name(is)));
        }
        for (what, package, line) in &is.others {
            if was.others.iter().any(|(known, from, before)| known == what && from == package && before != line) {
                say(Breaks, format!("{}: its {what} is that of another {package}", name(is)));
            }
        }
    }
    for (key, words) in new.rules.iter().filter(|(key, _)| !old.rules.contains_key(*key)) {
        say(Adds, format!("new: rule {} \"{words}\"", key.1));
    }
    for (_, thing) in new.things.iter().filter(|(key, _)| !old.things.contains_key(*key)) {
        let fails = if thing.fails.is_empty() { String::new() } else { format!(" fails {}", thing.fails.join(", ")) };
        let exits = if thing.exits.is_empty() { String::new() } else { format!(" exits {}", thing.exits.join(", ")) };
        say(Adds, format!("new: {}{fails}{exits}", thing.shape));
    }
    all
}

/// The lowest version that is honest after another.
// @spec PUB-030, PUB-032
pub fn lowest(last: Version, changes: &[Change]) -> Version {
    let [first, second, third] = last.0;
    match changes.iter().map(|change| change.weight).max() {
        Some(Weight::Breaks) if first > 0 => Version([first + 1, 0, 0]),
        Some(Weight::Adds) if first == 0 => Version([0, second, third + 1]),
        Some(_) => Version([first, second + 1, 0]),
        None => Version([first, second, third + 1]),
    }
}
