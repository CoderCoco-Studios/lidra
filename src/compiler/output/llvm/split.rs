//! Cuts a program in LLVM's form into pieces, which are turned into machine code side by side.

use super::small::{names, only_named};
use std::collections::{HashMap, HashSet};

/// How much text is worth a piece of its own.
const ENOUGH: usize = 100_000;

/// What a name gets in front that more than one piece uses, since the runtime can have
/// something else under the same name.
const SHARED: &str = "of.";

/// Something with a name in the program.
struct Part<'p> {
    name: &'p str,
    text: &'p str,
    /// The names that it uses.
    uses: HashSet<&'p str>,
}

impl Part<'_> {
    fn is_function(&self) -> bool {
        self.text.starts_with("define ")
    }

    /// Whether nothing outside the program names it.
    fn is_internal(&self) -> bool {
        self.text.starts_with("define internal ") || self.is_kept_as("internal ")
    }

    fn is_elsewhere(&self) -> bool {
        self.text.starts_with("declare ") || self.is_kept_as("external ")
    }

    /// Letters and rows, which each piece can have for itself.
    fn is_private(&self) -> bool {
        self.is_kept_as("private ")
    }

    /// Whether this is no function, and the first word of what it is.
    fn is_kept_as(&self, how: &str) -> bool {
        self.text.starts_with('@') && self.text.split_once(" = ").is_some_and(|(_, rest)| rest.starts_with(how))
    }
}

/// The program in at most so many pieces, each of which is whole for LLVM.
// @spec LLVM-021
pub fn split(program: &str, most: usize) -> Vec<String> {
    let count = most.min(program.len() / ENOUGH);
    // A name in quotes is known outside the program.
    if count < 2 || program.contains("@\"") {
        return vec![program.into()];
    }
    let (mut every, mut parts) = (String::new(), Vec::new());
    let mut at = 0;
    while at < program.len() {
        let end = if program[at..].starts_with("define ") { program[at..].find("\n}\n").map(|end| end + 3) } else { program[at..].find('\n').map(|end| end + 1) }.map_or(program.len(), |end| at + end);
        let text = &program[at..end];
        if ["define ", "declare ", "@"].iter().any(|start| text.starts_with(start)) {
            let mut all = names(text);
            let name = all.next().unwrap_or_default();
            parts.push(Part { name, text, uses: all.collect() });
        } else {
            every += text;
        }
        at = end;
    }
    let by_name: HashMap<&str, usize> = parts.iter().enumerate().map(|(at, part)| (part.name, at)).collect();

    // The longest come first, each to the piece that has least. What is no function is in the first.
    let mut piece_of = vec![0; parts.len()];
    let mut sizes = vec![0; count];
    let mut functions: Vec<usize> = (0..parts.len()).filter(|at| parts[*at].is_function()).collect();
    functions.sort_by_key(|at| std::cmp::Reverse(parts[*at].text.len()));
    for at in functions {
        let least = (0..count).min_by_key(|piece| sizes[*piece]).unwrap_or(0);
        piece_of[at] = least;
        sizes[least] += parts[at].text.len();
    }

    // What each piece has, and what it only names.
    let mut asked: Vec<HashSet<usize>> = vec![HashSet::new(); count];
    let mut shared = HashSet::new();
    for piece in 0..count {
        let mut to_do: Vec<usize> = (0..parts.len()).filter(|at| piece_of[*at] == piece && !parts[*at].is_private() && !parts[*at].is_elsewhere()).collect();
        while let Some(at) = to_do.pop() {
            for used in parts[at].uses.iter().filter_map(|name| by_name.get(name)) {
                let is_new = asked[piece].insert(*used);
                if is_new && parts[*used].is_private() {
                    to_do.push(*used);
                } else if parts[*used].is_internal() && piece_of[*used] != piece {
                    shared.insert(parts[*used].name);
                }
            }
        }
    }
    (0..count).map(|piece| {
        let mut text = every.clone();
        for (at, part) in parts.iter().enumerate() {
            let is_asked = asked[piece].contains(&at);
            let is_here = if part.is_private() || part.is_elsewhere() { is_asked } else { piece_of[at] == piece };
            if is_here {
                let opened = shared.contains(part.name).then(|| part.text.replacen(" internal ", " hidden ", 1));
                renamed(opened.as_deref().unwrap_or(part.text), &shared, &mut text);
            } else if is_asked && part.is_function() {
                let head = part.text.lines().next().unwrap_or_default();
                let head = head.split(" !dbg ").next().unwrap_or(head).trim_end_matches(" {");
                renamed(&head.replacen("define ", "declare ", 1).replacen(" internal ", " hidden ", 1), &shared, &mut text);
                text.push('\n');
            } else if is_asked {
                renamed(&only_named(part.text).unwrap_or_default(), &shared, &mut text);
            }
        }
        text
    }).collect()
}

/// Adds some text, with the start before each name that pieces share.
fn renamed(from: &str, shared: &HashSet<&str>, to: &mut String) {
    let mut rest = from;
    while let Some(at) = rest.find('@') {
        to.push_str(&rest[..=at]);
        rest = &rest[at + 1..];
        let name = names_end(rest);
        if shared.contains(&rest[..name]) {
            to.push_str(SHARED);
        }
        to.push_str(&rest[..name]);
        rest = &rest[name..];
    }
    to.push_str(rest);
}

fn names_end(text: &str) -> usize {
    text.find(|letter: char| !letter.is_ascii_alphanumeric() && !"._".contains(letter)).unwrap_or(text.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    // @spec LLVM-021
    #[test]
    fn each_piece_is_whole() {
        let long = "  ; nothing\n".repeat(ENOUGH / 11);
        let program = format!("target triple = \"x\"\n%T = type {{ i64 }}\n@row = private unnamed_addr constant [1 x i8] c\"a\"\n@both = internal global %T zeroinitializer\n@one = internal global i64 1\n@open = hidden global i64 2\ndeclare hidden void @far(ptr)\ndefine internal void @first(ptr %a) nounwind !dbg !1 {{\n{long}  call void @second(ptr @row)\n  store i64 1, ptr @both\n  store i64 1, ptr @open\n  ret void\n}}\ndefine internal void @second(ptr %a) nounwind {{\n{long}  call void @far(ptr @both)\n  ret void\n}}\n!1 = !{{}}\n");
        let pieces = split(&program, 4);
        assert_eq!(pieces.len(), 2);
        let has = |piece: usize, wanted: &str| assert!(pieces[piece].contains(wanted), "piece {piece} has no {wanted:?}");
        for piece in 0..2 {
            has(piece, "target triple = \"x\"\n%T = type { i64 }\n");
            has(piece, "\n!1 = !{}\n");
        }
        let first = pieces.iter().position(|piece| piece.contains("define internal void @first(ptr %a) nounwind !dbg !1 {")).expect("one has it");
        has(first, "declare hidden void @of.second(ptr %a) nounwind\n");
        has(first, "@row = private");
        has(first, "store i64 1, ptr @of.both");
        has(1 - first, "define hidden void @of.second(ptr %a) nounwind {");
        has(1 - first, "declare hidden void @far(ptr)\n");
        has(0, "@of.both = hidden global %T zeroinitializer\n");
        has(1, "@of.both = external hidden global %T\n");
        has(0, "@open = hidden global i64 2\n");
        has(0, "@one = internal global i64 1\n");
        assert!(!pieces[1].contains("@one"));
        assert_eq!(split(&program, 1), [program]);
    }
}
