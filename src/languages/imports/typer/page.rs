//! A typings file as its lines, and the calls that a program makes of it.

use super::*;

/// A typings file, in Lidra's layout.
#[derive(Clone, Default)]
pub struct Page {
    pub(super) head: String,
    pub(super) imports: Vec<String>,
    pub(super) held: Vec<String>,
    pub(super) records: Vec<String>,
    pub(super) shapes: Vec<Line>,
}

/// A shape as text.
#[derive(Clone, PartialEq)]
pub(super) struct Line {
    pub(super) on: String,
    pub(super) of: bool,
    pub(super) name: String,
    pub(super) theirs: String,
    /// The types that each call says anew. Those that nothing names are not written.
    pub(super) generics: Vec<String>,
    pub(super) params: Vec<LineParam>,
    pub(super) gives: String,
    /// What a C shape says about errors and freeing.
    pub(super) after: String,
    pub(super) mark: String,
}

#[derive(Clone, PartialEq)]
pub(super) struct LineParam {
    pub(super) name: String,
    pub(super) theirs: String,
    pub(super) how: How,
    pub(super) kind: String,
    /// The whole input as it is written, where C has something to say of it.
    pub(super) whole: String,
}

pub(super) fn squeezed(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Page {
    pub(super) fn new(library: &Library, by: Option<&str>, module: Option<&str>) -> Page {
        let (name, said) = library.name.split_once('/').filter(|_| library.language == "python").map_or((library.name.as_str(), None), |(name, module)| (name, Some(module)));
        let known = module.filter(|module| *module != crate::shared::names::module_of(name)).or(said).map_or(String::new(), |module| format!(" module \"{module}\""));
        let by = by.map_or(String::new(), |by| format!(" by \"{by}\""));
        Page { head: format!("typings for {} \"{name}\"{known}{by}", library.language), ..Page::default() }
    }

    pub fn of(files: &Files, typings: &Typings) -> Page {
        let text = |span: Span| files.written(span);
        let mut page = Page::default();
        if let Some((library, _)) = &typings.library {
            page.head = Page::new(library, typings.by.as_deref(), typings.module.as_deref()).head + &typings.header.as_ref().map_or(String::new(), |header| format!(" header \"{header}\""));
        }
        page.imports = typings.imports.iter().map(|import| squeezed(&text(import.span))).collect();
        page.held = typings.held.iter().map(|held| format!("type {}{}{}{}", held.name.text, typings.from.iter().find(|(name, _)| *name == held.name.text).map_or(String::new(), |(_, from)| format!(" from \"{from}\"")), held.theirs.as_ref().map_or(String::new(), |whole| format!(" \"{whole}\"")), held.freed.as_ref().map_or(String::new(), |by| format!(" freed by {by}")))).collect();
        page.records = typings.types.iter().map(|item| files.of(item.span).text[item.span.start as usize..item.span.end as usize].to_string()).collect();
        page.shapes = typings.shapes.iter().map(|shape| Line::of(files, shape)).collect();
        page
    }

    // @spec IMP-013
    pub fn text(&self) -> String {
        let mut blocks = vec![self.head.clone()];
        blocks.extend((!self.imports.is_empty()).then(|| self.imports.join("\n")));
        blocks.extend((!self.held.is_empty()).then(|| self.held.join("\n")));
        blocks.extend(self.records.iter().cloned());
        let mut together = false;
        for shape in &self.shapes {
            let about = !shape.on.is_empty() || self.holds(&shape.name);
            match blocks.last_mut() {
                Some(last) if together && about => *last += &format!("\n{}", shape.text()),
                _ => blocks.push(shape.text()),
            }
            together = about;
        }
        blocks.join("\n\n") + "\n"
    }

    /// The names to ask the library for, and those that are called on something.
    pub(super) fn functions(&self) -> (Vec<String>, BTreeSet<String>) {
        let names = self.shapes.iter().filter(|shape| shape.on.is_empty()).map(|shape| shape.name.clone()).chain(self.asked());
        (names.collect::<BTreeSet<_>>().into_iter().collect(), self.shapes.iter().filter(|shape| !shape.on.is_empty()).map(|shape| shape.name.clone()).collect())
    }

    /// The types to ask the library for. One of Java has the class that it stands for
    /// after its name, or the library that it is from.
    pub(super) fn asked(&self) -> Vec<String> {
        let is_java = self.head.starts_with("typings for java ");
        let ask = |line: &String| {
            let name = line.split([' ', '<', '{', '=', ':']).nth(1).unwrap_or_default();
            let quoted: Vec<&str> = line.lines().next().unwrap_or_default().split('"').skip(1).step_by(2).collect();
            match (is_java, line.split(' ').nth(2), &quoted[..]) {
                (true, Some("from"), [from]) => format!("{name}@{from}"),
                (true, _, [.., whole]) => format!("{name}={whole}"),
                _ => name.to_string(),
            }
        };
        self.held.iter().chain(self.records.iter().filter(|_| is_java)).map(ask).collect()
    }

    pub(super) fn holds(&self, name: &str) -> bool {
        self.held.iter().any(|held| held.split(' ').nth(1) == Some(name))
    }

    pub(super) fn has_type(&self, name: &str) -> bool {
        self.holds(name) || self.records.iter().any(|record| record.split([' ', '<', '{', '=', ':']).nth(1) == Some(name)) || self.imports.iter().any(|import| words_in(import).any(|word| word == name))
    }

    /// The types that the file has, by their names.
    pub(super) fn types(&self) -> Vec<String> {
        self.held.iter().chain(&self.records).filter_map(|of| of.split([' ', '<', '{', '=', ':']).nth(1)).map(str::to_string).collect()
    }

    /// Adds the types that its lines name, and those that these name in turn.
    pub(super) fn add_types(&mut self, offer: &Offer, more: &[String]) {
        let mut names: Vec<String> = more.to_vec();
        for shape in &self.shapes {
            names.extend(shape.params.iter().map(|param| &param.kind).chain([&shape.gives]).flat_map(|kind| words_in(kind)).map(str::to_string));
        }
        let mut at = 0;
        while at < names.len() {
            let name = names[at].clone();
            at += 1;
            let Some((_, fields)) = offer.types.iter().find(|(known, _)| *known == name).filter(|_| !self.has_type(&name)) else { continue };
            match fields {
                Body::Held => self.held.push(offer.text(&name, fields)),
                of => {
                    self.records.push(offer.text(&name, of));
                    names.extend(of.fields().into_iter().flat_map(|(_, kind)| words_in(kind)).map(str::to_string));
                }
            }
        }
    }
}

pub(super) fn words_in(kind: &str) -> impl Iterator<Item = &str> {
    kind.split(|letter: char| !letter.is_alphanumeric() && letter != '_').filter(|word| !word.is_empty())
}

impl Line {
    pub(super) fn of(files: &Files, shape: &Shape) -> Line {
        let params = shape.params.iter().enumerate().map(|(at, param)| {
            let how = if at >= shape.options { How::Option } else if param.each { How::Each } else { How::Needed };
            let choices: Vec<String> = param.choices.iter().map(|choice| crate::compiler::ast::problem::quote(choice)).collect();
            let kind = if choices.is_empty() { squeezed(&files.written(param.kind.span)) } else { choices.join(" or ") };
            let whole = if param.out || param.fixed.is_some() || param.given.is_some() { squeezed(&files.written(param.span)) } else { String::new() };
            LineParam { name: param.name.text.clone(), theirs: param.theirs.clone().unwrap_or_default(), how, kind, whole }
        });
        Line {
            on: shape.on.as_ref().map_or(String::new(), |on| on.text.clone()),
            of: shape.of,
            name: shape.name.text.clone(),
            theirs: shape.theirs.clone().unwrap_or_default(),
            generics: shape.generics.iter().map(|name| name.text.clone()).collect(),
            params: params.collect(),
            gives: shape.result.as_ref().map_or(String::new(), |result| squeezed(&files.written(result.span))),
            after: shape.after.map_or(String::new(), |span| squeezed(&files.written(span))),
            mark: shape.mark_span.map_or(String::new(), |span| squeezed(&files.written(span))),
        }
    }

    pub(super) fn text(&self) -> String {
        let on = if self.on.is_empty() { String::new() } else { format!("{}.{}", self.on, if self.of { "." } else { "" }) };
        let named = |theirs: &str| if theirs.is_empty() { String::new() } else { format!(" \"{theirs}\"") };
        let param = |param: &LineParam| if param.whole.is_empty() { format!("{}{}{}: {}", if param.how == How::Each { "each " } else { "" }, param.name, named(&param.theirs), param.kind) } else { param.whole.clone() };
        let mut params: Vec<String> = self.params.iter().filter(|it| it.how != How::Option).map(param).collect();
        let options: Vec<String> = self.params.iter().filter(|it| it.how == How::Option).map(param).collect();
        let named_here = |name: &&String| self.params.iter().map(|param| &param.kind).chain([&self.gives]).any(|kind| words_in(kind).any(|word| word == *name));
        let generics: Vec<&str> = self.generics.iter().filter(named_here).map(String::as_str).collect();
        let generics = if generics.is_empty() { String::new() } else { format!("<{}>", generics.join(", ")) };
        let head = format!("fn {on}{}{generics}{}", self.name, named(&self.theirs));
        let tail = if self.gives.is_empty() { String::new() } else { format!(" -> {}", self.gives) } + &(if self.after.is_empty() { String::new() } else { format!(" {}", self.after) });
        let mark = if self.mark.is_empty() { String::new() } else { format!("\n  {}", self.mark) };
        let mut flat = params.clone();
        flat.extend((!options.is_empty()).then(|| format!("options {{ {} }}", options.join(", "))));
        let flat = format!("{head}({}){tail}", flat.join(", "));
        if flat.chars().count() <= 100 {
            return flat + &mark;
        }
        params.extend((!options.is_empty()).then(|| format!("options {{\n    {}\n  }}", options.join(",\n    "))));
        format!("{head}(\n  {}\n){tail}{mark}", params.join(",\n  "))
    }
}

// ---- What the program uses ----

/// A call of a function by its name: how many inputs stand without a name, and the others' names.
#[derive(Debug, Clone)]
pub(super) struct Call {
    /// Whether it is called on something.
    pub(super) on: bool,
    pub(super) name: String,
    pub(super) named: Vec<String>,
    /// How many inputs stand without one.
    pub(super) placed: usize,
    pub(super) span: Span,
    /// The type of a library that this makes one of, as `Client(...)` does.
    pub(super) makes: Option<String>,
}

pub(super) fn calls_in(text: &str, file: usize, start: usize, end: usize, calls: &mut Vec<Call>) {
    let Ok(tokens) = lex(text, file, start, end) else { return };
    for (at, token) in tokens.iter().enumerate() {
        if let Kind::Text(pieces) = &token.kind {
            for piece in pieces {
                if let Piece::Insert(span) = piece {
                    calls_in(text, file, span.start as usize, span.end as usize, calls);
                }
            }
        }
        let Kind::Name(name) = &token.kind else { continue };
        let before = at.checked_sub(1).map(|before| &tokens[before].kind);
        if matches!(before, Some(Kind::Name(word)) if word == "fn") || !matches!(tokens.get(at + 1).map(|next| &next.kind), Some(Kind::Sign("("))) {
            continue;
        }
        let mut call = Call { on: matches!(before, Some(Kind::Sign("."))), name: name.clone(), named: vec![], placed: 0, span: token.span, makes: None };
        let mut depth = 0;
        for inside in at + 1..tokens.len() {
            if depth == 1 && matches!(tokens[inside - 1].kind, Kind::Sign("(" | ",")) && !matches!(tokens[inside].kind, Kind::Sign(")")) && !(matches!(tokens[inside].kind, Kind::Name(_)) && matches!(tokens.get(inside + 1).map(|next| &next.kind), Some(Kind::Sign(":")))) {
                call.placed += 1;
            }
            match &tokens[inside].kind {
                Kind::Sign("(" | "[" | "{") => depth += 1,
                Kind::Sign(")" | "]" | "}") => depth -= 1,
                Kind::Name(name) if depth == 1 && matches!(tokens[inside - 1].kind, Kind::Sign("(" | ",")) && matches!(tokens.get(inside + 1).map(|next| &next.kind), Some(Kind::Sign(":"))) => call.named.push(name.clone()),
                _ => {}
            }
            if depth == 0 {
                break;
            }
        }
        calls.push(call);
    }
}
