//! Drafts what the typings of a C library lack, and compares them with its header.

use super::*;

/// A line for the typings, and what in it the header does not say.
#[derive(Default)]
pub(super) struct Draft {
    line: String,
    /// The same with another answer to the first question, and what each means.
    other: Option<(String, String, String)>,
    open: Vec<String>,
    /// Which input is a function that the library may keep.
    keeps: Option<String>,
    /// The types it names, as C does.
    types: BTreeSet<(String, bool)>,
}

pub(super) struct Drafter<'t> {
    typings: &'t Typings,
    header: &'t Header,
}

impl Drafter<'_> {
    /// The Lidra type of what is no pointer to fill in.
    fn simple(&self, kind: &Kind, draft: &mut Draft) -> Option<String> {
        Some(match kind {
            Kind::Number(name) => name.to_string(),
            Kind::Bool => "Bool".into(),
            Kind::Text => "Text".into(),
            Kind::Handle(name) | Kind::Record(name) => {
                draft.types.insert((name.clone(), matches!(kind, Kind::Record(_))));
                type_name(self.typings, name)
            }
            _ => return None,
        })
    }

    /// The type of a function that C is given, or what keeps it from having one, and
    /// whether C hands it something of the program's own.
    // @spec CLIB-030
    fn given(&self, c: &str, draft: &mut Draft) -> Result<(String, bool), String> {
        let (gives, inputs) = self.header.given(c).ok_or("that takes any number of inputs, or gives another one")?;
        let kinds: Vec<Kind> = inputs.iter().map(|input| self.header.kind(input)).collect();
        if !kinds.is_empty() && kinds.iter().all(|kind| matches!(kind, Kind::Bytes(_))) {
            return Err("that only gets pointers of the library's".into());
        }
        let mut names: Vec<String> = Vec::new();
        let mut own = |name: &str| {
            let count = names.iter().filter(|known| *known == name).count();
            names.push(name.into());
            if count == 0 { name.to_string() } else { format!("{name}_{}", count + 1) }
        };
        let (mut parts, mut at, mut has_data) = (Vec::new(), 0, false);
        while at < kinds.len() {
            let counts = matches!(kinds.get(at + 1), Some(Kind::Number(of)) if !of.starts_with("Float"));
            let to = if let Kind::Pointer(to, _) = &kinds[at] { to } else { &kinds[at] };
            match &kinds[at] {
                Kind::Bytes(true) if counts => {
                    let name = own("bytes");
                    parts.push((name.clone(), ": Bytes".into()));
                    parts.push((own("size"), format!(" = {name}.count")));
                    at += 1;
                }
                Kind::Bytes(_) => {
                    parts.push((own("data"), " = None".into()));
                    has_data = true;
                }
                Kind::Text => parts.push((own("text"), ": Option<Text>".to_string())),
                kind => match self.simple(to, draft) {
                    Some(of) if matches!(to, Kind::Handle(_) | Kind::Record(_)) && !matches!(kind, Kind::Pointer(..) if matches!(to, Kind::Handle(_))) => parts.push((own(&snake(&of, 0)), format!(": {of}"))),
                    Some(of) if !matches!(kind, Kind::Pointer(..)) => parts.push((own("n"), format!(": {of}"))),
                    _ => {
                        return Err(match kind {
                            Kind::Other(why) if !why.is_empty() => format!("that takes {why}"),
                            Kind::Function => "that takes a function".into(),
                            _ => "that takes a pointer that the header says too little about".into(),
                        });
                    }
                },
            }
            at += 1;
        }
        // The only one that the program gets needs no name.
        let is_fixed = |after: &str| after.starts_with(" =");
        let alone = parts.iter().filter(|(_, after)| !is_fixed(after)).count() == 1 && !parts.iter().any(|(_, after)| after == ": Bytes");
        let parts: Vec<String> = parts.iter().map(|(name, after)| after.strip_prefix(": ").filter(|_| alone).map_or(format!("{name}{after}"), str::to_string)).collect();
        let result = match self.header.kind(&gives) {
            Kind::Nothing => String::new(),
            Kind::Number(of) => format!(" -> {of}"),
            Kind::Bool => " -> Bool".into(),
            _ => return Err(format!("that gives {}", a(&gives))),
        };
        Ok((format!("fn({}){result}", parts.join(", ")), has_data))
    }

    /// The line for a function, or why it cannot have one.
    // @spec CLIB-002, CLIB-004, CLIB-006, CLIB-010
    fn function(&self, name: &str, function: &Function) -> Result<Draft, String> {
        let cannot = |why: String| Err(format!("{} {why}, so it cannot be called directly", function.name));
        if function.open {
            return cannot("takes any number of inputs".into());
        }
        let kinds: Vec<Kind> = function.inputs.iter().map(|input| self.header.kind(&input.c)).collect();
        let mut draft = Draft::default();
        let mut parts = Vec::new();
        let mut filled = Vec::new();
        let mut at = 0;
        let is_number = |at: usize| matches!(kinds.get(at), Some(Kind::Number(of)) if !of.starts_with("Float"));
        let mut out = false;
        // Which pointer a number is about, where its name says so: `src` for `src_size`.
        let names: Vec<String> = function.inputs.iter().enumerate().map(|(at, input)| snake(&input.name, at)).collect();
        let owner = |number: usize| {
            let is_pointer = |at: &usize| matches!(kinds[*at], Kind::Text | Kind::Chars | Kind::Bytes(_));
            (0..kinds.len()).filter(is_pointer).find(|at| is_number(number) && names[number].starts_with(&format!("{}_", names[*at])))
        };
        let mut has_data = false;
        while at < kinds.len() {
            let input = names[at].clone();
            // What C only hands back to the function is of no use to the program.
            let is_data = matches!(kinds[at], Kind::Bytes(_)) && self.header.is_void(&function.inputs[at].c);
            if is_data && has_data {
                parts.push(format!("{input} = None"));
                at += 1;
                continue;
            }
            let owned = (0..kinds.len()).any(|number| owner(number) == Some(at) && number != at + 1);
            if let Some(of) = owner(at) {
                let given = matches!(kinds[of], Kind::Text | Kind::Bytes(true));
                parts.push(if given { format!("{input} = {}.count", names[of]) } else { format!("{input} = room") });
                at += 1;
                continue;
            }
            if owned {
                let given = matches!(kinds[at], Kind::Text | Kind::Bytes(true));
                if given || !out {
                    let (open, how) = if given { (&mut draft.open, "how long") } else { (&mut filled, "whether") };
                    open.push(if given { format!("{how} {input} is") } else { format!("{how} {input} is filled in") });
                    parts.push(format!("{}{input}: Bytes", if given { "" } else { "out " }));
                    out |= !given;
                    at += 1;
                    continue;
                }
            }
            let next = function.inputs.get(at + 1).map(|next| snake(&next.name, at + 1)).unwrap_or_default();
            match &kinds[at] {
                Kind::Function => match self.given(&function.inputs[at].c, &mut draft) {
                    Ok((of, data)) => {
                        draft.open.push(format!("whether it keeps {input}"));
                        draft.keeps = Some(input.clone());
                        has_data |= data;
                        parts.push(format!("{input}: {of}"));
                    }
                    Err(why) => return cannot(format!("has to be given a function {why}")),
                },
                Kind::Other(why) => return cannot(format!("takes {}", if why.is_empty() { "a struct that the header does not show" } else { why })),
                Kind::Bytes(true) => {
                    parts.push(format!("{input}: Bytes"));
                    if is_number(at + 1) {
                        draft.open.push(format!("how long {input} is"));
                        parts.push(format!("{next} = {input}.count"));
                        at += 1;
                    }
                }
                Kind::Chars | Kind::Bytes(false) => {
                    let of = if kinds[at] == Kind::Chars { "Text" } else { "Bytes" };
                    filled.push(format!("whether {input} is filled in"));
                    if (is_number(at + 1) || matches!(kinds.get(at + 1), Some(Kind::Pointer(..)))) && !out {
                        out = true;
                        parts.push(format!("out {input}: {of}"));
                        parts.push(format!("{next} = room"));
                        at += 1;
                    } else {
                        parts.push(format!("{input}: {of}"));
                    }
                }
                Kind::Pointer(to, constant) => match (&**to, constant) {
                    (Kind::Record(_), true) => {
                        let of = self.simple(to, &mut draft).unwrap_or_default();
                        parts.push(format!("{input}: {of}"));
                    }
                    (_, true) => return cannot("takes a list of numbers or pointers".into()),
                    _ => {
                        filled.push(format!("whether {input} is filled in"));
                        let of = if matches!(**to, Kind::Chars) { Some("Text".into()) } else { self.simple(to, &mut draft) };
                        let Some(of) = of else { return cannot("takes a pointer that the header says too little about".into()) };
                        parts.push(if out { format!("{input} = None") } else { format!("out {input}: {of}") });
                        out = true;
                    }
                },
                kind => {
                    let of = self.simple(kind, &mut draft).unwrap_or_default();
                    parts.push(format!("{input}: {of}"));
                }
            }
            at += 1;
        }
        let head = format!("fn {name}({})", parts.join(", "));
        // Something that stays in the library may be what keeps a function.
        let keeper = (0..kinds.len()).find(|at| matches!(kinds[*at], Kind::Handle(_)));
        draft.keeps = draft.keeps.take().map(|input| match keeper {
            Some(at) => format!("or, if it keeps {input} after the call: add kept by {} after {input}'s type, until it is freed, or kept by library", names[at]),
            None => format!("or, if it keeps {input} after the call: add kept by library after {input}'s type"),
        });
        let gives = self.header.kind(&function.gives);
        draft.line = head.clone();
        match &gives {
            Kind::Nothing => {}
            Kind::Number(of) if self.header.is_int(&function.gives) => {
                draft.open.push(format!("what {}'s results mean", function.name));
                let fails = format!("{head} fails unless 0");
                if out {
                    draft.line = fails;
                } else {
                    draft.line = format!("{head} -> {of}");
                    draft.other = Some(("if every result is good".into(), fails, "or, if others than 0 are errors".into()));
                }
            }
            Kind::Text => draft.line += " -> Option<Text>",
            Kind::Chars => {
                draft.open.push(format!("who frees {}'s result", function.name));
                draft.line = format!("{head} -> Text freed by free");
                draft.other = Some(("if the program does".into(), format!("{head} -> Text freed by nobody"), "or, if the library keeps it".into()));
            }
            Kind::Pointer(to, _) if matches!(**to, Kind::Record(_)) => {
                let of = self.simple(to, &mut draft).unwrap_or_default();
                draft.line += &format!(" -> Option<{of}>");
            }
            Kind::Bytes(_) | Kind::Pointer(..) => return cannot("gives a pointer that the header says too little about".into()),
            Kind::Function => return cannot("gives a function".into()),
            Kind::Other(why) => return cannot(format!("gives {}", if why.is_empty() { "a struct that the header does not show" } else { why })),
            // One result is enough for a call.
            _ if out => {}
            kind => {
                let of = self.simple(kind, &mut draft).unwrap_or_default();
                draft.line += &format!(" -> {of}");
            }
        }
        draft.open.extend(filled);
        Ok(draft)
    }

    /// The lines for a type and those that it names, and the question of who frees it.
    fn of_type(&self, c: &str, is_record: bool, done: &mut BTreeSet<String>) -> (String, Option<(String, String)>) {
        let name = type_name(self.typings, c);
        let known = self.typings.held.iter().any(|held| held.name.text == name) || self.typings.crossing(&TypeRef { span: Span::default(), kind: crate::compiler::ast::tree::TypeRefKind::Named { name: name.clone(), inside: vec![] } }).is_ok();
        if known || !done.insert(name.clone()) {
            return (String::new(), None);
        }
        if !is_record {
            return (String::new(), Some((name.clone(), format!("type {name} freed by {}", self.frees(c)))));
        }
        let mut draft = Draft::default();
        let fields: String = self.header.fields(c).iter().enumerate().map(|(at, field)| {
            let kind = self.header.kind(&field.c);
            let of = self.simple(&kind, &mut draft).unwrap_or_default();
            format!("  {}: {}\n", snake(&field.name, at), if kind == Kind::Text { "Option<Text>".into() } else { of })
        }).collect();
        let mut text = format!("\ntype {name} {{\n{fields}}}\n");
        for (inner, is_record) in &draft.types {
            text += &self.of_type(inner, *is_record, done).0;
        }
        (text, None)
    }

    /// What looks like the function that frees a type.
    fn frees(&self, c: &str) -> &str {
        let ends = ["free", "close", "destroy", "finalize", "delete", "release", "end", "unref"];
        let takes = |function: &&Function| function.inputs.len() == 1 && self.header.kind(&function.inputs[0].c) == Kind::Handle(c.into());
        let own: Vec<&Function> = self.header.functions.iter().filter(takes).collect();
        ends.iter().find_map(|end| own.iter().find(|function| plain(&function.name).contains(end))).map_or("nobody", |function| &function.name)
    }
}

/// What the typings lack, as text to add to them, or what is wrong with the wish for it.
// @spec IMP-004, CLIB-001
pub fn wanted(library: &Library, found: &Found, typings: &Typings, names: &[(String, Span)]) -> Result<String, Vec<Problem>> {
    let drafter = Drafter { typings, header: &found.header };
    let file = packages::typings_file(&library.language, &library.name);
    let mut problems = Vec::new();
    let (mut types, mut shapes) = (String::new(), String::new());
    let mut done = BTreeSet::new();
    for (name, span) in names {
        let mut needs = BTreeSet::new();
        if let Some(function) = found.header.function(name) {
            match drafter.function(name, function) {
                Err(why) => {
                    let given = why.contains("given a function");
                    let problem = Problem::new(*span, why).note(format!("in C: {}", function.written())).note("try: a small C file beside the program with a function that calls it");
                    problems.push(if given { problem.note(format!("or, where it can do without: its line in {file} with = None for that input")) } else { problem });
                }
                Ok(draft) => {
                    if !draft.open.is_empty() {
                        problems.push(question(library, &draft, function, *span, &file));
                    }
                    shapes += &format!("\n{}\n", draft.line);
                    needs = draft.types;
                }
            }
        } else if let Some((c, is_record)) = found.header.type_like(|known| plain(known) == plain(name)) {
            needs.insert((c, is_record));
        } else if found.header.macros.contains(name) {
            problems.push(Problem::new(*span, format!("{name} is a macro that takes inputs, so it cannot be called directly")).note("try: a small C file beside the program with a function that uses it"));
        } else {
            problems.push(Problem::new(*span, lacks(library, &found.header, name)));
        }
        for (c, is_record) in needs {
            let (text, asks) = drafter.of_type(&c, is_record, &mut done);
            types += &text;
            if let Some((name, line)) = asks {
                let mut problem = Problem::new(*span, format!("{} leaves open what frees {}", library.name, a(&name))).note(format!("try in {file}: {line}"));
                if !line.ends_with(" nobody") {
                    problem = problem.note(format!("or, if nothing does: type {name} freed by nobody"));
                }
                problems.push(problem);
            }
        }
    }
    if problems.is_empty() { Ok(types + &shapes) } else { Err(problems) }
}

pub(super) fn lacks(library: &Library, header: &Header, name: &str) -> String {
    let close = closest(name, header.functions.iter().filter(|function| function.own).map(|function| function.name.as_str()));
    format!("{} has no {name}{}", library.name, close.map_or(String::new(), |close| format!(". Did you mean {close}?")))
}

pub(super) fn question(library: &Library, draft: &Draft, function: &Function, span: Span, file: &str) -> Problem {
    let open = match &draft.open[..] {
        [all @ .., last] if !all.is_empty() => format!("{}, and {last}", all.join(", ")),
        all => all.concat(),
    };
    let problem = Problem::new(span, format!("{} leaves open {open}", library.name)).note(format!("in C: {}", function.written()));
    let problem = match &draft.other {
        Some((when, other, or)) => problem.note(format!("try in {file}, {when}: {}", draft.line)).note(format!("{or}: {other}")),
        None => problem.note(format!("try in {file}: {}", draft.line)),
    };
    // @spec CLIB-033
    draft.keeps.iter().fold(problem, |problem, keeps| problem.note(keeps))
}

/// What a library offers, for `lidra guide`.
// @spec IMP-008
pub fn guide(library: &Library, found: &Found, typings: &Typings, name: Option<&str>) -> Result<String, String> {
    let drafter = Drafter { typings, header: &found.header };
    let functions: Vec<&Function> = match name {
        Some(name) => vec![found.header.function(name).ok_or_else(|| lacks(library, &found.header, name))?],
        None => found.header.functions.iter().filter(|function| function.own).collect(),
    };
    let mut says = String::new();
    for function in functions {
        says += &match drafter.function(&snake(&function.name, 0), function) {
            Ok(draft) if draft.open.is_empty() => format!("{}\n", draft.line),
            Ok(draft) => format!("{}\n  the header leaves open {}\n", draft.line, draft.open.join(", ")),
            Err(why) => format!("{}\n  {why}\n", function.written()),
        };
    }
    Ok(says)
}

// ---- Holding shapes to the header ----

pub(super) fn fits(of: &Crossing, maybe: bool, kind: &Kind) -> bool {
    match (of, kind) {
        (Crossing::Plain("Bool"), Kind::Bool) => true,
        (Crossing::Plain(name), Kind::Number(number)) => name.starts_with("Float") == number.starts_with("Float") && (*name != "Bool" || !number.starts_with("Float")),
        (Crossing::Text | Crossing::Bytes, Kind::Text | Kind::Chars | Kind::Bytes(_)) => true,
        (Crossing::Held(..), Kind::Bytes(_)) => true,
        (Crossing::Held(held, _), Kind::Handle(name)) => plain(&held.name.text) == plain(name),
        (Crossing::Held(held, _), Kind::Pointer(to, _)) => matches!(&**to, Kind::Record(name) if plain(&held.name.text) == plain(name)),
        (Crossing::Record(name, _), Kind::Record(known)) => !maybe && plain(name) == plain(known),
        (Crossing::Record(name, _), Kind::Pointer(to, _)) => matches!(&**to, Kind::Record(known) if plain(name) == plain(known)),
        _ => false,
    }
}

/// Whether the call says how much room there is for what is filled in.
pub(super) fn has_room(shape: &Shape) -> bool {
    shape.params.iter().any(|param| param.fixed == Some(Fixed::Room))
}

/// What is wrong with the shapes of a typings file, going by the header.
// @spec CLIB-002, CLIB-004, CLIB-006, CLIB-022
pub fn differs(library: &Library, found: &Found, files: &Files, typings: &Typings) -> Vec<Problem> {
    let header = &found.header;
    let file = packages::typings_file(&library.language, &library.name);
    let mut problems = Vec::new();
    let drafter = Drafter { typings, header };
    for held in &typings.held {
        match held.freed.as_deref() {
            None => {
                let c = header.type_like(|known| plain(known) == plain(&held.name.text)).map_or(String::new(), |(c, _)| c);
                problems.push(Problem::new(held.name.span, format!("{} leaves open what frees {}", library.name, a(&held.name.text))).note(format!("try in {file}: type {} freed by {}", held.name.text, drafter.frees(&c))));
            }
            Some("nobody" | "free") => {}
            Some(by) if header.function(by).is_none() => problems.push(Problem::new(held.name.span, lacks(library, header, by))),
            Some(_) => {}
        }
    }
    for item in &typings.types {
        let crate::compiler::ast::tree::ItemKind::Type(crate::compiler::ast::tree::TypeDef { name, kind: crate::compiler::ast::tree::TypeDefKind::Record(fields), .. }) = &item.kind else { continue };
        let Some((c, true)) = header.type_like(|known| plain(known) == plain(&name.text)) else {
            problems.push(Problem::new(name.span, format!("{} has no struct {} whose fields can all cross", library.name, name.text)));
            continue;
        };
        let theirs = header.fields(&c);
        for field in fields {
            let Some(of) = &field.kind else { continue };
            match (theirs.iter().find(|known| is_named(&field.name.text, &known.name)), typings.crossing(of)) {
                (_, Err(problem)) => problems.push(problem),
                (None, _) => problems.push(Problem::new(field.name.span, format!("{c} has no {} in C", field.name.text))),
                (Some(known), Ok((crossing, maybe))) if !fits(&crossing, maybe, &header.kind(&known.c)) => problems.push(Problem::new(field.name.span, format!("{} is {} in C, not {}", field.name.text, a(&known.c), a(&files.written(of.span))))),
                _ => {}
            }
        }
        if let Some(missing) = theirs.iter().find(|known| !fields.iter().any(|field| is_named(&field.name.text, &known.name))) {
            problems.push(Problem::new(name.span, format!("{} also has {} in C", name.text, missing.name)));
        }
    }
    for shape in &typings.shapes {
        if let Some(problem) = shape_differs(library, found, files, typings, shape, &drafter, &file) {
            problems.push(problem);
        }
    }
    problems
}

pub(super) fn shape_differs(library: &Library, found: &Found, files: &Files, typings: &Typings, shape: &Shape, drafter: &Drafter, file: &str) -> Option<Problem> {
    let header = &found.header;
    let name = shape.theirs.as_ref().unwrap_or(&shape.name.text);
    let Some(function) = header.function(name) else { return Some(Problem::new(shape.span, lacks(library, header, name))) };
    let wrong = |what: String| Some(Problem::new(shape.span, what).note(format!("in C: {}", function.written())));
    if function.open {
        return wrong(format!("{name} takes any number of inputs, so it cannot be called directly"));
    }
    let own = usize::from(shape.on.is_some());
    let (theirs, ours) = (function.inputs.len(), shape.params.len() + own);
    if theirs != ours {
        return wrong(format!("{name} takes {theirs} input{} in C, and this line has {ours}", if theirs == 1 { "" } else { "s" }));
    }
    for (param, input) in shape.params.iter().zip(&function.inputs[own..]) {
        let kind = header.kind(&input.c);
        let ours = &param.name.text;
        match &param.fixed {
            Some(Fixed::Room) if !matches!(&kind, Kind::Number(_)) && !matches!(&kind, Kind::Pointer(to, _) if matches!(**to, Kind::Number(_))) => return wrong(format!("{ours} is {} in C, so it cannot say how much room there is", a(&input.c))),
            Some(_) => continue,
            None => {}
        }
        // @spec CLIB-030
        if let (Some(given), TypeRefKind::Function(function)) = (&param.given, &param.kind.kind) {
            let Some((gives, inputs)) = Some(&kind).filter(|kind| **kind == Kind::Function).and_then(|_| header.given(&input.c)) else {
                return wrong(format!("{ours} is {} in C, not {}", a(&input.c), a(&files.written(param.kind.span))));
            };
            if inputs.len() != given.inputs.len() {
                return wrong(format!("{ours} takes {} input{} in C, and this line gives it {}", inputs.len(), if inputs.len() == 1 { "" } else { "s" }, given.inputs.len()));
            }
            for (at, (own, c)) in given.inputs.iter().zip(&inputs).enumerate().filter(|(_, (own, _))| own.fixed.is_none()) {
                if !typings.crossing(&own.kind).is_ok_and(|(crossing, maybe)| fits(&crossing, maybe, &header.kind(c))) {
                    return wrong(format!("{ours}'s input {} is {} in C, not {}", at + 1, a(c), a(&files.written(own.kind.span))));
                }
            }
            let kind = header.kind(&gives);
            if function.result.as_ref().map_or(kind != Kind::Nothing, |result| !typings.crossing(result).is_ok_and(|(crossing, maybe)| fits(&crossing, maybe, &kind))) {
                return wrong(format!("{ours} gives {} in C, not {}", if kind == Kind::Nothing { "nothing".into() } else { a(&gives) }, function.result.as_ref().map_or("nothing".into(), |result| a(&files.written(result.span)))));
            }
            continue;
        }
        let (crossing, maybe) = match typings.crossing(&param.kind) {
            Ok(found) => found,
            Err(problem) => return Some(problem),
        };
        let written = if param.choices.is_empty() { files.written(param.kind.span) } else { "Text".into() };
        let good = match (&kind, param.out) {
            (_, false) => fits(&crossing, maybe, &kind),
            (Kind::Chars | Kind::Bytes(false), true) if matches!(crossing, Crossing::Text | Crossing::Bytes) => {
                if !has_room(shape) {
                    return wrong(format!("{ours} is filled in, so another input has to say how much room there is, with = room"));
                }
                !maybe
            }
            (Kind::Pointer(to, false), true) => match crossing {
                Crossing::Record(..) => !maybe && fits(&crossing, false, to),
                _ => fits(&crossing, maybe, to),
            },
            _ => false,
        };
        if !good {
            return wrong(if param.out { format!("{ours} is {} in C, which cannot be filled in with {}", a(&input.c), a(&written)) } else { format!("{ours} is {} in C, not {}", a(&input.c), a(&written)) });
        }
        if param.out && !has_room(shape) && matches!(kind, Kind::Pointer(to, _) if *to == Kind::Chars) && param.freed.is_none() {
            return wrong(format!("{} leaves open who frees {ours}: write freed by free, or freed by nobody, after its type", library.name));
        }
    }
    let gives = header.kind(&function.gives);
    if let Some(result) = &shape.result {
        let (crossing, maybe) = match typings.crossing(result) {
            Ok(found) => found,
            Err(problem) => return Some(problem),
        };
        if !fits(&crossing, maybe, &gives) || matches!(crossing, Crossing::Bytes) {
            return wrong(format!("{name} gives {} in C, not {}", if gives == Kind::Nothing { "nothing".into() } else { a(&function.gives) }, a(&files.written(result.span))));
        }
        if gives == Kind::Chars && shape.freed.is_none() {
            return drafter.function(name, function).ok().map(|draft| question(library, &Draft { open: vec![format!("who frees {name}'s result")], keeps: None, ..draft }, function, shape.span, file));
        }
    } else if shape.fails.is_none() && header.is_int(&function.gives) {
        return match drafter.function(&shape.name.text, function) {
            Ok(draft) => Some(question(library, &Draft { open: vec![format!("what {name}'s results mean")], keeps: None, ..draft }, function, shape.span, file)),
            Err(_) => wrong(format!("{} leaves open what {name}'s results mean", library.name)),
        };
    }
    if let Some(Fails { says: Some((says, given)), .. }) = &shape.fails {
        if header.function(says).is_none() {
            return wrong(lacks(library, header, says));
        }
        if let Some(input) = given.iter().find(|input| !shape.params.iter().any(|param| param.name.text == **input)) {
            return wrong(format!("{input} is no input of {name}"));
        }
    }
    None
}
