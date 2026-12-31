//! Reads the project's file, and writes it as Lidra lays it out.

use super::*;

/// The words of one line, each with where it starts. A text in quotes is one.
pub fn words(line: &str) -> Vec<(usize, &str)> {
    let mut words = Vec::new();
    let mut at = 0;
    while let Some(start) = line[at..].find(|letter: char| !letter.is_whitespace()).map(|skip| at + skip) {
        let rest = &line[start..];
        let size = if rest.starts_with('"') {
            rest[1..].find('"').map_or(rest.len(), |end| end + 2)
        } else {
            rest.find(char::is_whitespace).unwrap_or(rest.len())
        };
        words.push((start, &rest[..size]));
        at = start + size;
    }
    words
}

pub fn quoted(word: &str) -> Option<&str> {
    word.strip_prefix('"')?.strip_suffix('"')
}

pub fn is_version(word: &str) -> bool {
    word.starts_with(|first: char| first.is_ascii_digit()) && word.chars().all(|letter| letter.is_ascii_alphanumeric() || ".-+".contains(letter))
}

pub(super) fn is_numbers(word: &str) -> bool {
    word.split('.').count() <= 3 && word.split('.').all(|part| part.parse::<u32>().is_ok())
}

/// Reads the project's file. Stops at the first line it cannot read.
// @spec PKG-001, PKG-011, PKG-020
pub fn read(text: &str, file: usize) -> (Packages, Option<Problem>) {
    let mut packages = Packages::default();
    let mut start = 0;
    let mut first = true;
    for line in text.split_inclusive('\n') {
        let from = start;
        start += line.len();
        let line = line.trim_end();
        let words = words(line);
        if words.is_empty() {
            continue;
        }
        let end = from + line.len();
        let problem = |at: usize, what: String| {
            let place = words.get(at).map_or(Span::new(file, end, end), |(start, word)| Span::new(file, from + start, from + start + word.len()));
            Problem::new(place, what)
        };
        let expected = |at: usize, wanted: &str| problem(at, format!("expected {wanted}, but found {}", words.get(at).map_or("the end of the line", |(_, word)| word)));
        let read = one_line(&words.iter().map(|(_, word)| *word).collect::<Vec<_>>(), first, Span::new(file, from + words[0].0, end), &mut packages, &problem, &expected);
        if let Err(problem) = read {
            return (packages, Some(problem));
        }
        first = false;
    }
    let missing = first.then(|| Problem::new(Span::new(file, 0, 0), "this file starts with project and the name of the program"));
    (packages, missing)
}

pub(super) fn one_line(words: &[&str], first: bool, span: Span, packages: &mut Packages, problem: &dyn Fn(usize, String) -> Problem, expected: &dyn Fn(usize, &str) -> Problem) -> Result<(), Problem> {
    let line = Line { words, span, problem, expected };
    if first {
        if words[0] != "project" {
            return Err(problem(0, "this file starts with project and the name of the program".into()));
        }
        packages.program = words.get(1).ok_or_else(|| expected(1, "the name of the program"))?.to_string();
        return line.ends(2);
    }
    if ["license", "module", "withdrawn"].contains(&words[0]) {
        return line.under_publishes(packages);
    }
    match words[0] {
        // @spec PUB-001
        "publishes" => line.publishes(packages),
        // @spec PUB-011, PUB-014, PUB-053
        LIDRA => line.lidra(packages),
        // @spec PUB-005
        "needs" if words.get(1) == Some(&LIDRA) => line.needs_lidra(packages),
        // @spec PKG-040, WASM-006, SYS-031
        "builds" => line.builds(packages),
        // @spec CALLED-007
        "version" => line.version(packages),
        // @spec CALLED-007, CALLED-008
        "exports" => line.exports(packages),
        "needs" => line.needs(packages),
        // @spec PKG-034
        "features" => line.features(packages),
        // @spec PHONE-010
        "app" => line.app(packages),
        "name" | "icon" => line.named(packages),
        "scripts" => line.scripts(packages),
        language if is_language(language) => line.package(packages, language),
        other => Err(problem(0, no_language(other))),
    }
}

/// One line of the project's file, as its words.
struct Line<'l> {
    words: &'l [&'l str],
    span: Span,
    problem: &'l dyn Fn(usize, String) -> Problem,
    expected: &'l dyn Fn(usize, &str) -> Problem,
}

impl Line<'_> {
    fn problem(&self, at: usize, what: String) -> Problem {
        (self.problem)(at, what)
    }

    fn expected(&self, at: usize, what: &str) -> Problem {
        (self.expected)(at, what)
    }

    /// Checks that the line ends after this many words.
    fn ends(&self, at: usize) -> Result<(), Problem> {
        if self.words.len() > at { Err(self.expected(at, "the end of the line")) } else { Ok(()) }
    }

    fn whole(&self, at: usize) -> Result<Version, Problem> {
        self.words.get(at).and_then(|word| Version::read(word)).ok_or_else(|| self.expected(at, "a version of three numbers, such as 1.2.0"))
    }

    /// A line that stands under the one with publishes.
    fn under_publishes(&self, packages: &mut Packages) -> Result<(), Problem> {
        let words = self.words;
    let Some(publishes) = &mut packages.publishes else { return Err(self.problem(0, format!("{} stands under the line with publishes", words[0]))) };
    match words[0] {
        "license" => {
            let license = words.get(1).and_then(|word| quoted(word)).filter(|name| !name.trim().is_empty()).ok_or_else(|| self.expected(1, "the name of a license in quotes, such as \"MIT\""))?;
            publishes.license = Some(license.into());
            return self.ends(2);
        }
        "module" => {
            let module = words.get(1).filter(|word| word.starts_with(|first: char| first.is_ascii_uppercase())).ok_or_else(|| self.expected(1, "the name of a module"))?;
            publishes.modules.push((module.to_string(), self.problem(1, String::new()).span));
            return self.ends(2);
        }
        _ => {
            let version = self.whole(1)?;
            let why = words.get(2).and_then(|word| quoted(word)).ok_or_else(|| self.expected(2, "the reason in quotes"))?;
            if why.trim().is_empty() {
                return Err(self.problem(0, "withdrawn does not say why".into()));
            }
            publishes.withdrawn.push((version, why.into()));
            return self.ends(3);
        }
    }
    }

    /// The line that says which package this folder publishes.
    fn publishes(&self, packages: &mut Packages) -> Result<(), Problem> {
        let (words, span) = (self.words, self.span);
        if packages.publishes.is_some() {
            return Err(self.problem(0, "there is already a line with publishes".into()));
        }
        let name = words.get(1).and_then(|word| quoted(word)).ok_or_else(|| self.expected(1, "the package's name in quotes"))?.to_ascii_lowercase();
        if let Some(why) = misnamed(&name, false) {
            return Err(self.problem(1, why));
        }
        packages.publishes = Some(Publishes { span, name, version: self.whole(2)?, license: None, modules: vec![], withdrawn: vec![] });
        self.ends(3)
    }

    /// A package written in Lidra.
    fn lidra(&self, packages: &mut Packages) -> Result<(), Problem> {
        let (words, span) = (self.words, self.span);
        let name = words.get(1).and_then(|word| quoted(word)).ok_or_else(|| self.expected(1, "the package's name in quotes"))?.to_ascii_lowercase();
        let version = self.whole(2)?;
        let from = if words.get(3) == Some(&"from") { Some(words.get(4).and_then(|word| quoted(word)).filter(|from| !from.is_empty() && (!from.contains("://") || from.starts_with("https://"))).ok_or_else(|| self.expected(4, "a folder or an https address in quotes"))?.to_string()) } else { None };
        if let Some(why) = misnamed(&name, from.is_some()) {
            return Err(self.problem(1, why));
        }
        if packages.packages.iter().any(|package| package.language == LIDRA && package.name == name) {
            return Err(self.problem(1, format!("there is already a line for {name}")));
        }
        let count = if from.is_some() { 5 } else { 3 };
        packages.packages.push(Package { span, language: LIDRA.into(), name, version: version.to_string(), from, system: false, features: vec![], scripts: None });
        self.ends(count)
    }

    /// The oldest Lidra that the program needs.
    fn needs_lidra(&self, packages: &mut Packages) -> Result<(), Problem> {
        let words = self.words;
        if packages.lidra.is_some() {
            return Err(self.problem(1, "there is already a line for lidra".into()));
        }
        let version = words.get(2).filter(|word| is_numbers(word)).ok_or_else(|| self.expected(2, "the oldest version of Lidra, such as 0.4"))?;
        packages.lidra = Some(version.to_string());
        self.ends(3)
    }

    /// What the program is built as.
    // @spec PKG-045
    fn builds(&self, packages: &mut Packages) -> Result<(), Problem> {
        let words = self.words;
        let is_system = |what: &str| SYSTEMS.iter().any(|(name, _)| *name == what);
        for at in 1..words.len().max(2) {
            let last = at + 1 >= words.len();
            let what = words.get(at).filter(|word| last != word.ends_with(',')).map(|word| word.trim_end_matches(','));
            let what = what.filter(|word| KINDS.contains(word));
            let what = what.ok_or_else(|| self.expected(at, "native, linux, mac, windows, page, wasm or android, with commas between them"))?;
            if packages.builds.iter().any(|known| known == what) {
                return Err(self.problem(at, format!("there is already a line for {what}")));
            }
            packages.builds.push(what.to_string());
            if let (true, Some(system)) = (packages.builds.iter().any(|known| known == "native"), packages.builds.iter().find(|known| is_system(known))) {
                return Err(self.problem(at, format!("{system} says more than native, so the line has only one of them")));
            }
        }
        Ok(())
    }

    /// The version of the program.
    fn version(&self, packages: &mut Packages) -> Result<(), Problem> {
        let words = self.words;
        if packages.version.is_some() {
            return Err(self.problem(0, "there is already a line for the version".into()));
        }
        packages.version = Some(words.get(1).filter(|word| is_version(word) && word.split('.').count() >= 3).ok_or_else(|| self.expected(1, "a version, such as 1.2.0"))?.to_string());
        self.ends(2)
    }

    /// A language that the program is a package for.
    fn exports(&self, packages: &mut Packages) -> Result<(), Problem> {
        let words = self.words;
        let known = crate::languages::called::languages();
        let language = words.get(1).filter(|word| known.contains(word)).ok_or_else(|| self.expected(1, &crate::languages::called::listed()))?;
        if packages.exports.iter().any(|(known, _)| known == language) {
            return Err(self.problem(1, format!("there is already a line for {language}")));
        }
        let name = match words.get(2) {
            Some(word) => Some(quoted(word).ok_or_else(|| self.expected(2, "the package's name in quotes"))?.to_string()),
            None => None,
        };
        if let Some(what) = name.as_deref().and_then(|name| crate::languages::called::no_name(language, name)) {
            return Err(self.problem(2, what));
        }
        packages.exports.push((language.to_string(), name));
        self.ends(3)
    }

    /// A runtime that the program needs.
    fn needs(&self, packages: &mut Packages) -> Result<(), Problem> {
        let words = self.words;
        let runtime = words.get(1).ok_or_else(|| self.expected(1, "a runtime, such as node"))?;
        if runtime_name(runtime).is_empty() {
            return Err(self.problem(1, format!("{runtime} is no runtime that Lidra knows. It knows {}", RUNTIMES.map(|(name, _)| name).join(", "))));
        }
        if packages.needs.iter().any(|need| need.runtime == *runtime) {
            return Err(self.problem(1, format!("there is already a line for {runtime}")));
        }
        let version = words.get(2).filter(|word| is_numbers(word)).ok_or_else(|| self.expected(2, "the lowest version, such as 22.13"))?;
        let exactly = words.get(3) == Some(&"exactly");
        packages.needs.push(Need { runtime: runtime.to_string(), version: version.to_string(), exactly });
        self.ends(if exactly { 4 } else { 3 })
    }

    /// The features of the package above.
    fn features(&self, packages: &mut Packages) -> Result<(), Problem> {
        let words = self.words;
        let Some(package) = packages.packages.last_mut().filter(|package| ["rust", "python"].contains(&package.language.as_str())) else { return Err(self.problem(0, "features stands under the line of a Rust or Python package".into())) };
        let mut names = Vec::new();
        for (at, word) in words.iter().enumerate().skip(1) {
            let name = quoted(word.trim_end_matches(',')).filter(|name| !name.is_empty() && (at + 1 == words.len()) != word.ends_with(',')).ok_or_else(|| self.expected(at, "the name of a feature in quotes, with commas between them"))?;
            names.push(name.to_string());
        }
        if names.is_empty() {
            return Err(self.expected(1, "the name of a feature in quotes"));
        }
        package.features = names;
        Ok(())
    }

    /// Who the app is.
    fn app(&self, packages: &mut Packages) -> Result<(), Problem> {
        let words = self.words;
        if packages.app.is_some() {
            return Err(self.problem(0, "there is already a line for the app".into()));
        }
        let identity = words.get(1).and_then(|word| quoted(word)).ok_or_else(|| self.expected(1, "the app's identity in quotes, such as \"com.example.todo\""))?;
        if !is_identity(identity) {
            return Err(self.problem(1, "an app's identity is two or more words of small letters and digits with a dot between them, such as \"com.example.todo\"".into()));
        }
        let version = words.get(2).filter(|word| word.split('.').count() == 3 && word.split('.').all(|part| part.parse::<u16>().is_ok_and(|part| part < 1000))).ok_or_else(|| self.expected(2, "a version of three numbers, such as 1.2.0"))?;
        packages.app = Some(App { identity: identity.into(), version: version.to_string(), ..App::default() });
        self.ends(3)
    }

    /// The name or the icon of the app above.
    fn named(&self, packages: &mut Packages) -> Result<(), Problem> {
        let words = self.words;
        let Some(app) = &mut packages.app else { return Err(self.problem(0, format!("{} stands under the line of the app", words[0]))) };
        let icon = words[0] == "icon";
        let said = words.get(1).and_then(|word| quoted(word)).filter(|word| !word.trim().is_empty()).ok_or_else(|| self.expected(1, if icon { "the path of a picture in quotes" } else { "the app's name in quotes" }))?;
        if icon && !said.ends_with(".png") {
            return Err(self.problem(1, "an app's icon is a PNG picture, square and at least 1024 points wide".into()));
        }
        if if icon { app.icon.is_some() } else { !app.name.is_empty() } {
            return Err(self.problem(0, format!("there is already a line for the {}", words[0])));
        }
        if icon {
            app.icon = Some(said.into());
        } else {
            app.name = said.into();
        }
        self.ends(2)
    }

    /// Why the package above may run its scripts.
    fn scripts(&self, packages: &mut Packages) -> Result<(), Problem> {
        let words = self.words;
        let Some(package) = packages.packages.last_mut() else { return Err(self.problem(0, "scripts stands under the line of a package".into())) };
        let why = words.get(1).and_then(|word| quoted(word)).ok_or_else(|| self.expected(1, "the reason in quotes"))?;
        if why.trim().is_empty() {
            return Err(self.problem(0, "scripts does not say why".into()));
        }
        package.scripts = Some(why.to_string());
        self.ends(2)
    }

    /// A package of another language.
    fn package(&self, packages: &mut Packages, language: &str) -> Result<(), Problem> {
        let (words, span) = (self.words, self.span);
        let name = words.get(1).and_then(|word| quoted(word)).filter(|name| !name.is_empty()).ok_or_else(|| self.expected(1, "the package's name in quotes"))?;
        if packages.packages.iter().any(|package| package.language == language && package.name == name) {
            return Err(self.problem(1, format!("there is already a line for {name}")));
        }
        // @spec CLIB-020
        if language == "c" && words.get(2) == Some(&"from") && words.get(3) == Some(&"system") {
            packages.packages.push(Package { span, language: language.into(), name: name.into(), version: String::new(), from: None, system: true, features: vec![], scripts: None });
            return self.ends(4);
        }
        let version = words.get(2).filter(|word| is_version(word)).ok_or_else(|| self.expected(2, "an exact version, such as 1.6.6"))?;
        let from = if words.get(3) == Some(&"from") { Some(words.get(4).and_then(|word| quoted(word)).ok_or_else(|| self.expected(4, "a folder in quotes"))?.to_string()) } else { None };
        let count = if from.is_some() { 5 } else { 3 };
        packages.packages.push(Package { span, language: language.into(), name: name.into(), version: version.to_string(), from, system: false, features: vec![], scripts: None });
        self.ends(count)
    }
}

/// All that a program can be built as, in the order that the line has them.
const KINDS: [&str; 7] = ["native", "linux", "mac", "windows", "page", "wasm", "android"];

/// The file as Lidra lays it out: the runtimes, then each language's packages by name.
pub fn written(packages: &Packages) -> String {
    let mut text = format!("project {}\n", packages.program);
    if let Some(app) = &packages.app {
        text += &format!("  app \"{}\" {}\n", app.identity, app.version);
        if !app.name.is_empty() {
            text += &format!("    name \"{}\"\n", app.name);
        }
        if let Some(icon) = &app.icon {
            text += &format!("    icon \"{icon}\"\n");
        }
    }
    if let Some(publishes) = &packages.publishes {
        text += &format!("  publishes \"{}\" {}\n", publishes.name, publishes.version);
        text.extend(publishes.license.iter().map(|license| format!("    license \"{license}\"\n")));
        text.extend(publishes.modules.iter().map(|(module, _)| format!("    module {module}\n")));
        text.extend(publishes.withdrawn.iter().map(|(version, why)| format!("    withdrawn {version} \"{why}\"\n")));
    }
    text.extend(packages.lidra.iter().map(|version| format!("  needs lidra {version}\n")));
    let mut needs: Vec<&Need> = packages.needs.iter().collect();
    needs.sort_by_key(|need| &need.runtime);
    let mut sorted: Vec<&Package> = packages.packages.iter().collect();
    sorted.sort_by_key(|package| (LANGUAGES.iter().position(|(language, _)| *language == package.language), &package.name));
    if let Some(version) = &packages.version {
        text += &format!("  version {version}\n");
    }
    for need in needs {
        text += &format!("  needs {} {}{}\n", need.runtime, need.version, if need.exactly { " exactly" } else { "" });
    }
    let builds: Vec<&str> = KINDS.into_iter().filter(|kind| packages.builds.iter().any(|what| what == kind)).collect();
    if !builds.is_empty() {
        text += &format!("  builds {}\n", builds.join(", "));
    }
    let mut exports = packages.exports.clone();
    exports.sort();
    for (language, name) in exports {
        text += &format!("  exports {language}{}\n", name.map_or(String::new(), |name| format!(" \"{name}\"")));
    }
    for package in sorted {
        text += &format!("  {} \"{}\" {}", package.language, package.name, if package.system { "from system" } else { &package.version });
        if let Some(from) = &package.from {
            text += &format!(" from \"{from}\"");
        }
        text.push('\n');
        if !package.features.is_empty() {
            text += &format!("    features {}\n", package.features.iter().map(|name| format!("\"{name}\"")).collect::<Vec<_>>().join(", "));
        }
        if let Some(scripts) = &package.scripts {
            text += &format!("    scripts \"{scripts}\"\n");
        }
    }
    text
}
