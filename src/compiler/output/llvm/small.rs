//! The runtime's small functions, which LLVM puts into a program where it calls them.

use crate::compiler::output::runtime::words;
use std::collections::{HashMap, HashSet};

/// How many lines a function may have. LLVM itself decides which of these are worth it.
const LINES: usize = 60;

/// How many a function may have that its writer wants inside its callers.
const WANTED: usize = 300;

/// The names that some text in LLVM's form uses.
pub fn names(text: &str) -> impl Iterator<Item = &str> {
    text.split('@').skip(1).map(|rest| &rest[..rest.find(|letter: char| !letter.is_ascii_alphanumeric() && !"._".contains(letter)).unwrap_or(rest.len())])
}

/// The type that some text starts with.
fn first_type(text: &str) -> &str {
    let mut depth = 0;
    let end = text.char_indices().find(|(_, letter)| {
        depth += i32::from("{[<".contains(*letter)) - i32::from("}]>".contains(*letter));
        depth == 0 && *letter == ' '
    });
    // What is packed has a bracket of its own around it.
    end.map_or(text, |(at, _)| text[..at].trim_end_matches(','))
}

/// The same variable, for a program that only names it.
pub fn only_named(line: &str) -> Option<String> {
    let (name, rest) = line.split_once(" = ")?;
    if rest.starts_with("private ") || rest.contains("external ") {
        // Letters are cheap and only named here, and the others are not in the runtime.
        return Some(format!("{line}\n"));
    }
    let (at, kind) = ["global ", "constant "].iter().filter_map(|kind| Some((rest.find(kind)?, kind))).min()?;
    let each_thread = if rest[..at].contains("thread_local") { "thread_local " } else { "" };
    Some(format!("{name} = external hidden {each_thread}{kind}{}\n", first_type(&rest[at + kind.len()..])))
}

/// A line without what is said about it from the first of these on.
fn without<'l>(line: &'l str, gone: &[String]) -> &'l str {
    let said = line.match_indices(", !").map(|(at, _)| at).find(|at| {
        let one = line[at + 2..].split(", ").next().unwrap_or_default();
        gone.iter().any(|number| one.ends_with(number.as_str()))
    });
    said.map_or(line, |at| &line[..at])
}

/// The runtime without the functions of its system's headers that it does not use. Clang
/// writes them all, and there can be more of them than of its own.
pub fn without_headers(runtime: &str, c: &str) -> String {
    let own: HashSet<&str> = words(c).collect();
    let mut parts = Vec::new();
    let mut at = 0;
    while at < runtime.len() {
        let end = if runtime[at..].starts_with("define ") { runtime[at..].find("\n}\n").map(|end| end + 3) } else { runtime[at..].find('\n').map(|end| end + 1) }.map_or(runtime.len(), |end| at + end);
        parts.push(&runtime[at..end]);
        at = end;
    }
    // A name in quotes was given by the runtime, and WebAssembly has its own name for `main`.
    let strange: HashMap<&str, &str> = parts.iter().filter(|part| part.starts_with("define ")).filter_map(|part| names(part).next().map(|name| (name, *part))).filter(|(name, _)| !name.is_empty() && !own.contains(name) && !name.contains("main")).collect();
    let mut asked: Vec<&str> = parts.iter().filter(|part| names(part).next().is_none_or(|name| !strange.contains_key(name)) || !part.starts_with("define ")).flat_map(|part| names(part)).collect();
    let mut kept = HashSet::new();
    while let Some(name) = asked.pop() {
        if let (Some(part), true) = (strange.get(name), !kept.contains(name)) {
            kept.insert(name);
            asked.extend(names(part));
        }
    }
    parts.into_iter().filter(|part| !part.starts_with("define ") || names(part).next().is_none_or(|name| !strange.contains_key(name) || kept.contains(name))).collect()
}

/// What a runtime that LLVM made quick has for its programs: its small functions, and how to
/// name the rest.
pub fn small(runtime: &str) -> String {
    let mut kept = String::new();
    // What these say names functions that may not be there.
    let gone: Vec<String> = runtime.lines().filter(|line| line.starts_with('!') && line.contains('@')).filter_map(|line| line.split_once(" = ")).map(|(number, _)| format!(" {number}")).collect();
    let wanted: Vec<String> = runtime.lines().filter(|line| line.starts_with("attributes ") && (line.contains(" inlinehint ") || line.contains(" alwaysinline "))).filter_map(|line| line.split(' ').nth(1)).map(|number| format!(" {number} ")).collect();
    let mut lines = runtime.lines();
    while let Some(line) = lines.next() {
        if line.starts_with("define ") {
            let body: Vec<&str> = lines.by_ref().take_while(|line| *line != "}").collect();
            let most = if wanted.iter().any(|number| line.contains(number.as_str())) { WANTED } else { LINES };
            if body.len() <= most {
                let body: Vec<&str> = body.iter().map(|line| without(line, &gone)).collect();
                kept += &format!("{}\n{}\n}}\n", line.replacen("define ", "define available_externally ", 1), body.join("\n"));
            }
            // A longer one is declared by the program that calls it, or below.
            let head = line.strip_suffix(" {").unwrap_or(line).replacen("define ", "declare ", 1);
            kept += &format!("{}\n", head.split(" section ").next().unwrap_or_default());
        } else if line.starts_with('@') {
            kept += &only_named(line).unwrap_or_default();
        } else if line.starts_with('!') && line.contains('@') {
            // Which functions an address may lead to matters only where they all are.
        } else if ["%", "declare ", "attributes ", "!", "target "].iter().any(|start| line.starts_with(start)) {
            kept += &format!("{line}\n");
        }
    }
    kept
}

/// The runtime with something in place of what a program may fill in and leaves out. The
/// linker for Windows asks for all that is named, also where what names it is not used.
pub fn filled(runtime: &str, own: &str) -> String {
    if !runtime.lines().any(|line| line.starts_with("target triple") && line.contains("-windows-")) {
        return runtime.into();
    }
    let filled = runtime.lines().map(|line| {
        if !names(line).next().is_some_and(|name| name.starts_with(own)) {
            return line.into();
        }
        if let Some(head) = line.strip_prefix("declare ") {
            return format!("define weak {head} {{\n  unreachable\n}}");
        }
        let Some((name, rest)) = line.split_once(" = external ") else { return line.into() };
        let Some(at) = ["global ", "constant "].iter().filter_map(|kind| Some(rest.find(kind)? + kind.len())).min() else { return line.into() };
        let of = first_type(&rest[at..]);
        format!("{name} = weak {}{of} zeroinitializer{}", &rest[..at], &rest[at + of.len()..])
    });
    filled.collect::<Vec<String>>().join("\n") + "\n"
}

/// What says for which machine it is, and nothing else of it.
pub fn machine(small: &str) -> String {
    small.lines().filter(|line| line.starts_with("target ") || line.starts_with("attributes ")).map(|line| format!("{line}\n")).collect()
}

/// A program without the functions that its runtime has too, and without the names that
/// it does not use then.
pub fn alone(program: &str) -> String {
    let (mut own, mut elsewhere) = (String::new(), Vec::new());
    let mut lines = program.lines();
    while let Some(line) = lines.next() {
        if line.starts_with("define available_externally ") {
            lines.by_ref().find(|line| *line == "}");
            elsewhere.push(line.strip_suffix(" {").unwrap_or(line).replacen("define available_externally ", "declare ", 1));
        } else if line.starts_with("declare ") || line.starts_with('@') && line.contains(" = external ") {
            elsewhere.push(line.into());
        } else {
            own.extend([line, "\n"]);
        }
    }
    let used: HashSet<&str> = names(&own).collect();
    let kept: String = elsewhere.iter().filter(|line| names(line).next().is_some_and(|name| used.contains(name))).map(|line| format!("{line}\n")).collect();
    kept + &own
}

/// What of that a program needs: the functions that it calls, and those that they call.
pub fn needed(small: &str, program: &str) -> String {
    let (mut functions, mut heads, mut rest) = (HashMap::new(), HashMap::new(), String::new());
    // Both know some types of Lidra's own library, by the same names.
    let types: HashSet<&str> = program.lines().filter(|line| line.starts_with('%') && !line.ends_with(" opaque")).filter_map(|line| line.split(' ').next()).collect();
    let mut at = 0;
    while at < small.len() {
        let end = if small[at..].starts_with("define ") { small[at..].find("\n}\n").map(|end| end + 3) } else { small[at..].find('\n').map(|end| end + 1) }.map_or(small.len(), |end| at + end);
        let part = &small[at..end];
        match names(part).next() {
            Some(name) if part.starts_with("define ") => {
                functions.insert(name, part);
            }
            Some(name) if part.starts_with(['@', 'd']) => {
                heads.insert(name, part);
            }
            _ if part.split(' ').next().is_some_and(|name| types.contains(name)) => {}
            _ => rest += part,
        }
        at = end;
    }
    let own = |line: &&str| ["define ", "declare ", "@"].iter().any(|start| line.starts_with(start));
    let (named, made): (Vec<&str>, Vec<&str>) = program.lines().filter(own).partition(|line| line.starts_with("declare ") || line.contains(" external "));
    let [named, made] = [named, made].map(|lines| lines.into_iter().filter_map(|line| names(line).next()).collect::<HashSet<_>>());
    let (mut seen, mut asked) = (HashSet::new(), names(program).collect::<Vec<_>>());
    let mut picked = String::new();
    while let Some(name) = asked.pop() {
        if made.contains(name) || !seen.insert(name) {
            continue;
        }
        let Some(part) = functions.get(name).or_else(|| heads.get(name).filter(|_| !named.contains(name))) else { continue };
        picked += part;
        asked.extend(names(part));
    }
    rest + &picked
}
