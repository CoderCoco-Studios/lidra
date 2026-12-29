//! Reads a C header with Clang: which functions it has, and what they take and give.

use crate::languages::imports::packages;
use crate::shared::fingerprint::fingerprint;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// What a C type is, as far as Lidra can tell.
#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    Nothing,
    /// A whole or fractional number, by the Lidra type that holds all of it.
    Number(&'static str),
    Bool,
    /// `const char *`.
    Text,
    /// `char *`, which is a text to change, or room for one.
    Chars,
    /// A pointer to bytes, and whether they are only read.
    Bytes(bool),
    /// A pointer to something that the header does not show, by its name in C.
    Handle(String),
    /// A struct with fields that can all cross.
    Record(String),
    /// A pointer to something else, and whether that is only read.
    Pointer(Box<Kind>, bool),
    Function,
    /// What cannot cross, in words.
    Other(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Input {
    pub name: String,
    /// The type as the header writes it.
    pub c: String,
}

#[derive(Clone, Debug)]
pub struct Function {
    pub name: String,
    pub gives: String,
    pub inputs: Vec<Input>,
    /// Whether it takes any number of inputs.
    pub open: bool,
    /// Whether the header itself has it, and not one that it includes.
    pub own: bool,
}

impl Function {
    pub fn written(&self) -> String {
        let with = |c: &str, name: &str| match c.find("(*") {
            Some(at) => format!("{}{name}{}", &c[..at + 2], &c[at + 2..]),
            None if name.is_empty() || c.ends_with('*') => format!("{c}{name}"),
            None => format!("{c} {name}"),
        };
        let mut inputs: Vec<String> = self.inputs.iter().map(|input| with(&input.c, &input.name)).collect();
        if self.open {
            inputs.push("...".into());
        }
        format!("{}({})", with(&self.gives, &self.name), if inputs.is_empty() { "void".into() } else { inputs.join(", ") })
    }
}

#[derive(Default, Debug)]
pub struct Header {
    /// Stands for all that the header has, macros' values too.
    pub print: String,
    pub functions: Vec<Function>,
    /// The macros that take inputs.
    pub macros: BTreeSet<String>,
    names: BTreeMap<String, String>,
    /// The fields of each struct by its name, where the header shows them.
    records: BTreeMap<String, Option<Vec<Input>>>,
}

/// Whole and fractional numbers of C, and the Lidra type for each.
const NUMBERS: [(&str, &str); 14] = [
    ("char", "Int8"),
    ("signed char", "Int8"),
    ("unsigned char", "UInt8"),
    ("short", "Int16"),
    ("unsigned short", "UInt16"),
    ("int", "Int32"),
    ("unsigned int", "UInt32"),
    ("long", "Int"),
    ("unsigned long", "Int"),
    ("long long", "Int"),
    ("unsigned long long", "Int"),
    ("float", "Float32"),
    ("double", "Float"),
    ("_Bool", "Bool"),
];

pub fn bare(c: &str) -> (&str, bool) {
    let mut c = c.trim();
    let mut constant = false;
    loop {
        let before = c;
        // Words before a pointer are about what it points to.
        let points = c.ends_with('*');
        for word in ["const", "volatile", "restrict", "__restrict", "register"] {
            for rest in [c.strip_prefix(word).filter(|_| !points).filter(|rest| rest.starts_with([' ', '*'])), c.strip_suffix(word).filter(|rest| rest.ends_with([' ', '*']))].into_iter().flatten() {
                constant |= word == "const";
                c = rest.trim();
                break;
            }
        }
        if c == before {
            return (c, constant);
        }
    }
}

impl Header {
    pub fn kind(&self, c: &str) -> Kind {
        self.kind_in(c, 0)
    }

    /// What a pointer to a function gives, and what it takes, as C writes both. Nothing for
    /// one with any number of inputs, or that gives another function.
    // @spec CLIB-030
    pub fn given(&self, c: &str) -> Option<(String, Vec<String>)> {
        let mut c = c.trim().to_string();
        for _ in 0..20 {
            if c.contains('(') {
                break;
            }
            let name = bare(&c).0;
            let (name, stars) = name.strip_suffix('*').map_or((name, ""), |name| (bare(name).0, " *"));
            let next = self.names.get(name)?.trim();
            // `run *` for `typedef void run(int)`.
            c = match next.split_once('(') {
                Some((gives, given)) if !stars.is_empty() && !given.starts_with('*') => format!("{gives}(*)({given}"),
                _ => format!("{next}{stars}"),
            };
        }
        let (gives, rest) = c.split_once("(*")?;
        let given = rest.split_once(')').filter(|(word, _)| ["", "const"].contains(&word.trim()))?.1.trim().strip_prefix('(')?.strip_suffix(')')?;
        let (mut inputs, mut deep) = (vec![String::new()], 0);
        for letter in given.chars() {
            deep += match letter {
                '(' | '[' => 1,
                ')' | ']' => -1,
                _ => 0,
            };
            match letter {
                ',' if deep == 0 => inputs.push(String::new()),
                _ if deep < 0 => return None,
                _ => inputs.last_mut()?.push(letter),
            }
        }
        let inputs: Vec<String> = inputs.iter().map(|input| input.trim().to_string()).filter(|input| !input.is_empty() && input != "void").collect();
        (!inputs.iter().any(|input| input == "...")).then(|| (gives.trim().to_string(), inputs))
    }

    fn kind_in(&self, c: &str, depth: usize) -> Kind {
        let (c, _) = bare(c);
        if depth > 20 {
            return Kind::Other("a type that names itself".into());
        }
        if c.contains("(*") || c.contains('(') {
            return Kind::Function;
        }
        if c.ends_with(']') {
            return Kind::Other("an array".into());
        }
        if let Some(to) = c.strip_suffix('*') {
            let (to, mut constant) = bare(to);
            let to = self.plain(to, &mut constant);
            return match to.as_str() {
                "char" if constant => Kind::Text,
                "char" => Kind::Chars,
                "unsigned char" | "signed char" | "void" => Kind::Bytes(constant),
                to => match self.kind_in(to, depth + 1) {
                    Kind::Function => Kind::Function,
                    Kind::Other(why) if why.is_empty() => Kind::Handle(self.name_of(c.trim_end_matches('*'))),
                    Kind::Other(why) => Kind::Other(why),
                    to => Kind::Pointer(Box::new(to), constant),
                },
            };
        }
        let plain = self.plain(c, &mut false);
        if plain == "void" {
            return Kind::Nothing;
        }
        if plain == "_Bool" {
            return Kind::Bool;
        }
        if let Some((_, number)) = NUMBERS.iter().find(|(name, _)| *name == plain) {
            return Kind::Number(number);
        }
        if plain.starts_with("enum ") {
            return Kind::Number("Int32");
        }
        if plain.starts_with("union ") {
            return Kind::Other("a union".into());
        }
        if let Some(name) = plain.strip_prefix("struct ") {
            let fields = self.records.get(name).and_then(Option::as_ref);
            let crosses = |field: &Input| matches!(self.kind_in(&field.c, depth + 1), Kind::Number(_) | Kind::Bool | Kind::Text | Kind::Record(_));
            // A struct that cannot be copied may still be held. No words mark it.
            return if fields.is_some_and(|fields| !fields.is_empty() && fields.iter().all(crosses)) { Kind::Record(self.name_of(c)) } else { Kind::Other(String::new()) };
        }
        if plain.contains('*') || plain.contains('(') {
            return self.kind_in(&plain, depth + 1);
        }
        Kind::Other(format!("a {plain}"))
    }

    /// A type with the names that stand for others filled in.
    fn plain(&self, c: &str, constant: &mut bool) -> String {
        let mut c = c.to_string();
        for _ in 0..20 {
            let Some(next) = self.names.get(&c) else {
                return if self.records.contains_key(&c) { format!("struct {c}") } else { c };
            };
            let (next, more) = bare(next);
            *constant |= more;
            if next == c {
                break;
            }
            c = next.to_string();
        }
        c
    }

    /// The shortest name for a struct: `box` for `struct box` where C has both.
    fn name_of(&self, c: &str) -> String {
        let (c, _) = bare(c);
        c.strip_prefix("struct ").unwrap_or(c).to_string()
    }

    /// Whether it is a pointer to anything at all.
    pub fn is_void(&self, c: &str) -> bool {
        self.plain(bare(c).0, &mut false).strip_suffix('*').is_some_and(|to| self.plain(bare(to).0, &mut false) == "void")
    }

    pub fn is_int(&self, c: &str) -> bool {
        self.plain(bare(c).0, &mut false) == "int"
    }

    /// The struct whose name is like this, and whether its fields can all cross.
    pub fn type_like(&self, like: impl Fn(&str) -> bool) -> Option<(String, bool)> {
        let name = self.names.keys().chain(self.records.keys()).find(|name| like(name) && matches!(self.kind(&format!("{name} *")), Kind::Handle(_) | Kind::Pointer(..)))?;
        Some((name.clone(), matches!(self.kind(name), Kind::Record(_))))
    }

    pub fn fields(&self, name: &str) -> Vec<Input> {
        let plain = self.plain(name, &mut false);
        self.records.get(plain.strip_prefix("struct ").unwrap_or(&plain)).cloned().flatten().unwrap_or_default()
    }

    pub fn function(&self, name: &str) -> Option<&Function> {
        let same = |known: &&Function| known.name == name;
        self.functions.iter().find(same).or_else(|| {
            let plain = |name: &str| name.replace('_', "").to_lowercase();
            self.functions.iter().find(|known| plain(&known.name) == plain(name))
        })
    }

    // ---- What was read, as text to keep ----

    fn of(text: &str, print: &str) -> Header {
        let mut header = Header { print: print.into(), ..Header::default() };
        for line in text.lines() {
            let parts: Vec<&str> = line.split('\t').collect();
            let inputs = |parts: &[&str]| parts.chunks_exact(2).map(|pair| Input { name: pair[0].into(), c: pair[1].into() }).collect::<Vec<_>>();
            match parts[..] {
                ["name", name, of] => drop(header.names.insert(name.into(), of.into())),
                ["struct", name, shown, ref fields @ ..] => {
                    let fields = (shown == "shown").then(|| inputs(fields));
                    if fields.is_some() || !header.records.contains_key(name) {
                        header.records.insert(name.into(), fields);
                    }
                }
                ["fn", name, open, own, gives, ref given @ ..] => {
                    let made = Function { name: name.into(), gives: gives.into(), inputs: inputs(given), open: open == "open", own: own == "own" };
                    match header.functions.iter_mut().find(|known| known.name == name) {
                        Some(known) if made.own => *known = made,
                        Some(_) => {}
                        None => header.functions.push(made),
                    }
                }
                _ => {}
            }
        }
        header
    }
}

/// Runs Clang on a few lines of C.
fn clang(code: &str, words: &[&str], flags: &[String]) -> Result<Vec<u8>, String> {
    let mut child = Command::new("clang")
        .args(["-x", "c", "-std=gnu11", "-w"])
        .args(words)
        .args(flags)
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|why| crate::compiler::output::build::no_clang(&why))?;
    let _ = std::io::Write::write_all(&mut child.stdin.take().expect("it was asked for"), code.as_bytes());
    let done = child.wait_with_output().map_err(|why| format!("Lidra could not run Clang: {why}"))?;
    if done.status.success() { Ok(done.stdout) } else { Err(String::from_utf8_lossy(&done.stderr).trim_end().to_string()) }
}

/// Some C with all that it includes, where the values of macros count too.
pub fn expanded(code: &str, flags: &[String]) -> Result<String, String> {
    let bytes = [clang(code, &["-E", "-P"], flags)?, clang(code, &["-E", "-dM"], flags)?].concat();
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

/// A path as C names one, where `\` in a path of Windows would start a code.
pub fn written(path: &Path) -> String {
    let path = path.display().to_string();
    if cfg!(windows) { path.replace('\\', "/") } else { path }
}

/// Where a header is that some C includes, by the end of its path.
pub fn path_of(code: &str, flags: &[String], name: &str) -> Result<Option<PathBuf>, String> {
    match clang(code, &["-M"], flags) {
        Ok(said) => {
            // A rule for make: a space inside a path has `\` before it, and so has the end of a line.
            let said = String::from_utf8_lossy(&said).replace("\\\r\n", " ").replace("\\\n", " ").replace("\\ ", "\0");
            let mut paths = said.split_whitespace().map(|path| path.replace('\0', " "));
            Ok(paths.find(|path| Path::new(path).ends_with(name) && path.len() > name.len()).map(PathBuf::from))
        }
        Err(why) if why.contains("file not found") => Ok(None),
        Err(why) => Err(why),
    }
}

/// The functions and types that some C has, such as a line that includes a header.
/// `home` is the folder of the header, whose functions are the library's own.
// @spec CLIB-001
pub fn read(code: &str, flags: &[String], home: &Path) -> Result<Header, String> {
    // Everything that the header includes counts, so its text as Clang sees it is what is remembered.
    let whole = expanded(code, flags)?;
    let print = fingerprint([whole.as_bytes(), home.to_string_lossy().as_bytes(), VERSION].concat())[..24].to_string();
    let macros = whole.lines().filter_map(|line| line.strip_prefix("#define ")?.split_once('(')).filter(|(name, _)| !name.contains(' ')).map(|(name, _)| name.to_string()).collect();
    let kept: PathBuf = packages::cache().join("c").join("headers").join(&print);
    if let Ok(text) = fs::read_to_string(&kept) {
        return Ok(Header { macros, ..Header::of(&text, &print) });
    }
    let tree = clang(code, &["-fsyntax-only", "-Xclang", "-ast-dump=json"], flags)?;
    let text = digest(&tree, home);
    let half = kept.with_extension(format!("half-{}", std::process::id()));
    let _ = fs::create_dir_all(kept.with_file_name("")).and_then(|()| fs::write(&half, &text)).and_then(|()| crate::shared::names::moved(&half, &kept));
    Ok(Header { macros, ..Header::of(&text, &print) })
}

/// Changes with what is kept of a header.
const VERSION: &[u8] = b"3";

// ---- Clang's tree ----

/// A part of Clang's answer, without the places of things.
#[derive(Default)]
struct Node {
    text: String,
    parts: Vec<(String, Node)>,
}

impl Node {
    fn get(&self, name: &str) -> Option<&Node> {
        self.parts.iter().find(|(known, _)| known == name).map(|(_, node)| node)
    }

    fn text(&self, name: &str) -> &str {
        self.get(name).map_or("", |node| &node.text)
    }

    fn inner(&self) -> impl Iterator<Item = &Node> {
        self.get("inner").into_iter().flat_map(|inner| &inner.parts).map(|(_, node)| node)
    }

    fn kind(&self) -> &str {
        self.text("kind")
    }

    fn c(&self) -> &str {
        self.get("type").map_or("", |of| of.text("qualType"))
    }
}

struct Json<'t> {
    text: &'t [u8],
    at: usize,
    /// The file of the last place, since Clang only names one that is new.
    file: String,
}

impl Json<'_> {
    fn space(&mut self) {
        while self.text.get(self.at).is_some_and(u8::is_ascii_whitespace) {
            self.at += 1;
        }
    }

    fn quoted(&mut self) -> String {
        self.at += 1;
        let mut said = Vec::new();
        while let Some(&letter) = self.text.get(self.at) {
            self.at += 1;
            match letter {
                b'"' => break,
                b'\\' => {
                    said.push(match self.text.get(self.at) {
                        Some(b'n') => b'\n',
                        Some(b't') => b'\t',
                        Some(other) => *other,
                        None => b' ',
                    });
                    self.at += 1;
                }
                other => said.push(other),
            }
        }
        String::from_utf8_lossy(&said).into_owned()
    }

    fn node(&mut self) -> Node {
        self.space();
        let mut node = Node::default();
        match self.text.get(self.at) {
            Some(b'"') => node.text = self.quoted(),
            Some(open @ (b'{' | b'[')) => {
                let close = if *open == b'{' { b'}' } else { b']' };
                self.at += 1;
                loop {
                    self.space();
                    match self.text.get(self.at) {
                        None => break,
                        Some(letter) if *letter == close => {
                            self.at += 1;
                            break;
                        }
                        Some(b',') => self.at += 1,
                        Some(_) => {
                            let mut name = String::new();
                            if close == b'}' {
                                name = self.quoted();
                                self.space();
                                self.at += 1;
                            }
                            let file = (name == "includedFrom").then(|| self.file.clone());
                            let part = self.node();
                            self.file = file.unwrap_or(std::mem::take(&mut self.file));
                            match name.as_str() {
                                "file" => self.file = part.text,
                                "loc" => node.parts.push(("file".into(), Node { text: self.file.clone(), parts: vec![] })),
                                "range" | "includedFrom" | "spellingLoc" | "expansionLoc" | "offset" | "line" | "col" | "tokLen" => {}
                                _ => node.parts.push((name, part)),
                            }
                        }
                    }
                }
            }
            _ => {
                let start = self.at;
                while self.text.get(self.at).is_some_and(|letter| !b",]} \n\r\t".contains(letter)) {
                    self.at += 1;
                }
                node.text = String::from_utf8_lossy(&self.text[start..self.at]).into_owned();
            }
        }
        node
    }
}

/// The parts of Clang's tree that matter, as lines of text.
fn digest(tree: &[u8], home: &Path) -> String {
    let tree = Json { text: tree, at: 0, file: String::new() }.node();
    let home = written(home);
    let mut lines = String::new();
    // A struct without a name of its own is known by the name that stands for it.
    let mut nameless: BTreeMap<&str, String> = BTreeMap::new();
    for node in tree.inner() {
        match node.kind() {
            "RecordDecl" => {
                let whole = node.text("completeDefinition") == "true";
                let mut fields = String::new();
                let mut fits = true;
                for field in node.inner() {
                    match field.kind() {
                        "FieldDecl" => {
                            fits &= field.text("isBitfield") != "true" && !field.text("name").is_empty();
                            fields += &format!("\t{}\t{}", field.text("name"), field.c());
                        }
                        "RecordDecl" | "IndirectFieldDecl" => fits = false,
                        _ => {}
                    }
                }
                let shown = if whole && fits { "shown" } else { "hidden" };
                let fields = if whole && fits { fields } else { String::new() };
                match (node.text("tagUsed"), node.text("name")) {
                    ("union", _) => {}
                    (_, "") => drop(nameless.insert(node.text("id"), format!("{shown}{fields}"))),
                    (_, name) => lines += &format!("struct\t{name}\t{shown}{fields}\n"),
                }
            }
            "TypedefDecl" => {
                let name = node.text("name");
                // Clang 22 says it at the type itself.
                let owned = |inner: &Node| inner.get("ownedTagDecl").or_else(|| inner.get("decl").filter(|_| inner.text("isTagOwned") == "true")).map(|tag| tag.text("id").to_string());
                let id = node.inner().find_map(owned).unwrap_or_default();
                if let Some(made) = nameless.get(id.as_str()) {
                    lines += &format!("struct\t{name}\t{made}\nname\t{name}\tstruct {name}\n");
                } else {
                    lines += &format!("name\t{name}\t{}\n", node.c());
                }
            }
            "FunctionDecl" if node.text("storageClass") != "static" => {
                let c = node.c();
                // `int (const char *)`, or one that gives a function: `void (*(int))(int)`.
                let gives = c.split_once('(').map_or(c, |(gives, _)| gives).trim();
                let own = !home.is_empty() && written(Path::new(node.text("file"))).starts_with(&home);
                lines += &format!("fn\t{}\t{}\t{}\t{gives}", node.text("name"), if node.text("variadic") == "true" { "open" } else { "closed" }, if own { "own" } else { "other" });
                for input in node.inner().filter(|inner| inner.kind() == "ParmVarDecl") {
                    lines += &format!("\t{}\t{}", input.text("name"), input.c());
                }
                lines.push('\n');
            }
            _ => {}
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    // @spec CLIB-030
    #[test]
    fn a_given_function_is_read_from_its_type() {
        let header = Header::of("name\trun\tint (void *, int)\nname\tasks\trun *\n", "");
        let given = |c: &str| header.given(c).map(|(gives, takes)| format!("{gives} <- {}", takes.join(" | ")));
        assert_eq!(given("asks").as_deref(), Some("int <- void * | int"));
        assert_eq!(given("run *").as_deref(), Some("int <- void * | int"));
        assert_eq!(given("const char *(*)(void)").as_deref(), Some("const char * <- "));
        assert_eq!(given("void (*)(void (*)(int, char), int)").as_deref(), Some("void <- void (*)(int, char) | int"));
        assert_eq!(given("int (*)(const char *, ...)"), None);
        assert_eq!(given("void (*(*)(int))(char)"), None);
    }

    #[test]
    fn a_type_is_known_by_what_it_stands_for() {
        let header = Header::of("name\tBytef\tByte\nname\tByte\tunsigned char\nname\tuLongf\tunsigned long\nstruct\tdb\thidden\nname\tdb\tstruct db\nstruct\tpoint\tshown\tx\tdouble\nname\trun\tvoid (*)(int)\n", "");
        let kind = |c: &str| header.kind(c);
        assert_eq!(kind("const Bytef *"), Kind::Bytes(true));
        assert_eq!(kind("uLongf *"), Kind::Pointer(Box::new(Kind::Number("Int")), false));
        assert_eq!(kind("db *"), Kind::Handle("db".into()));
        assert_eq!(kind("struct db **"), Kind::Pointer(Box::new(Kind::Handle("db".into())), false));
        assert_eq!(kind("const struct point *"), Kind::Pointer(Box::new(Kind::Record("point".into())), true));
        assert_eq!(kind("const char *"), Kind::Text);
        assert_eq!(kind("run"), Kind::Function);
        assert_eq!(header.given("run"), Some(("void".into(), vec!["int".into()])));
        assert_eq!(kind("long double"), Kind::Other("a long double".into()));
    }
}
