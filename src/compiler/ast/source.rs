//! The text of the files being checked, and places in it.

use std::path::PathBuf;

#[derive(Clone)]
pub struct File {
    /// As messages show it.
    pub name: String,
    pub text: String,
    /// The folder of the program it is in.
    pub folder: PathBuf,
    /// Where each line starts.
    lines: Vec<usize>,
}

impl File {
    pub fn new(name: String, text: String) -> File {
        let lines = std::iter::once(0).chain(text.match_indices('\n').map(|(at, _)| at + 1)).collect();
        File { name, text, folder: PathBuf::new(), lines }
    }

    /// The line and the position in it, both from 1.
    pub fn place(&self, at: usize) -> (usize, usize) {
        let line = self.lines.partition_point(|start| *start <= at);
        let start = self.lines[line - 1];
        let before = self.text[start..at.min(self.text.len())].trim_start_matches('\u{feff}');
        (line, before.chars().count() + 1)
    }

    pub fn line(&self, number: usize) -> &str {
        let start = self.lines[number - 1];
        let end = self.lines.get(number).map_or(self.text.len(), |next| next - 1);
        self.text[start..end].trim_end_matches('\r').trim_start_matches('\u{feff}')
    }
}

/// A stretch of one file, in bytes.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash, PartialOrd, Ord)]
pub struct Span {
    pub file: u32,
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub fn new(file: usize, start: usize, end: usize) -> Span {
        Span { file: file as u32, start: start as u32, end: end as u32 }
    }

    pub fn to(self, end: Span) -> Span {
        Span { end: end.end.max(self.start), ..self }
    }
}

#[derive(Default, Clone)]
pub struct Files(pub Vec<File>);

impl Files {
    pub fn of(&self, span: Span) -> &File {
        &self.0[span.file as usize]
    }

    /// The code there, on one line.
    pub fn written(&self, span: Span) -> String {
        let text = &self.of(span).text[span.start as usize..span.end as usize];
        text.lines().map(str::trim).filter(|line| !line.is_empty()).collect::<Vec<_>>().join(" ")
    }

    pub fn line(&self, span: Span) -> usize {
        self.of(span).place(span.start as usize).0
    }

    /// The place that `place` wrote, as a stretch without length.
    pub fn at(&self, place: &str) -> Option<Span> {
        let mut parts = place.trim_end_matches([':', ' ']).rsplitn(3, ':');
        let (position, line) = (parts.next()?.parse::<usize>().ok()?, parts.next()?.parse::<usize>().ok()?);
        let name = parts.next()?;
        let file = self.0.iter().position(|file| file.name == name)?;
        let start = *self.0[file].lines.get(line.checked_sub(1)?)?;
        let before: usize = self.0[file].line(line).chars().take(position - 1).map(char::len_utf8).sum();
        Some(Span::new(file, start + before, start + before))
    }

    /// `file:line:position`
    pub fn place(&self, span: Span) -> String {
        let file = self.of(span);
        let (line, position) = file.place(span.start as usize);
        format!("{}:{line}:{position}", file.name)
    }
}
