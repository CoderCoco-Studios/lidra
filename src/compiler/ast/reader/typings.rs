//! Reads a typings file: what a library in another language offers, in Lidra's words.
//! Each shape becomes a function that calls the library.

use super::{Read, Reader};
use crate::compiler::ast::lex::{lex, Kind};
use crate::compiler::ast::problem::{quote, Problem};
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::*;

pub mod clang;
mod native;
use clang::{Fails, Fixed, Given};

/// Where a shape comes from.
#[derive(Debug, Clone, PartialEq)]
pub enum Mark {
    /// The library's own types.
    Types,
    Own,
    Guess,
    Ai,
}

/// The line for one function of a library.
#[derive(Debug)]
pub struct Shape {
    pub span: Span,
    /// The type it is called on.
    pub on: Option<Name>,
    /// Whether it belongs to the type itself, as `Version..parse` does, and is not called
    /// on a value of it.
    pub of: bool,
    pub name: Name,
    /// The library's own name, where it is not the usual one.
    pub theirs: Option<String>,
    /// Types that each call says anew, such as `T`.
    pub generics: Vec<Name>,
    pub params: Vec<ShapeParam>,
    /// Where the options start among the parameters.
    pub options: usize,
    pub result: Option<TypeRef>,
    /// Who frees the text that it gives back, in C.
    pub freed: Option<String>,
    /// Which results are errors, in C.
    pub fails: Option<Fails>,
    /// What stands after its result about errors and freeing, as it is written.
    pub after: Option<Span>,
    pub mark: Mark,
    /// The line with the mark, as it is written.
    pub mark_span: Option<Span>,
}

#[derive(Debug)]
pub struct ShapeParam {
    pub span: Span,
    /// Whether C fills it in, so that it is the call's result.
    pub out: bool,
    /// What C is always given for it.
    pub fixed: Option<Fixed>,
    pub freed: Option<String>,
    /// What C gives it and gets back, where it is a function for C. Its type is then
    /// what the program's function has.
    pub given: Option<Given>,
    pub name: Name,
    pub theirs: Option<String>,
    pub kind: TypeRef,
    /// The only texts it takes, where it takes just a few.
    pub choices: Vec<String>,
    /// Whether the library takes the things in the list one by one.
    pub each: bool,
}

/// Something that stays in the library.
#[derive(Debug)]
pub struct Held {
    pub name: Name,
    /// The library's whole name for it, where its own would not do.
    pub theirs: Option<String>,
    /// What to call when nobody holds it any more.
    pub freed: Option<String>,
}

#[derive(Debug, Default)]
pub struct Typings {
    pub library: Option<(Library, Span)>,
    /// The package with the community's types, and its version, where these are from there.
    pub by: Option<String>,
    /// The header of a C library, where its name does not say.
    pub header: Option<String>,
    /// The module of a Python package that these are from.
    pub module: Option<String>,
    pub imports: Vec<Import>,
    pub held: Vec<Held>,
    pub types: Vec<Item>,
    /// The types that belong to another package, with its name.
    pub from: Vec<(String, String)>,
    pub shapes: Vec<Shape>,
    /// The library's errors that an import gives another name.
    pub errors: Vec<Renaming>,
    /// Whether some test has a mock of the library, which each function then asks first.
    pub mocked: bool,
    /// Whether the library runs on the page.
    pub on_page: bool,
    /// Whether the program calls the library with nothing between them, so that nothing
    /// can stop it.
    pub direct: bool,
}

/// One error of a library, the program's for it, and the names of the texts that it holds.
#[derive(Debug, Clone)]
pub struct Renaming {
    pub theirs: String,
    pub ours: Name,
    pub fields: Vec<String>,
}

/// What the C knows the page by, where libraries run as they do in an engine.
pub const PAGE: &str = "browser";

/// Reads a typings file for this library.
// @spec IMP-005, IMP-018
pub fn typings(text: &str, file: usize, wanted: &Library) -> (Typings, Option<Problem>) {
    let mut typings = Typings::default();
    let problem = match lex(text, file, 0, text.len()) {
        Ok(tokens) => Reader { text, file, tokens, at: 0, own: false, view: false, tests: false, straight: false, reasons: vec![], within: None }.typings(&mut typings, wanted).err(),
        Err(problem) => Some(problem),
    };
    (typings, problem)
}

impl Reader<'_> {
    fn typings(&mut self, typings: &mut Typings, wanted: &Library) -> Read<()> {
        let start = self.here();
        let header = |reader: &mut Self| -> Read<Library> {
            reader.need("typings")?;
            reader.need("for")?;
            let language = reader.name_here("a language")?.text;
            let name = reader.words_here("the library's name in quotes")?.plain().unwrap_or_default();
            Ok(Library { language, name })
        };
        let library = header(self).map_err(|_| Problem::new(start, format!("a typings file starts with typings for {} \"{}\"", wanted.language, wanted.name)))?;
        let is_c = library.language == "c";
        let (native, is_java) = (is_native(&library.language), library.language == "java");
        typings.library = Some((library, start.to(self.last())));
        if is_c && self.eat_here("header") {
            typings.header = self.words_here("the header in quotes")?.plain();
        }
        // @spec PY-003
        if typings.library.as_ref().is_some_and(|(library, _)| library.language == "python") {
            typings.module = Some(crate::shared::names::module_of(&wanted.name));
            if self.eat_here("module") {
                typings.module = self.words_here("the module in quotes")?.plain();
                if let (Some((library, _)), Some(module), true) = (&mut typings.library, &typings.module, wanted.name.contains('/')) {
                    library.name = format!("{}/{module}", library.name);
                }
            }
        }
        // @spec TYPING-002
        if self.eat_here("by") {
            typings.by = self.words_here("the package with its types, in quotes")?.plain();
        }
        self.line_end()?;
        while self.is("import") {
            let import = self.import()?;
            if !matches!(import.from, From::Module(_)) {
                return Err(Problem::new(import.span, "a typings file imports only from the program's own modules"));
            }
            typings.imports.push(import);
        }
        while *self.kind() != Kind::End {
            if self.is("fn") {
                let shape = self.shape(is_c, native)?;
                typings.shapes.push(shape);
            } else if self.is("type") {
                // @spec GO-015
                if let (Kind::Name(name), Kind::Name(from), Some(Kind::Text(_))) = (self.ahead(1).clone(), self.ahead(2).clone(), self.tokens.get(self.at + 3).map(|token| &token.kind)) {
                    if (native || is_java) && from == "from" {
                        let start = self.at;
                        self.at += 3;
                        let from = self.words_here("the package's name in quotes")?.plain().unwrap_or_default();
                        self.at = start;
                        self.tokens.drain(start + 2..start + 4);
                        typings.from.push((name, from));
                    }
                }
                let ends = |kind: &Kind| matches!(kind, Kind::Sign("{" | "=" | ":" | "<"));
                if ends(self.ahead(2)) && self.tokens.get(self.at + 2).is_some_and(|token| token.breaks == 0) {
                    let (span, apart) = (self.here(), self.token().breaks > 1);
                    let def = self.type_def()?;
                    typings.types.push(Item { span: span.to(self.last()), apart, export: Some(span), kind: ItemKind::Type(def) });
                } else {
                    self.step();
                    let name = self.name_here("the type's name")?;
                    // @spec JAVA-006
                    let theirs = if is_java { self.their_name()? } else { None };
                    let freed = if self.eat_here("freed") {
                        self.need_here("by")?;
                        Some(self.name_here("the function that frees it")?.text)
                    } else {
                        None
                    };
                    typings.held.push(Held { name, theirs, freed });
                }
            } else {
                return Err(self.expected("fn or type"));
            }
            self.line_end()?;
        }
        Ok(())
    }

    fn shape(&mut self, is_c: bool, native: bool) -> Read<Shape> {
        let start = self.need("fn")?;
        let mut name = self.name_here("the function's name")?;
        let of = !is_c && self.is("..");
        let on = if of && self.eat_here("..") || self.eat_here(".") { Some(std::mem::replace(&mut name, self.name_here("the function's name")?)) } else { None };
        let mut generics = Vec::new();
        if self.eat_here("<") {
            while !self.eat(">") {
                generics.push(self.name("a type's name")?);
                if !self.eat(",") && !self.is(">") {
                    return Err(self.expected("a comma or >"));
                }
            }
        }
        let theirs = self.their_name()?;
        self.need_here("(")?;
        let mut params = Vec::new();
        let mut options = None;
        while !self.eat(")") {
            if self.is("options") && matches!(self.ahead(1), Kind::Sign("{")) {
                self.step();
                self.step();
                options = Some(params.len());
                while !self.eat("}") {
                    params.push(self.shape_param(is_c, native)?);
                    if !self.eat(",") && !self.is("}") {
                        return Err(self.expected("a comma or }"));
                    }
                }
            } else if options.is_some() {
                return Err(self.expected(")"));
            } else {
                params.push(self.shape_param(is_c, native)?);
            }
            if !self.eat(",") && !self.is(")") {
                return Err(self.expected("a comma or )"));
            }
        }
        let result = if self.eat_here("->") { Some(self.type_ref()?) } else { None };
        let ended = self.at;
        let freed = self.freed_by(is_c && result.is_some())?;
        let fails = if is_c { self.shape_fails()? } else { None };
        let span = start.to(self.last());
        let after = (self.at > ended).then(|| self.tokens[ended].span.to(self.last()));
        self.line_end()?;
        // @spec IMP-014, TYPING-032
        let marked = self.here();
        let mark = if self.eat("guess") {
            if is_c || native {
                return Err(Problem::new(marked, format!("a wrong answer about {} can damage memory, so nothing here is a guess", if is_c { "C" } else { "a compiled library" })));
            }
            Mark::Guess
        } else if self.is("own") || self.is("ai") {
            let own = self.is("own");
            self.step();
            let why = self.words_here(if own { "own's reason in quotes" } else { "where the type was found, in quotes" })?;
            if why.is_empty() {
                return Err(Problem::new(why.span, if own { "own does not say why" } else { "ai does not say where the type was found" }));
            }
            if own { Mark::Own } else { Mark::Ai }
        } else {
            Mark::Types
        };
        let mark_span = (mark != Mark::Types).then(|| marked.to(self.last()));
        Ok(Shape { span, mark_span, on, of, name, theirs, generics, options: options.unwrap_or(params.len()), params, result, freed, fails, after, mark })
    }

    fn their_name(&mut self) -> Read<Option<String>> {
        if self.fresh() || !matches!(self.kind(), Kind::Text(_)) {
            return Ok(None);
        }
        Ok(self.words("the library's name for it")?.plain())
    }

    fn shape_param(&mut self, is_c: bool, native: bool) -> Read<ShapeParam> {
        let first = self.here();
        let out = (is_c || native) && self.is("out") && matches!(self.ahead(1), Kind::Name(_));
        if out {
            self.step();
        }
        let each = self.is("each") && matches!(self.ahead(1), Kind::Name(_));
        if each {
            self.step();
        }
        let name = self.name("the name of an input")?;
        let theirs = self.their_name()?;
        if is_c && !out && self.eat("=") {
            let from = self.here();
            let fixed = self.fixed()?;
            let span = first.to(self.last());
            return Ok(ShapeParam { span, out, fixed: Some(fixed), freed: None, given: None, name, theirs, kind: named("Nothing", from), choices: vec![], each });
        }
        self.need(":")?;
        // @spec JS-004
        let start = self.here();
        let mut choices = Vec::new();
        while matches!(self.kind(), Kind::Text(_)) {
            choices.push(self.words("one of the texts it takes")?.plain().unwrap_or_default());
            if !self.eat("or") {
                break;
            }
        }
        if is_c && choices.is_empty() && self.is("fn") {
            let (kind, given) = self.given_function()?;
            return Ok(ShapeParam { span: first.to(self.last()), out, fixed: None, freed: None, given: Some(given), name, theirs, kind, choices, each });
        }
        let kind = if choices.is_empty() { self.type_ref()? } else { named("Text", start.to(self.last())) };
        let freed = self.freed_by(is_c && out)?;
        Ok(ShapeParam { span: first.to(self.last()), out, fixed: None, freed, given: None, name, theirs, kind, choices, each })
    }
}

impl Typings {
    /// Its types, each with the library's whole name for it and the library that it is
    /// from, where the file says these.
    pub fn names(&self) -> Vec<(String, Option<String>, Option<String>)> {
        let from = |name: &str| self.from.iter().find(|(known, _)| known == name).map(|(_, from)| from.clone());
        let held = self.held.iter().map(|held| (held.name.text.clone(), held.theirs.clone()));
        let types = self.types.iter().filter_map(|item| if let ItemKind::Type(def) = &item.kind { Some((def.name.text.clone(), None)) } else { None });
        held.chain(types).map(|(name, theirs)| (name.clone(), theirs, from(&name))).collect()
    }

    fn holds(&self, of: &TypeRef) -> Option<&Held> {
        let TypeRefKind::Named { name, .. } = &of.kind else { return None };
        self.held.iter().find(|held| held.name.text == *name)
    }

    /// What may be missing, if it is one that stays in the library. The rich languages
    /// have such a value inside plain ones instead.
    // @spec JS-025
    fn may_be<'t>(&self, of: &'t TypeRef, language: &str) -> Option<&'t TypeRef> {
        let TypeRefKind::Named { name, inside } = &of.kind else { return None };
        inside.first().filter(|kind| language == "js" && name == "Option" && self.holds(kind).is_some())
    }

    /// The file as Lidra code: a type for each held one, and a function for each shape.
    // @spec IMP-006, IMP-023, ERR-040
    pub fn tree(mut self, library: &Library, renamed: Option<Renamed>) -> (File, Vec<Problem>) {
        let mut problems = Vec::new();
        let mut items = Vec::new();
        for shape in &self.shapes {
            match self.function(shape, library) {
                Ok(function) => items.push(Item { span: shape.span, apart: false, export: Some(shape.span), kind: ItemKind::Function(function) }),
                Err(problem) => problems.push(problem),
            }
        }
        if is_native(&library.language) {
            match self.native_types() {
                Ok(functions) => items.extend(functions.into_iter().map(|function| Item { span: function.name.span, apart: false, export: None, kind: ItemKind::Function(function) })),
                Err(problem) => problems.push(problem),
            }
        }
        if renamed.is_some() {
            // The types stay the same ones.
            (self.held, self.types) = (vec![], vec![]);
        }
        for held in &self.held {
            let span = held.name.span;
            let field = Param { shared: false, name: Name { text: "it".into(), span }, kind: Some(named(if library.language == "c" || is_native(&library.language) { "CHeld" } else { "Held" }, span)), start: None, choices: vec![] };
            let def = TypeDef { name: held.name.clone(), generics: vec![], keeps: vec![], kind: TypeDefKind::Record(vec![field]), includes: vec![], rules: vec![] };
            items.push(Item { span, apart: false, export: Some(span), kind: ItemKind::Type(def) });
        }
        items.extend(self.types);
        (File { imports: self.imports, items, library: Some(library.clone()), renamed, foreign: self.from, ..File::default() }, problems)
    }

    fn function(&self, shape: &Shape, library: &Library) -> Read<Function> {
        if library.language == "c" {
            return self.c_function(shape, library);
        }
        if is_native(&library.language) {
            return self.native_function(shape, library);
        }
        let span = shape.span;
        // @spec WEBJS-033
        let gives = |param: &&ShapeParam| self.on_page && function_in(&param.kind).is_some_and(|function| function.result.is_some());
        if let Some(param) = shape.params.iter().find(gives) {
            let more = if shape.params.iter().skip(shape.options).any(|option| std::ptr::eq(option, param)) { "try: leave this input out of its line, if no call gives it" } else { "try: a small JavaScript file beside the program that does this part there" };
            return Err(Problem::new(param.span, format!("{} is given a function that gives a value back, and the page cannot wait for the program", own_name(shape))).note(more));
        }
        let body = code_at(&self.body(shape, library)?, span)?;
        let makes = shape.on.is_none() && self.held.iter().any(|held| held.name.text == shape.name.text);
        let name = if makes { Name { text: "new".into(), span: shape.name.span } } else { shape.name.clone() };
        // Each function that it is given may fail in a way of its own.
        // @spec IMP-031
        let mut anys = Vec::new();
        let kinds: Vec<TypeRef> = shape.params.iter().enumerate().map(|(at, param)| given(&param.kind, at, "Sent", &mut anys)).collect();
        let generic = |name: &Name, promise: &str| Generic { name: name.clone(), promises: vec![Name { text: promise.into(), span: name.span }] };
        let errors: Vec<Name> = shape.params.iter().enumerate().filter(|(_, param)| function_in(&param.kind).is_some()).map(|(at, param)| Name { text: format!("FarE{at}"), span: param.kind.span }).collect();
        let params = shape.params.iter().zip(kinds).enumerate().map(|(at, (param, own))| {
            let optional = matches!(&param.kind.kind, TypeRefKind::Named { name, .. } if name == "Option");
            let choices = param.choices.clone();
            if at < shape.options && !optional {
                return Param { shared: false, name: param.name.clone(), kind: Some(own), start: None, choices };
            }
            // One that a call leaves out is left out of the library's call too.
            let kind = if optional { own } else { TypeRef { span: own.span, kind: TypeRefKind::Named { name: "Option".into(), inside: vec![own] } } };
            Param { shared: false, name: param.name.clone(), kind: Some(kind), start: Some(Expr { span: param.name.span, kind: ExprKind::Name("None".into()) }), choices }
        });
        Ok(Function {
            test: false,
            role: Role::Function,
            recursive: None,
            on: shape.on.as_ref().filter(|_| !shape.of).map(|on| (named(&on.text, on.span), false)),
            of: if makes { Some((shape.name.text.clone(), false)) } else { shape.on.as_ref().filter(|_| shape.of).map(|on| (on.text.clone(), false)) },
            name,
            generics: shape.generics.iter().map(|name| generic(name, "Data")).chain(anys.iter().map(|(name, promise)| generic(name, promise))).chain(errors.iter().map(|name| Generic { name: name.clone(), promises: vec![] })).collect(),
            params: params.collect(),
            result: shape.result.clone(),
            fails: std::iter::once(Name { text: native::error_of(&library.language).into(), span }).chain(self.fails()).chain(errors).collect(),
            exits: vec![],
            keeps: vec![],
            ends: None,
            untested: None,
            states: vec![],
            actions: vec![],
            body,
            native: None,
            brought: None,
        })
    }

    fn fails(&self) -> Vec<Name> {
        let mut fails: Vec<Name> = Vec::new();
        for error in &self.errors {
            if !fails.iter().any(|known| known.text == error.ours.text) {
                fails.push(error.ours.clone());
            }
        }
        fails
    }

    /// What the function does, as Lidra code.
    // @spec IMP-020, IMP-021
    fn body(&self, shape: &Shape, library: &Library) -> Read<String> {
        let (error, start) = (native::error_of(&library.language), &library.language);
        let theirs = shape.theirs.as_ref().unwrap_or(&shape.name.text);
        let of = format!("library: {}, name: {}", quote(&library.name), quote(theirs));
        // What belongs to a type itself is found by the name of both.
        let whole = match (&shape.on, shape.of) {
            (Some(on), true) => format!("{}.{theirs}", on.text),
            _ => theirs.clone(),
        };
        let runs = self.runs(library);
        let from = format!("runs: \"{runs}\", library: {}, name: {}", quote(self.module.as_ref().unwrap_or(&library.name)), quote(&whole));
        let mut given = Vec::new();
        let (mut lent, mut passed) = (String::new(), String::new());
        for (at, param) in shape.params.iter().enumerate() {
            let Some(function) = function_in(&param.kind) else { continue };
            let name = &param.name.text;
            let many = param.each || matches!(&param.kind.kind, TypeRefKind::Named { name, .. } if name == "List");
            let optional = at >= shape.options || matches!(param.kind.kind, TypeRefKind::Named { .. });
            let run = self.lent(if optional { "far_f" } else { name }, function, name, library)?;
            let kind = format!("fn(Text) -> Text fails {error}, FarE{at}");
            if many {
                lent += &format!("  const far_{name}: List<{kind}> = {name}.map(fn(far_f) {{ {run} }})\n");
                passed += &format!("  for far_f in far_{name} {{ try far_passed(far_f) }}\n");
            } else if optional {
                lent += &format!("  const far_{name}: Option<{kind}> = if {name} is Some(far_f) {{ Some({run}) }} else {{ None }}\n");
                passed += &format!("  try far_passed_maybe(far_{name})\n");
            } else {
                lent += &format!("  const far_{name}: {kind} = {run}\n");
                passed += &format!("  try far_passed(far_{name})\n");
            }
        }
        let mut named: Vec<String> = Vec::new();
        for param in &shape.params[..shape.options] {
            if is_rich(library) && param.theirs.is_some() {
                // @spec PY-002
                named.push(format!("far_put(name: {}, value: {})", quote(param.theirs.as_deref().unwrap_or_default()), self.sent(param, library)));
            } else {
                given.push(self.sent(param, library));
            }
        }
        let mut options = Vec::new();
        for param in &shape.params[shape.options..] {
            let theirs = param.theirs.clone().unwrap_or_else(|| if is_rich(library) { param.name.text.clone() } else { camel(&param.name.text) });
            if let Some(function) = function_in(&param.kind) {
                options.push(format!("far_lend_option(name: {}, run: far_{}, takes: \"{}\", runs: \"{runs}\")", quote(&theirs), param.name.text, self.takes(function)));
                continue;
            }
            options.push(format!("{}(name: {}, value: {})", format!("{}_option", writer(library)), quote(&theirs), param.name.text));
        }
        let maybe = shape.result.as_ref().and_then(|result| self.may_be(result, &library.language));
        let keeps = maybe.or(shape.result.as_ref()).and_then(|result| self.holds(result));
        let makes = shape.on.is_none() && keeps.is_some_and(|held| held.name.text == shape.name.text);
        // @spec TYPING-005
        let any = matches!(&shape.result, Some(TypeRef { kind: TypeRefKind::Named { name, .. }, .. }) if name == "Any");
        let mut more = String::new();
        if is_rich(library) {
            named.extend(options);
            let result = shape.result.as_ref();
            let holds = keeps.is_none() && !any && result.is_some_and(|kind| self.may_hold(kind));
            let freed = self.held.iter().find(|held| held.freed.is_some() && result.is_some_and(|kind| self.names_type(kind, &held.name.text))).and_then(|held| held.freed.as_deref());
            more = format!(", more: far_more(named: [{}], holds: {holds}, pairs: {}, freed: {}, records: {})", named.join(", "), result.is_some_and(|kind| self.has_pairs(kind)), quote(freed.unwrap_or_default()), quote(&self.records(library.language == "java")));
            if library.language == "python" && result.is_some_and(|kind| self.is_wide(kind)) {
                more.pop();
                more += ", kinds: \"\\\"wide\\\":true,\")";
            }
            if library.language == "java" {
                more.pop();
                let records = if holds || self.types.is_empty() || result.is_none() { String::new() } else { format!("\"records\":\"{}\",", self.records(true)) };
                more += &format!(", kinds: {})", quote(&(kinds_of(shape) + &records)));
            }
        } else if !options.is_empty() {
            given.push(format!("far_options([{}])", options.join(", ")));
        }
        // @spec TYPING-011
        let mark = match shape.mark {
            Mark::Guess => ", mark: \". The typings line is a guess.\"",
            Mark::Ai => ", mark: \". The typings line came from an AI.\"",
            Mark::Types | Mark::Own => "",
        };
        let how = match (makes, keeps, &shape.theirs) {
            _ if any => "any",
            (true, ..) => "new",
            (_, Some(_), _) => "keep",
            _ => "call",
        };
        let on = if shape.on.is_some() && !shape.of { "far_held(self.it)" } else { "\"null\"" };
        let tried = format!("far_try({from}, rest: far_rest(how: \"{how}\", exact: {}, on: {on}, given: [{}]{}{more}))", shape.theirs.is_some(), given.join(", "), if any || shape.mark == Mark::Guess { ", unsure: true" } else { "" });
        // @spec TEST-052
        let tried = if self.mocked {
            let given: Vec<String> = shape.params.iter().enumerate().map(|(at, param)| self.told(param, at < shape.options, library)).collect();
            format!("if stood_in({library}) {{ far_mocked(library: {library}, name: {}, given: [{}]) }} else {{ {tried} }}", quote(&own_name(shape)), given.join(", "), library = quote(&stands_for(library)))
        } else {
            tried
        };
        // @spec ERR-042
        let mut before = lent;
        let mut call = format!("{start}_answer(library: {}, tried: {tried})", quote(&library.name));
        // What stays in the library is let go of only after the call that uses it.
        let mut used: Vec<&str> = shape.on.iter().filter(|_| !shape.of).map(|_| "self").collect();
        used.extend(shape.params.iter().filter(|param| self.may_hold(&param.kind)).map(|param| param.name.text.as_str()));
        if !self.errors.is_empty() || !used.is_empty() || !passed.is_empty() {
            before += &format!("  const far_tried = {tried}\n");
            before.extend(used.iter().map(|name| format!("  far_used({name})\n")));
            before += &passed;
            for error in &self.errors {
                let fields: Vec<String> = error.fields.iter().map(|field| format!("{field}: far_tried.fault.about")).collect();
                let fields = if fields.is_empty() { String::new() } else { format!("({})", fields.join(", ")) };
                let theirs = quote(&error.theirs);
                before += &format!("  if far_is(fault: far_tried.fault, name: {theirs}) {{ fail {}{fields} }}\n", error.ours.text);
            }
            call = format!("{start}_answer(library: {}, tried: far_tried)", quote(&library.name));
        }
        Ok(match (&shape.result, keeps) {
            (None, _) => format!("{{\n{before}  const _ = try {call}\n}}"),
            _ if any => format!("{{\n{before}  Any(it: try {start}_hold({of}, answer: {call}, freed: \"\"))\n}}"),
            (Some(_), Some(held)) => {
                let freed = held.freed.as_deref().unwrap_or("");
                if maybe.is_some() {
                    let kept = format!("{}(it: try {start}_hold({of}, answer: far_kept, freed: {}))", held.name.text, quote(freed));
                    return Ok(format!("{{\n{before}  const far_kept = try {call}\n  if far_kept == \"null\" {{ None }} else {{ Some({kept}) }}\n}}"));
                }
                format!("{{\n{before}  {}(it: try {start}_hold({of}, answer: {call}, freed: {}))\n}}", held.name.text, quote(freed))
            }
            (Some(_), None) => format!("{{\n{before}  try {start}_read({of}, answer: {call}{mark})\n}}"),
        })
    }

    /// The engine that runs the library.
    fn runs<'l>(&self, library: &'l Library) -> &'l str {
        if self.on_page { PAGE } else { &library.language }
    }

    /// An input as JSON.
    fn sent(&self, param: &ShapeParam, library: &Library) -> String {
        let name = &param.name.text;
        if let Some(function) = function_in(&param.kind) {
            let lend = match &param.kind.kind {
                TypeRefKind::Function(_) => "far_lend",
                _ if param.each => "far_lend_each",
                TypeRefKind::Named { name, .. } if name == "List" => "far_lend_list",
                _ => "far_lend_maybe",
            };
            return format!("{lend}(run: far_{name}, takes: \"{}\", runs: \"{}\")", self.takes(function), self.runs(library));
        }
        if param.each {
            return format!("{}({name})", format!("{}_each", writer(library)));
        }
        let sent = self.value(name, &param.kind);
        if is_rich(library) { sent.replacen("far_maybe(", &format!("{}_maybe(", writer(library)), 1).replacen("far_value(", &format!("{}(", writer(library)), 1) } else { sent }
    }

    /// An input as JSON for a mock, which is given each one in its own place.
    fn told(&self, param: &ShapeParam, always: bool, library: &Library) -> String {
        let name = &param.name.text;
        let own = matches!(&param.kind.kind, TypeRefKind::Named { name, .. } if name == "Option");
        match function_in(&param.kind) {
            Some(function) if !always && !own => format!("far_lend_maybe(run: far_{name}, takes: \"{}\", runs: \"{}\")", self.takes(function), self.runs(library)),
            None if !always && !own => format!("far_maybe({name})"),
            _ => {
                // A mock reads what it is given as plain JSON.
                let plain = Library { language: "js".into(), name: String::new() };
                let sent = self.sent(param, if function_in(&param.kind).is_some() { library } else { &plain });
                if param.each { format!("\"[{{{sent}}}]\"") } else { sent }
            }
        }
    }

    /// The JSON of what some code gives.
    fn value(&self, code: &str, kind: &TypeRef) -> String {
        if self.holds(kind).is_some() {
            return format!("far_held({code}.it)");
        }
        if self.may_be(kind, "js").is_some() {
            return format!("if {code} is Some(far_it) {{ far_held(far_it.it) }} else {{ \"\\{{\\\"$none\\\":1\\}}\" }}");
        }
        let maybe = matches!(&kind.kind, TypeRefKind::Named { name, .. } if name == "Option");
        format!("{}({code})", if maybe { "far_maybe" } else { "far_value" })
    }

    /// Whether a value of this type may have in it what stays in the library.
    fn may_hold(&self, kind: &TypeRef) -> bool {
        self.names_in(kind).iter().any(|name| name == "Any" || self.held.iter().any(|held| held.name.text == *name))
    }

    /// Every name in a type, with those in the fields of the plain values that it names.
    fn names_in(&self, kind: &TypeRef) -> Vec<String> {
        let (mut names, mut left) = (Vec::new(), vec![kind]);
        while let Some(kind) = left.pop() {
            let TypeRefKind::Named { name, inside } = &kind.kind else { continue };
            left.extend(inside);
            if names.contains(name) {
                continue;
            }
            names.push(name.clone());
            for item in &self.types {
                if let ItemKind::Type(TypeDef { name: known, kind: TypeDefKind::Record(fields), .. }) = &item.kind {
                    if known.text == *name {
                        left.extend(fields.iter().filter_map(|field| field.kind.as_ref()));
                    }
                }
            }
        }
        names
    }

    /// The types of plain values that the library makes with its own classes.
    fn records(&self, with_fields: bool) -> String {
        let one = |def: &TypeDef| match &def.kind {
            TypeDefKind::Record(fields) if with_fields => {
                let fields: Vec<String> = fields.iter().map(|field| format!("{}:{}", field.name.text, field.kind.as_ref().map_or(String::new(), plain_kind))).collect();
                format!("{};{}", def.name.text, fields.join(";")).replace(' ', "")
            }
            _ => def.name.text.clone(),
        };
        self.types.iter().filter_map(|item| if let ItemKind::Type(def) = &item.kind { Some(one(def)) } else { None }).collect::<Vec<_>>().join(" ")
    }

    /// Whether a type may have in it a list of numbers or bytes, and nothing that could be
    /// anything.
    // @spec PY-019
    fn is_wide(&self, kind: &TypeRef) -> bool {
        const NUMBERS: [&str; 10] = ["Int", "Int8", "Int16", "Int32", "UInt8", "UInt16", "UInt32", "UInt64", "Float", "Float32"];
        let names = self.names_in(kind);
        let has = |name: &str| names.iter().any(|known| known == name);
        !has("Json") && !has("Any") && (has("Bytes") || has("List") && NUMBERS.iter().any(|name| has(name)))
    }

    /// Whether a type names another, or has it inside.
    fn names_type(&self, kind: &TypeRef, wanted: &str) -> bool {
        self.names_in(kind).iter().any(|name| name == wanted)
    }

    /// Whether a type may have in it a map whose keys are no texts.
    fn has_pairs(&self, kind: &TypeRef) -> bool {
        let TypeRefKind::Named { name, inside } = &kind.kind else { return false };
        let odd = |key: &TypeRef| !matches!(&key.kind, TypeRefKind::Named { name, .. } if name == "Text");
        name == "Map" && inside.first().is_some_and(odd) || self.types.iter().any(|item| matches!(&item.kind, ItemKind::Type(def) if def.name.text == *name)) || inside.iter().any(|kind| self.has_pairs(kind))
    }

    /// Which of the things that a library gives to a function stay in the library.
    fn takes(&self, function: &FunctionRef) -> String {
        function.params.iter().map(|(_, kind)| if self.holds(kind).or_else(|| self.holds(self.may_be(kind, "js")?)).is_some() { 'h' } else { 'v' }).collect()
    }

    /// A function that runs one of the program's for a library, with JSON in and out.
    // @spec IMP-030
    fn lent(&self, code: &str, function: &FunctionRef, name: &str, library: &Library) -> Read<String> {
        let start = &library.language;
        let mut given = Vec::new();
        for (at, (input, kind)) in function.params.iter().enumerate() {
            let place = if function.params.len() == 1 { format!("{name}'s input") } else { format!("{name}'s input {}", at + 1) };
            let of = format!("library: {}, name: {}", quote(&library.name), quote(&place));
            let part = format!("far_part(given: far_in, place: {at})");
            let value = match &kind.kind {
                TypeRefKind::Named { name, .. } if self.holds(kind).is_some() => format!("{name}(it: {start}_hold({of}, answer: {part}, freed: \"\"))"),
                TypeRefKind::Named { inside, .. } if self.may_be(kind, start).is_some() => format!("if {part} == \"null\" {{ None }} else {{ Some({}(it: try {start}_hold({of}, answer: {part}, freed: \"\"))) }}", plain_kind(&inside[0])),
                TypeRefKind::Named { .. } => format!("{start}_read({of}, answer: {part})"),
                TypeRefKind::Function(_) => return Err(Problem::new(kind.span, "a function that a library calls cannot be given another function")),
                TypeRefKind::Shared(_) => return Err(Problem::new(kind.span, "a library cannot lend a function something")),
            };
            given.push(input.as_ref().map_or(value.clone(), |input| format!("{}: {value}", input.text)));
        }
        let call = format!("try {code}({})", given.join(", "));
        let back = match &function.result {
            None => format!("{call}\n    \"null\""),
            Some(kind) => format!("const far_out = {call}\n    {}", self.value("far_out", kind)),
        };
        Ok(format!("fn(far_in: Text) {{\n    {back}\n  }}"))
    }
}

/// The kinds that a shape's line gives its inputs and its result, for a library that has
/// several functions of one name, and that never says whether something may be missing.
// @spec JAVA-002, JAVA-004
fn kinds_of(shape: &Shape) -> String {
    let given: Vec<String> = shape.params[..shape.options].iter().map(|param| format!("\"{}{}\"", if param.each { "each " } else { "" }, plain_kind(&param.kind))).collect();
    let gives = shape.result.as_ref().map_or(String::new(), |kind| format!("\"gives\":\"{}\",", plain_kind(kind)));
    format!("\"kinds\":[{}],{gives}", given.join(","))
}

/// A type as its line has it.
fn plain_kind(kind: &TypeRef) -> String {
    match &kind.kind {
        TypeRefKind::Function(_) => "fn".into(),
        TypeRefKind::Shared(kind) => plain_kind(kind),
        TypeRefKind::Named { name, inside } if inside.is_empty() => name.clone(),
        TypeRefKind::Named { name, inside } => format!("{name}<{}>", inside.iter().map(plain_kind).collect::<Vec<_>>().join(", ")),
    }
}

/// What writes a value for the engine of a language.
fn writer(library: &Library) -> &'static str {
    match library.language.as_str() {
        "python" => "far_python",
        "java" => "far_rich",
        _ => "far",
    }
}

/// Whether the engine of a language takes more kinds of value than JSON has, and inputs by name.
fn is_rich(library: &Library) -> bool {
    matches!(library.language.as_str(), "python" | "java")
}

/// Whether a language's libraries take bytes as they are, by a bridge that Lidra writes.
pub fn is_native(language: &str) -> bool {
    matches!(language, "rust" | "go")
}

/// What Lidra calls a function of a library: `send`, `Mail.send`, or `Mail`, which makes one.
pub fn own_name(shape: &Shape) -> String {
    shape.on.as_ref().map_or(String::new(), |on| format!("{}.", on.text)) + &shape.name.text
}

/// How the program knows the library that a mock stands in for.
pub fn stands_for(library: &Library) -> String {
    format!("{} {}", library.language, library.name)
}

/// The function that an input is, or may be.
pub fn function_in(kind: &TypeRef) -> Option<&FunctionRef> {
    match &kind.kind {
        TypeRefKind::Function(function) => Some(function),
        TypeRefKind::Named { name, inside } if (name == "Option" || name == "List") && inside.len() == 1 => function_in(&inside[0]),
        _ => None,
    }
}

/// The type of the input at this place. A function in it may fail with errors of its
/// own, and each `Any` is whatever the call gives.
fn given(kind: &TypeRef, at: usize, promise: &'static str, anys: &mut Vec<(Name, &'static str)>) -> TypeRef {
    let span = kind.span;
    let kind = match &kind.kind {
        TypeRefKind::Function(function) => TypeRefKind::Function(FunctionRef {
            params: function.params.iter().map(|(name, kind)| (name.clone(), given(kind, at, "Data", anys))).collect(),
            result: function.result.as_ref().map(|kind| given(kind, at, promise, anys).into()),
            fails: vec![Name { text: format!("FarE{at}"), span }],
        }),
        TypeRefKind::Shared(kind) => TypeRefKind::Shared(given(kind, at, promise, anys).into()),
        TypeRefKind::Named { name, .. } if name == "Any" => {
            anys.push((Name { text: format!("FarA{}", anys.len()), span }, promise));
            TypeRefKind::Named { name: format!("FarA{}", anys.len() - 1), inside: vec![] }
        }
        TypeRefKind::Named { name, inside } => TypeRefKind::Named { name: name.clone(), inside: inside.iter().map(|kind| given(kind, at, promise, anys)).collect() },
    };
    TypeRef { span, kind }
}

fn named(name: &str, span: Span) -> TypeRef {
    TypeRef { span, kind: TypeRefKind::Named { name: name.into(), inside: vec![] } }
}

/// `at_end` as JavaScript writes it: `atEnd`.
pub fn camel(name: &str) -> String {
    let mut made = String::new();
    let mut up = false;
    for letter in name.chars() {
        match letter {
            '_' if !made.is_empty() => up = true,
            _ if up => {
                made.extend(letter.to_uppercase());
                up = false;
            }
            _ => made.push(letter),
        }
    }
    made
}

/// Reads code that no file holds, as if all of it stood at one place.
fn code_at(code: &str, span: Span) -> Read<Block> {
    read_at(code, span, |reader| {
        let open = reader.need("{")?;
        reader.block_after(open)
    })
}

/// The same for a whole function.
fn function_at(code: &str, span: Span) -> Read<Function> {
    read_at(code, span, |reader| reader.function(false))
}

fn read_at<T>(code: &str, span: Span, read: impl Fn(&mut Reader) -> Read<T>) -> Read<T> {
    let mut tokens = lex(code, span.file as usize, 0, code.len())?;
    let mut reader_tokens = std::mem::take(&mut tokens);
    reader_tokens.iter_mut().for_each(|token| token.span = span);
    // The reader shows what it cannot read from the text, which here is never wrong.
    let blank = " ".repeat(span.end as usize);
    let mut reader = Reader { text: &blank, file: span.file as usize, tokens: reader_tokens, at: 0, own: true, view: false, tests: false, straight: false, reasons: vec![], within: None };
    read(&mut reader)
}
