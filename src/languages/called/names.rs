//! Names in the style of another language.

use std::collections::HashSet;

/// The words of a name as Lidra writes it: `keep_those`, `NoSuchCode`, `Email.looks_right`.
fn parts(name: &str) -> Vec<String> {
    let letters: Vec<char> = name.chars().collect();
    let mut words = vec![String::new()];
    for (at, letter) in letters.iter().enumerate() {
        if *letter == '_' || *letter == '.' {
            words.push(String::new());
            continue;
        }
        let before = at.checked_sub(1).map(|at| letters[at]);
        let starts = letter.is_ascii_uppercase() && before.is_some_and(|before| !before.is_ascii_uppercase() || letters.get(at + 1).is_some_and(|next| next.is_ascii_lowercase()));
        if starts {
            words.push(String::new());
        }
        words.last_mut().expect("there is always one").push(letter.to_ascii_lowercase());
    }
    words.retain(|word| !word.is_empty());
    words
}

fn capital(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect())
}

pub fn snake(name: &str) -> String {
    parts(name).join("_")
}

pub fn camel(name: &str) -> String {
    parts(name).iter().enumerate().map(|(at, word)| if at == 0 { word.clone() } else { capital(word) }).collect()
}

/// A type's or an error's name, which Lidra writes so itself, but for the dot of a rule's error.
pub fn pascal(name: &str) -> String {
    if name.contains(['.', '_']) { name.split(['.', '_']).map(capital).collect() } else { capital(name) }
}

/// Gives each thing a name that nothing else has.
#[derive(Clone, Default)]
pub struct Taken(HashSet<String>);

impl Taken {
    pub fn with<'n>(names: impl IntoIterator<Item = &'n str>) -> Taken {
        Taken(names.into_iter().map(String::from).collect())
    }

    pub fn free(&mut self, name: String) -> String {
        let mut name = name;
        while !self.0.insert(name.clone()) {
            name.push('_');
        }
        name
    }
}

/// The name of an input, which may have none in Lidra.
pub fn input(name: &str) -> &str {
    if name.trim_matches('_').is_empty() { "value" } else { name }
}

/// `ShopPrices` is `shop-prices`.
pub fn dashed(name: &str) -> String {
    parts(name).join("-")
}

/// What a language has under names of its own, which a package of the same name would hide,
/// or be hidden by.
const OWN: [(&str, &str); 4] = [
    ("js", "assert async_hooks buffer child_process cluster console constants crypto dgram diagnostics_channel dns domain events fs http http2 https inspector module net os path perf_hooks process punycode querystring readline repl stream string_decoder sys timers tls trace_events tty url util v8 vm wasi worker_threads zlib"),
    ("python", "abc antigravity argparse array ast asyncio atexit base64 bdb binascii bisect builtins bz2 cProfile calendar cmath cmd code codecs codeop collections colorsys compileall concurrent configparser contextlib contextvars copy copyreg csv ctypes curses dataclasses datetime dbm decimal difflib dis doctest email encodings ensurepip enum errno faulthandler fcntl filecmp fileinput fnmatch fractions ftplib functools gc genericpath getopt getpass gettext glob graphlib grp gzip hashlib heapq hmac html http idlelib imaplib importlib inspect io ipaddress itertools json keyword linecache locale logging lzma mailbox marshal math mimetypes mmap modulefinder msvcrt multiprocessing netrc nt ntpath nturl2path numbers opcode operator optparse os pathlib pdb pickle pickletools pkgutil platform plistlib poplib posix posixpath pprint profile pstats pty pwd py_compile pyclbr pydoc pydoc_data pyexpat queue quopri random re readline reprlib resource rlcompleter runpy sched secrets select selectors shelve shlex shutil signal site smtplib socket socketserver sqlite3 sre_compile sre_constants sre_parse ssl stat statistics string stringprep struct subprocess symtable sys sysconfig syslog tabnanny tarfile tempfile termios textwrap this threading time timeit tkinter token tokenize tomllib trace traceback tracemalloc tty turtle turtledemo types typing unicodedata unittest urllib uuid venv warnings wave weakref webbrowser winreg winsound wsgiref xml xmlrpc zipapp zipfile zipimport zlib zoneinfo"),
    ("rust", "alloc core proc_macro std test as async await box break const continue crate dyn else enum extern false final fn for gen if impl in let loop macro match mod move mut priv pub ref return self static struct super trait true try type unsafe unsized use virtual where while yield abstract become do override typeof"),
    ("go", "all archive bufio bytes cmd cmp compress container context crypto database debug embed encoding errors expvar flag fmt go hash html image index internal io iter log main maps math mime net os path plugin reflect regexp runtime slices sort std strconv strings structs sync syscall testing text time tool unicode unique unsafe vendor weak"),
];

/// Whether a package would have the name of something that its language has itself.
pub fn is_own(language: &str, name: &str) -> bool {
    let name = if language == "go" { name.split('/').next().unwrap_or_default().into() } else { name.replace('-', "_") };
    OWN.iter().any(|(known, own)| *known == language && own.split(' ').any(|own| own == name))
}

/// The name of a package that says none: `ShopPrices` is `shop-prices`.
pub fn package(language: &str, module: &str) -> String {
    let name = dashed(module);
    if is_own(language, &name) { name + "-library" } else { name }
}
