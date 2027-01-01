//! The functions of a library that a bridge of Lidra's calls: what they are given goes
//! into a message as rows of 8 bytes, and the result comes out of the answer.

use super::*;

/// How a type crosses.
enum Way<'t> {
    /// A number or a Bool.
    Plain(&'t str),
    Text,
    Bytes,
    /// A length of time or a moment, in billionths of a second.
    Time(&'t str),
    Option(&'t TypeRef),
    List(&'t TypeRef),
    Set(&'t TypeRef),
    Map(&'t TypeRef, &'t TypeRef),
    Held(&'t str),
    /// What no type says, or a collection of it, which goes as JSON.
    Any,
    /// A record or a type with cases, which has functions of its own for this.
    Own(&'t str),
    /// What each call of a generic function says anew.
    Open(&'t str),
}

/// The error that every call to a library of this language can fail with.
pub fn error_of(language: &str) -> &'static str {
    match language {
        "rust" => "RustError",
        "go" => "GoError",
        "c" => "CError",
        "python" => "PythonError",
        "java" => "JavaError",
        _ => "JSError",
    }
}

impl Typings {
    fn way<'t>(&'t self, of: &'t TypeRef) -> Read<Way<'t>> {
        let TypeRefKind::Named { name, inside } = &of.kind else { return Err(Problem::new(of.span, "a function stands here only as an input of its own, and takes and gives no other")) };
        if holds_any(of) {
            return Ok(Way::Any);
        }
        Ok(match (name.as_str(), &inside[..]) {
            ("Bool" | "Int" | "Int8" | "Int16" | "Int32" | "UInt8" | "UInt16" | "UInt32" | "UInt64" | "Float" | "Float32", []) => Way::Plain(name),
            ("Text", []) => Way::Text,
            ("Bytes", []) => Way::Bytes,
            ("Duration" | "Time", []) => Way::Time(name),
            ("Option", [of]) => Way::Option(of),
            ("List", [of]) => Way::List(of),
            ("Set", [of]) => Way::Set(of),
            ("Map", [key, value]) => Way::Map(key, value),
            _ if self.held.iter().any(|held| held.name.text == *name) => Way::Held(name),
            _ if self.own_type(name).is_some() => Way::Own(name),
            (_, []) if self.shapes.iter().any(|shape| shape.generics.iter().any(|open| open.text == *name)) => Way::Open(name),
            _ => return Err(Problem::new(of.span, format!("{name} does not cross to this library. A type that does is written in this file"))),
        })
    }

    fn own_type(&self, name: &str) -> Option<&TypeDef> {
        self.types.iter().find_map(|item| match &item.kind {
            ItemKind::Type(def) if def.name.text == *name && matches!(def.kind, TypeDefKind::Record(_) | TypeDefKind::Cases(_)) => Some(def),
            _ => None,
        })
    }

    /// The code that puts a value in the message.
    fn native_put(&self, code: &str, kind: &TypeRef, depth: usize) -> Read<String> {
        let own = format!("c_in{depth}");
        let put = |what: &str| format!("c_put(call: c_call, value: {what})\n");
        Ok(match self.way(kind)? {
            Way::Plain(_) => put(code),
            Way::Text => format!("c_put_text(call: c_call, value: {code})\n"),
            Way::Bytes => format!("c_put_bytes(call: c_call, value: {code})\n"),
            Way::Time(_) => put(&format!("whole({code}.value * 1000000000)")),
            Way::Held(_) => format!("c_put_held(call: c_call, value: {code}.it)\n"),
            Way::Any => format!("c_put_text(call: c_call, value: far_value({code}))\n"),
            Way::Own(name) => format!("c_put_{name}(c_call, value: {code})\n"),
            Way::Open(name) => format!("c_put_open(call: c_call, value: {code}, of: c_of_{name})\n"),
            Way::Option(of) => format!("if {code} is Some({own}) {{\n{}{}}} else {{ c_put(call: c_call, value: 0) }}\n", put("1"), self.native_put(&own, of, depth + 1)?),
            Way::List(of) | Way::Set(of) => format!("{}for {own} in {code} {{\n{}}}\n", put(&format!("{code}.count")), self.native_put(&own, of, depth + 1)?),
            Way::Map(key, value) => format!("{}for {own}, c_of{depth} in {code} {{\n{}{}}}\n", put(&format!("{code}.count")), self.native_put(&own, key, depth + 1)?, self.native_put(&format!("c_of{depth}"), value, depth + 1)?),
        })
    }

    /// Adds the code that takes a value out of the answer, and gives the name it has then.
    fn native_take(&self, kind: &TypeRef, body: &mut String, count: &mut usize) -> Read<String> {
        *count += 1;
        let own = format!("c_{count}");
        let shown = shown(kind);
        let code = match self.way(kind)? {
            Way::Plain(name) => format!("const {own}: {name} = c_take(c_call)\n"),
            Way::Text => format!("const {own} = c_take_text(c_call)\n"),
            Way::Bytes => format!("const {own} = c_take_bytes(c_call)\n"),
            Way::Time(name) => format!("const {own}n: Int = c_take(c_call)\nconst {own} = {name}({own}n / 1000000000)\n"),
            Way::Held(name) => format!("const {own} = {name}(it: c_take_held(call: c_call, freed: 0))\n"),
            Way::Any => format!("const {own} = Any(it: far_made(number: 0, born: -2, freed: c_take_text(c_call)))\n"),
            Way::Own(name) => format!("const {own} = c_take_{name}(c_call)\n"),
            Way::Open(of) => format!("const {own}: {of} = c_take_open(call: c_call, of: c_of_{of})\n"),
            Way::Option(of) => {
                let mut inside = String::new();
                let value = self.native_take(of, &mut inside, count)?;
                format!("const {own}n: Int = c_take(c_call)\nvar {own}: {shown} = None\nif {own}n != 0 {{\n{inside}{own} = Some({value})\n}}\n")
            }
            Way::List(of) | Way::Set(of) => {
                let mut inside = String::new();
                let value = self.native_take(of, &mut inside, count)?;
                let start = if shown.starts_with("Set") { "Set([])" } else { "[]" };
                format!("const {own}n: Int = c_take(c_call)\nvar {own}: {shown} = {start}\nfor _ in 0 until {own}n {{\n{inside}{own} = {own}.add({value})\n}}\n")
            }
            Way::Map(key, value) => {
                let mut inside = String::new();
                let key = self.native_take(key, &mut inside, count)?;
                let value = self.native_take(value, &mut inside, count)?;
                format!("const {own}n: Int = c_take(c_call)\nvar {own}: {shown} = [:]\nfor _ in 0 until {own}n {{\n{inside}{own}[{key}] = {value}\n}}\n")
            }
        };
        *body += &code;
        Ok(own)
    }

    /// Whether a type has values of itself inside, however deep.
    fn reaches(&self, from: &str, to: &str, seen: &mut Vec<String>) -> bool {
        let Some(def) = self.own_type(from) else { return false };
        let fields: Vec<&Param> = match &def.kind {
            TypeDefKind::Record(fields) => fields.iter().collect(),
            TypeDefKind::Cases(cases) => cases.iter().flat_map(|case| &case.fields).collect(),
            _ => vec![],
        };
        fields.into_iter().filter_map(|field| field.kind.as_ref()).flat_map(names_in).any(|name| {
            name == to || !seen.contains(&name) && {
                seen.push(name.clone());
                self.reaches(&name, to, seen)
            }
        })
    }

    /// The functions that put each record and each type with cases in a message, and take
    /// it out of an answer.
    pub(super) fn native_types(&self) -> Read<Vec<Function>> {
        let mut made = Vec::new();
        for item in &self.types {
            let ItemKind::Type(def) = &item.kind else { continue };
            let name = &def.name.text;
            let (mut put, mut take) = (String::new(), String::new());
            match &def.kind {
                TypeDefKind::Record(fields) => {
                    let mut given = Vec::new();
                    let mut count = 0;
                    for field in fields {
                        if let Some(kind) = &field.kind {
                            put += &self.native_put(&format!("value.{}", field.name.text), kind, 0)?;
                            given.push(format!("{}: {}", field.name.text, self.native_take(kind, &mut take, &mut count)?));
                        }
                    }
                    take += &format!("{name}({})\n", given.join(", "));
                }
                TypeDefKind::Cases(cases) => {
                    put += "match value {\n";
                    take += "const c_which: Int = c_take(c_call)\nmatch c_which {\n";
                    for (at, case) in cases.iter().enumerate() {
                        let mut inside = String::new();
                        let (mut names, mut given, mut count) = (Vec::new(), Vec::new(), 0);
                        let mut out = format!("c_put(call: c_call, value: {at})\n");
                        for (place, field) in case.fields.iter().enumerate() {
                            if let Some(kind) = &field.kind {
                                names.push(format!("{}: c_field{place}", field.name.text));
                                out += &self.native_put(&format!("c_field{place}"), kind, 0)?;
                                given.push(format!("{}: {}", field.name.text, self.native_take(kind, &mut inside, &mut count)?));
                            }
                        }
                        let of = |all: &[String]| if all.is_empty() { String::new() } else { format!("({})", all.join(", ")) };
                        put += &format!("{}{} => {{\n{out}}}\n", case.name.text, of(&names));
                        take += &format!("{at} => {{\n{inside}{}{}\n}}\n", case.name.text, of(&given));
                    }
                    put += "}\n";
                    take += "_ => bug \"The library gave a case that Lidra does not know.\"\n}\n";
                }
                _ => return Err(Problem::new(def.name.span, "a type here is a record, one with cases, or one that stays in the library")),
            }
            let (word, ends) = if self.reaches(name, name, &mut vec![]) { ("recursive fn", " ends \"At a value that holds no other.\"") } else { ("fn", "") };
            made.push(function_at(&format!("{word} c_put_{name}(c_call: CCall, value: {name}){ends} {{\n{put}}}"), def.name.span)?);
            made.push(function_at(&format!("{word} c_take_{name}(c_call: CCall) -> {name}{ends} {{\n{take}}}"), def.name.span)?);
        }
        Ok(made)
    }

    /// A shape as a function that puts what it is given in a message, has the library
    /// called, and takes the result out of the answer.
    pub(super) fn native_function(&self, shape: &Shape, library: &Library) -> Read<Function> {
        let span = shape.span;
        let error = error_of(&library.language);
        let name = own_name(shape);
        let own = quote(&library.name);
        let mut place = crate::shared::names::number(&match library.language.as_str() {
            // @spec GO-004
            "go" => crate::shared::names::go_key(&library.name, &name, shape.result.as_ref().is_some_and(|kind| matches!(&kind.kind, TypeRefKind::Named { name, .. } if name == "Option"))),
            _ => name.clone(),
        }).to_string();
        // @spec GO-018, GO-019
        let mut body = String::new();
        for open in &shape.generics {
            let of = &open.text;
            body += &format!("const c_of_{of}: CShut<{of}> = c_shut()\nconst c_place_{of} = c_among(of: c_of_{of}, place: {place})\n");
            place = format!("c_place_{of}");
        }
        body += &format!("const c_call = c_start(library: {}, name: {}, place: {place})\n", quote(&stands_for(library)), quote(&name));
        let mut params = Vec::new();
        let mut told = Vec::new();
        let mut anys = Vec::new();
        let (mut passed, mut errors, mut stands) = (String::new(), Vec::new(), String::new());
        if let (Some(on), false) = (&shape.on, shape.of) {
            body += &self.native_put("self", &named(&on.text, on.span), 0)?;
        }
        for (at, param) in shape.params.iter().enumerate().filter(|(_, param)| !param.out) {
            // @spec GLUE-001, GLUE-007
            if let TypeRefKind::Function(function) = &param.kind.kind {
                let name = &param.name.text;
                body += &format!("const c_run_{name}: fn(CCall) fails FarE{at} = {}\nc_lend(call: c_call, run: c_run_{name})\n", self.native_lent(name, function, at)?);
                passed += &format!("try c_passed(c_run_{name})\n");
                errors.push(Name { text: format!("FarE{at}"), span });
                params.push(Param { shared: false, name: param.name.clone(), kind: Some(given(&param.kind, at, "Sent", &mut anys)), start: None, choices: vec![] });
                if self.mocked {
                    let plain = Library { language: "js".into(), name: library.name.clone() };
                    let holds = function.params.iter().map(|(_, kind)| kind).chain(function.result.as_deref()).any(|kind| self.holds_some(kind));
                    // A mock cannot make up what stays in the library, so it runs no function that takes it.
                    told.push(if holds { "\"0\"".into() } else { format!("far_lend(run: far_{name}, takes: \"{}\", runs: \"js\")", self.takes(function)) });
                    if !holds {
                        stands += &format!("const far_{name}: fn(Text) -> Text fails JSError, FarE{at} = {}\n", self.lent(name, function, name, &plain)?);
                    }
                }
                continue;
            }
            let kind = if param.each { TypeRef { span: param.kind.span, kind: TypeRefKind::Named { name: "List".into(), inside: vec![param.kind.clone()] } } } else { param.kind.clone() };
            body += &self.native_put(&param.name.text, &kind, 0)?;
            let maybe = matches!(self.way(&kind)?, Way::Option(_));
            let empty = if maybe { Some(ExprKind::Name("None".into())) } else { param.each.then(|| ExprKind::List(vec![])) };
            let start = empty.map(|kind| Expr { span: param.name.span, kind });
            params.push(Param { shared: false, name: param.name.clone(), kind: Some(given(&kind, 0, "Sent", &mut anys)), start, choices: vec![] });
            told.push(if self.holds_some(&kind) { "\"0\"".into() } else { format!("{}({})", if maybe { "far_maybe" } else { "far_value" }, param.name.text) });
        }
        body += "if c_send(c_call) == false {\nconst c_name = c_fault_name(c_call)\nconst c_code = c_fault_code(c_call)\nconst c_said = c_fault_said(c_call)\n";
        body += &passed;
        // One that it was given earlier may have failed.
        if self.shapes.iter().any(|shape| shape.params.iter().any(|param| function_in(&param.kind).is_some())) {
            body += &format!("try c_own_{}(\"{error}\")\n", library.language);
        }
        // @spec ERR-042
        for error in &self.errors {
            let fields: Vec<String> = error.fields.iter().map(|field| format!("{field}: c_said")).collect();
            let fields = if fields.is_empty() { String::new() } else { format!("({})", fields.join(", ")) };
            let theirs = quote(&error.theirs);
            body += &format!("if c_name == {theirs} or c_code == {theirs} {{ fail {}{fields} }}\n", error.ours.text);
        }
        body += &format!("fail {error}(library: {own}, name: c_name, code: c_code, said: c_said, trace: \"\")\n}}\n");
        let result = shape.params.iter().find(|param| param.out).map(|param| &param.kind).or(shape.result.as_ref());
        // @spec TEST-052
        if self.mocked {
            let place = quote(&stands_for(library));
            let gives = match result {
                None => "return".to_string(),
                Some(kind) => match self.way(kind)? {
                    Way::Held(name) => format!("return {name}(it: c_made_up())"),
                    Way::Option(of) => match self.way(of)? {
                        Way::Held(name) => format!("return Some({name}(it: c_made_up()))"),
                        _ if self.holds_some(of) => "bug \"A mock cannot make up what this gives.\"".into(),
                        _ => "return c_mocked(c_answer)".into(),
                    },
                    _ if self.holds_some(kind) => "bug \"A mock cannot make up what this gives.\"".into(),
                    _ => "return c_mocked(c_answer)".into(),
                },
            };
            body = format!("if stood_in({place}) {{\n{stands}const c_answer = ask_mock(library: {place}, name: {}, given: [{}])\nif c_answer == \"\" {{ fail {error}(library: {own}, name: \"\", code: \"\", said: stand_fault(), trace: \"\") }}\n{gives}\n}}\n", quote(&name), told.join(", ")) + &body;
        }
        if let Some(result) = result {
            let taken = self.native_take(result, &mut body, &mut 0)?;
            body += &format!("{taken}\n");
        }
        Ok(Function {
            test: false,
            role: Role::Function,
            recursive: None,
            on: shape.on.as_ref().filter(|_| !shape.of).map(|on| (named(&on.text, on.span), false)),
            of: shape.on.as_ref().filter(|_| shape.of).map(|on| (on.text.clone(), false)),
            name: shape.name.clone(),
            generics: shape.generics.iter().map(|name| (name.clone(), if self.is_key(shape, &name.text) { "Equal" } else if self.mocked { "Data" } else { "Sent" })).chain(anys).map(|(name, promise)| Generic { promises: vec![Name { text: promise.into(), span: name.span }], name }).chain(errors.iter().map(|name| Generic { name: name.clone(), promises: vec![] })).collect(),
            params,
            result: result.cloned(),
            fails: std::iter::once(Name { text: error.into(), span }).chain(self.fails()).chain(errors.iter().cloned()).collect(),
            exits: vec![],
            keeps: vec![],
            ends: None,
            untested: None,
            states: vec![],
            actions: vec![],
            body: code_at(&format!("{{\n{body}}}"), span)?,
            native: None,
            brought: None,
        })
    }

    /// A function that runs one of the program's for a library: it takes what that is given
    /// out of a message, and puts the result in it.
    // @spec GLUE-003
    fn native_lent(&self, name: &str, function: &FunctionRef, at: usize) -> Read<String> {
        let mut body = String::new();
        let mut given = Vec::new();
        // The names here differ from those that the call itself has.
        let mut count = 100 * (at + 1);
        for (input, kind) in &function.params {
            let taken = self.native_take(kind, &mut body, &mut count)?;
            given.push(input.as_ref().map_or(taken.clone(), |input| format!("{}: {taken}", input.text)));
        }
        let call = format!("try {name}({})", given.join(", "));
        body += &match &function.result {
            None => format!("{call}\nc_turned(c_call)\n"),
            Some(kind) => format!("const c_out = {call}\nc_turned(c_call)\n{}", self.native_put("c_out", kind, 10 * (at + 1))?),
        };
        Ok(format!("fn(c_asked: CCall) {{\n{}}}", body.replace("(c_call, ", "(c_call: c_asked, ").replace(" c_call", " c_asked").replace("(c_call)", "(c_asked)")))
    }

    /// Whether a type that each call says anew is for the keys of a map.
    fn is_key(&self, shape: &Shape, open: &str) -> bool {
        fn has(kind: &TypeRef, open: &str) -> bool {
            match &kind.kind {
                TypeRefKind::Named { name, inside } => ["Map", "Set"].contains(&name.as_str()) && inside.first().is_some_and(|key| shown(key) == open) || inside.iter().any(|kind| has(kind, open)),
                TypeRefKind::Function(function) => function.params.iter().map(|(_, kind)| kind).chain(function.result.as_deref()).any(|kind| has(kind, open)),
                TypeRefKind::Shared(kind) => has(kind, open),
            }
        }
        shape.params.iter().map(|param| &param.kind).chain(&shape.result).any(|kind| has(kind, open))
    }

    /// Whether a value of this type has something in it that stays in the library.
    fn holds_some(&self, kind: &TypeRef) -> bool {
        names_in(kind).iter().any(|name| self.held.iter().any(|held| held.name.text == *name || self.reaches(name, &held.name.text, &mut vec![])))
    }
}

/// Whether a type is an `Any`, or a collection of them.
fn holds_any(kind: &TypeRef) -> bool {
    match &kind.kind {
        TypeRefKind::Named { name, inside } => name == "Any" || ["List", "Map"].contains(&name.as_str()) && inside.iter().any(holds_any),
        _ => false,
    }
}

fn names_in(kind: &TypeRef) -> Vec<String> {
    match &kind.kind {
        TypeRefKind::Named { name, inside } => std::iter::once(name.clone()).chain(inside.iter().flat_map(names_in)).collect(),
        _ => vec![],
    }
}

fn shown(kind: &TypeRef) -> String {
    match &kind.kind {
        TypeRefKind::Named { name, inside } if inside.is_empty() => name.clone(),
        TypeRefKind::Named { name, inside } => format!("{name}<{}>", inside.iter().map(shown).collect::<Vec<_>>().join(", ")),
        _ => String::new(),
    }
}
