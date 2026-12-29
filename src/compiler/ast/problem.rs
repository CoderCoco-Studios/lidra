//! What is wrong with a Lidra file, and how it is shown.

use crate::compiler::ast::guesses;
use crate::compiler::ast::source::{Files, Span};

#[derive(Debug, Clone)]
pub struct Problem {
    pub span: Span,
    what: String,
    notes: Vec<String>,
    /// The rules and choices behind the code.
    reasons: Vec<String>,
}

impl Problem {
    pub fn new(span: Span, what: impl Into<String>) -> Problem {
        Problem { span, what: what.into(), notes: Vec::new(), reasons: Vec::new() }
    }

    pub fn note(mut self, note: impl Into<String>) -> Problem {
        self.notes.push(note.into());
        self
    }

    /// Adds to what is wrong.
    pub fn more(mut self, words: &str) -> Problem {
        self.what += words;
        self
    }

    /// Adds a note before the others.
    pub fn first(mut self, note: impl Into<String>) -> Problem {
        self.notes.insert(0, note.into());
        self
    }

    /// Puts notes around the others, which stand further in if they are `under` one.
    pub fn around(mut self, before: Vec<String>, under: bool, after: Vec<String>) -> Problem {
        let others = std::mem::replace(&mut self.notes, before);
        self.notes.extend(others.into_iter().map(|note| if under { format!("  {note}") } else { note }));
        self.notes.extend(after);
        self
    }

    /// Whether these words are in what it says.
    pub fn says(&self, words: &str) -> bool {
        self.what.contains(words)
    }

    /// Adds the words of a rule or choice that the code keeps or proves.
    // @spec APP-024
    pub fn because(&mut self, reason: impl Into<String>) {
        let reason = reason.into();
        if !self.reasons.contains(&reason) {
            self.reasons.push(reason);
        }
    }

    /// Adds the known name closest to an unknown one, if any is close.
    // @spec TOOL-016
    pub fn suggest<'a>(self, unknown: &str, known: impl IntoIterator<Item = &'a str>) -> Problem {
        match guesses::type_for(unknown).or_else(|| closest(unknown, known)) {
            Some(name) => self.note(format!("try: {name}")),
            None => self,
        }
    }
}

/// Every problem, in line order, each ending with what the code is for.
// @spec TOOL-010, TOOL-011, TOOL-014
pub fn show(files: &Files, mut problems: Vec<Problem>, purposes: &[Option<String>]) -> String {
    problems.sort_by_key(|problem| (files.line(problem.span), problem.span.file, problem.span.start));
    problems.sort_by_key(|problem| problem.span.file);
    let mut shown = String::new();
    let mut last = String::new();
    for problem in problems {
        let file = files.of(problem.span);
        let (line, position) = file.place(problem.span.start as usize);
        let code = file.line(line);
        let mark: String = code.chars().take(position - 1).map(|letter| if letter == '\t' { '\t' } else { ' ' }).collect();
        let mut text = format!("{}: {}\n  {code}\n  {mark}^\n", files.place(problem.span), problem.what);
        for note in problem.notes.iter().chain(&problem.reasons) {
            text += &format!("  {note}\n");
        }
        if let Some(Some(purpose)) = purposes.get(problem.span.file as usize) {
            text += purpose;
        }
        if text != last {
            shown += &text;
        }
        last = text;
    }
    shown
}

/// A text as Lidra code would write it, with hidden characters made visible.
pub fn quote(text: &str) -> String {
    let inside: String = text
        .chars()
        .map(|letter| match letter {
            '\n' => "\\n".to_string(),
            '"' | '\\' | '{' | '}' => format!("\\{letter}"),
            _ => visible(letter),
        })
        .collect();
    format!("\"{inside}\"")
}

pub fn visible(letter: char) -> String {
    if letter.is_control() { letter.escape_unicode().to_string() } else { letter.to_string() }
}

/// The known name that differs least from an unknown one, by two letters at most.
pub fn closest<'a>(unknown: &str, known: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let nearest = known.into_iter().map(|name| (distance(unknown, name), name)).min_by_key(|(distance, _)| *distance)?;
    (1..=2).contains(&nearest.0).then_some(nearest.1)
}

/// How many letters must be added, removed or replaced to turn one name into the
/// other, counting two swapped neighbors as two.
fn distance(from: &str, to: &str) -> usize {
    let to: Vec<char> = to.chars().collect();
    let mut row: Vec<usize> = (0..=to.len()).collect();
    for (i, a) in from.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, b) in to.iter().enumerate() {
            let replaced = diagonal + usize::from(a != *b);
            diagonal = row[j + 1];
            row[j + 1] = replaced.min(diagonal + 1).min(row[j] + 1);
        }
    }
    row[to.len()]
}
