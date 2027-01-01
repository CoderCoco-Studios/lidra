//! What a C library's typings say beyond the others': what is filled in, what is
//! fixed, which results are errors, and who frees what.

use super::*;

/// What C is always given for an input.
#[derive(Debug, Clone, PartialEq)]
pub enum Fixed {
    /// A number, a name from the header or a text, as C writes it.
    Code(String),
    Nothing,
    /// How many there are of another input.
    CountOf(String),
    /// How much room the call gives for what is filled in.
    Room,
}

/// Which results of a C function are errors.
#[derive(Debug, Clone)]
pub struct Fails {
    /// Whether all are, apart from these.
    pub unless: bool,
    /// As C writes them.
    pub values: Vec<String>,
    /// The function that has words for an error, and the inputs it takes.
    pub says: Option<(String, Vec<String>)>,
}

/// A function of the program as C sees it.
#[derive(Debug, Clone)]
pub struct Given {
    /// All that C gives it, in C's order.
    pub inputs: Vec<GivenInput>,
    /// What C gets when it fails, as C writes that.
    pub fails: Option<String>,
    /// The input whose value keeps it, or `library`.
    pub kept: Option<Name>,
}

#[derive(Debug, Clone)]
pub struct GivenInput {
    pub name: Option<Name>,
    /// Where the program does not get it.
    pub fixed: Option<Fixed>,
    pub kind: TypeRef,
}

impl Given {
    /// The input that says how many bytes there are in the one at this place.
    pub fn count_of(&self, at: usize) -> Option<usize> {
        let name = &self.inputs[at].name.as_ref()?.text;
        self.inputs.iter().position(|input| matches!(&input.fixed, Some(Fixed::CountOf(of)) if of == name))
    }
}

impl Reader<'_> {
    /// `fn(data = None, tries: Int32) -> Int32 fails if 0 kept by db`: the program's
    /// function, and what C has beside it.
    // @spec CLIB-030, CLIB-031, CLIB-034, CLIB-035
    pub(super) fn given_function(&mut self) -> Read<(TypeRef, Given)> {
        let start = self.need("fn")?;
        self.need_here("(")?;
        let mut given = Given { inputs: vec![], fails: None, kept: None };
        while !self.eat(")") {
            let from = self.here();
            let name = if matches!(self.ahead(1), Kind::Sign(":" | "=")) { Some(self.name("the name of an input")?) } else { None };
            let (fixed, kind) = if name.is_some() && self.eat("=") {
                (Some(self.fixed()?), named("Nothing", from))
            } else {
                if name.is_some() {
                    self.need(":")?;
                }
                (None, self.type_ref()?)
            };
            given.inputs.push(GivenInput { name, fixed, kind });
            if !self.eat(",") && !self.is(")") {
                return Err(self.expected("a comma or )"));
            }
        }
        let result = if self.eat_here("->") { Some(self.type_ref()?) } else { None };
        let span = start.to(self.last());
        if self.is("fails") {
            let from = self.here();
            self.step();
            if result.is_none() {
                return Err(Problem::new(from, "a function that gives nothing has no value for when it fails"));
            }
            self.need_here("if")?;
            given.fails = Some(self.c_value()?);
        }
        if self.eat_here("kept") {
            self.need_here("by")?;
            given.kept = Some(self.name_here("the input whose value keeps it, or library")?);
        }
        let params = given.inputs.iter().filter(|input| input.fixed.is_none()).map(|input| (input.name.clone(), input.kind.clone())).collect();
        let function = FunctionRef { params, result: result.map(Box::new), fails: vec![] };
        Ok((TypeRef { span, kind: TypeRefKind::Function(function) }, given))
    }

    pub(super) fn freed_by(&mut self, may: bool) -> Read<Option<String>> {
        if !may || !self.eat_here("freed") {
            return Ok(None);
        }
        self.need_here("by")?;
        Ok(Some(self.name_here("the function that frees it, or nobody")?.text))
    }

    /// A number or a name of the header.
    fn c_value(&mut self) -> Read<String> {
        let minus = if self.eat("-") { "-" } else { "" };
        match self.kind().clone() {
            Kind::Number(number) => {
                self.step();
                Ok(format!("{minus}{}", number.replace('_', "")))
            }
            Kind::Name(name) => {
                self.step();
                Ok(format!("{minus}{name}"))
            }
            _ => Err(self.expected("a number, or a name from the header")),
        }
    }

    pub(super) fn fixed(&mut self) -> Read<Fixed> {
        if self.eat("None") {
            return Ok(Fixed::Nothing);
        }
        if let Kind::Text(_) = self.kind() {
            let text = self.words("a text")?.plain().unwrap_or_default();
            return Ok(Fixed::Code(crate::shared::names::letters(&text)));
        }
        if matches!(self.ahead(1), Kind::Sign(".")) {
            let of = self.name("the name of an input")?;
            self.need(".")?;
            self.need("count")?;
            return Ok(Fixed::CountOf(of.text));
        }
        let value = self.c_value()?;
        Ok(if value == "room" { Fixed::Room } else { Fixed::Code(value) })
    }

    // @spec CLIB-003, CLIB-011
    pub(super) fn shape_fails(&mut self) -> Read<Option<Fails>> {
        if self.fresh() || !self.eat("fails") {
            return Ok(None);
        }
        let unless = self.eat("unless");
        if !unless && !self.eat("if") {
            return Err(self.expected("unless or if, and the results that it is about"));
        }
        let mut fails = Fails { unless, values: vec![self.c_value()?], says: None };
        while self.eat_here(",") {
            if !self.eat("says") {
                fails.values.push(self.c_value()?);
                continue;
            }
            let name = self.name_here("the function that has words for the error")?.text;
            self.need_here("(")?;
            let mut given = Vec::new();
            while !self.eat(")") {
                given.push(self.name("the name of an input")?.text);
                if !self.eat(",") && !self.is(")") {
                    return Err(self.expected("a comma or )"));
                }
            }
            fails.says = Some((name, given));
            break;
        }
        Ok(Some(fails))
    }
}

/// A type that crosses to C and back, by how it does.
pub enum Crossing<'t> {
    /// A number or a Bool.
    Plain(&'t str),
    Text,
    Bytes,
    Held(&'t Held, usize),
    Record(&'t str, &'t [Param]),
}

impl Typings {
    /// How a type crosses, and whether it may be missing.
    pub fn crossing<'t>(&'t self, of: &'t TypeRef) -> Read<(Crossing<'t>, bool)> {
        let TypeRefKind::Named { name, inside } = &of.kind else { return Err(Problem::new(of.span, "a function crosses only as an input of a C function")) };
        if let ("Option", [inside]) = (name.as_str(), &inside[..]) {
            let (crossing, maybe) = self.crossing(inside)?;
            if maybe || matches!(crossing, Crossing::Plain(_) | Crossing::Bytes) {
                return Err(Problem::new(of.span, "only a Text, a record or something that stays in the library can be missing in C"));
            }
            return Ok((crossing, true));
        }
        let crossing = match name.as_str() {
            "Text" => Crossing::Text,
            "Bytes" => Crossing::Bytes,
            "Bool" | "Int" | "Int8" | "Int16" | "Int32" | "UInt8" | "UInt16" | "UInt32" | "UInt64" | "Float" | "Float32" => Crossing::Plain(name),
            // @spec TYPING-023
            "Any" => return Err(Problem::new(of.span, "a wrong answer about C can damage memory, so there is no Any here")),
            _ => {
                if let Some(at) = self.held.iter().position(|held| held.name.text == *name) {
                    return Ok((Crossing::Held(&self.held[at], at), false));
                }
                let def = self.types.iter().find_map(|item| match &item.kind {
                    ItemKind::Type(TypeDef { name: known, kind: TypeDefKind::Record(fields), .. }) if known.text == *name => Some(fields),
                    _ => None,
                });
                match def {
                    Some(fields) => Crossing::Record(name, fields),
                    None => return Err(Problem::new(of.span, format!("{name} does not cross to C. A record or a type that stays in the library is written in this file"))),
                }
            }
        };
        Ok((crossing, false))
    }

    /// A shape as a function that puts what it is given in a message, has the library
    /// called, and takes the result out of the answer.
    // @spec CLIB-003, CLIB-005, CLIB-007, CLIB-008, CLIB-032, CLIB-037
    pub(super) fn c_function(&self, shape: &Shape, library: &Library) -> Read<Function> {
        let span = shape.span;
        let place = self.shapes.iter().position(|other| other.span == span).unwrap_or_default();
        let name = shape.theirs.as_ref().unwrap_or(&shape.name.text);
        let mut params = Vec::new();
        let mut body = format!("{{\n  const c_call = c_start(library: {}, name: {}, place: {place})\n", quote(&stands_for(library)), quote(name));
        let whole = |text: &str| named(text, span);
        let mut told = Vec::new();
        let made: Vec<&ShapeParam> = shape.params.iter().filter(|param| param.out).collect();
        if let [_, second, ..] = made[..] {
            return Err(Problem::new(second.span, "a call gives one result, so only one input is out. Others can be = None"));
        }
        if let (Some(out), Some(result)) = (made.first(), &shape.result) {
            return Err(Problem::new(result.span, format!("a call gives one result, and here that is {}", out.name.text)));
        }
        // Functions go first, so that the library has them all before anything can go wrong.
        let (mut passed, mut errors, mut stands) = (String::new(), Vec::new(), String::new());
        for (at, param, function) in shape.params.iter().enumerate().filter_map(|(at, param)| Some((at, param, function_in(&param.kind)?))) {
            let given = param.given.as_ref().ok_or_else(|| Problem::new(param.kind.span, "a C function takes a function itself, and none that may be missing"))?;
            let name = &param.name.text;
            // What cannot be stopped gets only functions that cannot fail, or whose failure C hears of.
            let can_fail = !self.direct || given.fails.is_some();
            let fails = if can_fail { format!(" fails FarE{at}") } else { String::new() };
            body += &format!("  const c_run_{name}: fn(CCall){fails} = {}\n  c_lend(call: c_call, run: c_run_{name})\n", self.c_lent(name, function, at, can_fail)?);
            if can_fail {
                passed += &format!("    try c_passed(c_run_{name})\n");
                errors.push(Name { text: format!("FarE{at}"), span });
            }
            if self.mocked {
                let holds = function.params.iter().any(|(_, kind)| matches!(self.crossing(kind), Ok((Crossing::Held(..), _))));
                // A mock cannot make up what stays in the library, so it runs no function that takes it.
                told.push((at, if holds { "\"0\"".into() } else { format!("far_lend(run: far_{name}, takes: \"{}\", runs: \"js\")", self.takes(function)) }));
                if !holds {
                    let plain = Library { language: "js".into(), name: library.name.clone() };
                    let lent = self.lent(name, function, name, &plain)?;
                    stands += &format!("    const far_{name}: fn(Text) -> Text fails JSError{} = {}\n", if can_fail { format!(", FarE{at}") } else { String::new() }, lent);
                }
            }
        }
        if let Some(on) = &shape.on {
            let own = named(&on.text, on.span);
            self.put("self", &own, &mut body, 0)?;
        }
        for (at, param) in shape.params.iter().enumerate() {
            if let Some(given) = &param.given {
                self.held_for(shape, given)?;
                let mut kind = super::given(&param.kind, at, "Sent", &mut vec![]);
                if let (TypeRefKind::Function(function), true) = (&mut kind.kind, self.direct && given.fails.is_none()) {
                    function.fails.clear();
                }
                params.push(Param { shared: false, name: param.name.clone(), kind: Some(kind), start: None, choices: vec![] });
                continue;
            }
            if param.fixed == Some(Fixed::Room) {
                if !made.iter().any(|out| matches!(self.crossing(&out.kind), Ok((Crossing::Bytes | Crossing::Text, false)))) {
                    return Err(Problem::new(param.span, "room is how much there is for an out input that is Bytes or a Text"));
                }
                params.push(Param { shared: false, name: Name { text: "room".into(), span: param.name.span }, kind: Some(whole("Int")), start: None, choices: vec![] });
                body += "  c_put(call: c_call, value: room)\n";
                told.push((at, "far_value(room)".to_string()));
            }
            if let Some(Fixed::CountOf(of)) = &param.fixed {
                if !shape.params.iter().any(|other| other.name.text == *of && matches!(self.crossing(&other.kind), Ok((Crossing::Bytes | Crossing::Text, _)))) {
                    return Err(Problem::new(param.span, format!("{of} is no input here that is Bytes or a Text")));
                }
            }
            if param.fixed.is_some() || param.out {
                continue;
            }
            let (_, maybe) = self.crossing(&param.kind)?;
            let start = maybe.then(|| Expr { span: param.name.span, kind: ExprKind::Name("None".into()) });
            params.push(Param { shared: false, name: param.name.clone(), kind: Some(param.kind.clone()), start, choices: param.choices.clone() });
            self.put(&param.name.text, &param.kind, &mut body, 0)?;
            told.push((at, match self.crossing(&param.kind)? {
                (Crossing::Held(..), false) => "\"0\"".into(),
                (Crossing::Held(..), true) => format!("if {} is Some(_) {{ \"0\" }} else {{ \"null\" }}", param.name.text),
                _ => format!("far_value({})", param.name.text),
            }));
        }
        body += "  if c_send(c_call) == false {\n    const c_name = c_fault_name(c_call)\n    const c_code = c_fault_code(c_call)\n    const c_said = c_fault_said(c_call)\n";
        body += &passed;
        // @spec ERR-042
        for error in &self.errors {
            let fields: Vec<String> = error.fields.iter().map(|field| format!("{field}: c_said")).collect();
            let fields = if fields.is_empty() { String::new() } else { format!("({})", fields.join(", ")) };
            let theirs = quote(&error.theirs);
            body += &format!("    if c_name == {theirs} or c_code == {theirs} {{ fail {}{fields} }}\n", error.ours.text);
        }
        body += &format!("    fail CError(library: {}, name: c_name, code: c_code, said: c_said, trace: \"\")\n  }}\n", quote(&library.name));
        let result = made.first().map(|out| &out.kind).or(shape.result.as_ref());
        // @spec TEST-052
        if self.mocked {
            let library = (quote(&stands_for(library)), quote(&library.name));
            let gives = match result.map(|result| self.crossing(result)).transpose()? {
                None => "return".to_string(),
                Some((Crossing::Held(held, _), false)) => format!("return {}(it: c_made_up())", held.name.text),
                Some((Crossing::Held(held, _), true)) => format!("return Some({}(it: c_made_up()))", held.name.text),
                Some(_) => "return c_mocked(c_answer)".to_string(),
            };
            told.sort_by_key(|(at, _)| *at);
            let told: Vec<String> = told.into_iter().map(|(_, told)| told).collect();
            let ask = format!("  if stood_in({}) {{\n{stands}    const c_answer = ask_mock(library: {}, name: {}, given: [{}])\n", library.0, library.0, quote(&own_name(shape)), told.join(", "));
            let fail = format!("    if c_answer == \"\" {{ fail CError(library: {}, name: \"\", code: \"\", said: stand_fault(), trace: \"\") }}\n    {gives}\n  }}\n", library.1);
            body.insert_str(2, &(ask + &fail));
        }
        if let Some(result) = result {
            let taken = self.take(result, &mut body, &mut 0, false)?;
            body += &format!("  {taken}\n");
        }
        body += "}";
        Ok(Function {
            test: false,
            role: Role::Function,
            recursive: None,
            on: shape.on.as_ref().map(|on| (named(&on.text, on.span), false)),
            of: None,
            name: shape.name.clone(),
            generics: errors.iter().map(|name| Generic { name: name.clone(), promises: vec![] }).collect(),
            params,
            result: result.cloned(),
            fails: std::iter::once(Name { text: "CError".into(), span }).chain(self.fails()).chain(errors.iter().cloned()).collect(),
            exits: vec![],
            keeps: vec![],
            ends: None,
            untested: None,
            states: vec![],
            actions: vec![],
            body: code_at(&body, span)?,
            native: None,
            brought: None,
        })
    }

    /// Holds a given function to what crosses, and what keeps it to the inputs of its shape.
    // @spec CLIB-030, CLIB-034
    fn held_for(&self, shape: &Shape, given: &Given) -> Read<()> {
        for (at, input) in given.inputs.iter().enumerate().filter(|(_, input)| input.fixed.is_none()) {
            if matches!(self.crossing(&input.kind)?, (Crossing::Bytes, _)) && given.count_of(at).is_none() {
                let name = input.name.as_ref().map_or("it", |name| &name.text);
                return Err(Problem::new(input.kind.span, format!("{name} is Bytes, so another input of this function has to say how many there are, with = {name}.count")));
            }
        }
        let Some(kept) = given.kept.as_ref().filter(|kept| kept.text != "library") else { return Ok(()) };
        let holds = |kind: &TypeRef| matches!(self.crossing(kind), Ok((Crossing::Held(..), _)));
        if shape.on.is_some() && kept.text == "self" || shape.params.iter().any(|param| param.name.text == kept.text && holds(&param.kind)) {
            return Ok(());
        }
        Err(Problem::new(kept.span, format!("{} is no input here that stays in the library. It can be kept by library", kept.text)))
    }

    /// A function that runs one of the program's for a C library: it takes what that is
    /// given out of a message, and puts the result in it.
    // @spec CLIB-031, CLIB-032
    fn c_lent(&self, name: &str, function: &FunctionRef, at: usize, can_fail: bool) -> Read<String> {
        let mut body = String::new();
        let mut inputs = Vec::new();
        // The names here differ from those that the call itself has.
        let mut count = 100 * (at + 1);
        for (input, kind) in &function.params {
            let taken = self.take(kind, &mut body, &mut count, true)?;
            inputs.push(input.as_ref().map_or(taken.clone(), |input| format!("{}: {taken}", input.text)));
        }
        let call = format!("{}{name}({})", if can_fail { "try " } else { "" }, inputs.join(", "));
        body += &match &function.result {
            None => format!("  {call}\n  c_turned(c_call)\n"),
            Some(kind) if matches!(self.crossing(kind)?, (Crossing::Plain(_), false)) => format!("  const c_out = {call}\n  c_turned(c_call)\n  c_put(call: c_call, value: c_out)\n"),
            Some(kind) => return Err(Problem::new(kind.span, "a function that C calls gives a number, a Bool or nothing")),
        };
        Ok(format!("fn(c_asked: CCall) {{\n{}  }}", body.replace("(c_call)", "(c_asked)").replace(" c_call,", " c_asked,")))
    }

    fn put(&self, code: &str, kind: &TypeRef, body: &mut String, depth: usize) -> Read<()> {
        let (crossing, maybe) = self.crossing(kind)?;
        let added = match (crossing, maybe) {
            (Crossing::Plain(_), _) => format!("  c_put(call: c_call, value: {code})\n"),
            (Crossing::Bytes, _) => format!("  c_put_bytes(call: c_call, value: {code})\n"),
            (Crossing::Text, false) => format!("  c_put_text(call: c_call, value: {code})\n"),
            (Crossing::Text, true) => format!("  c_put_maybe(call: c_call, value: {code})\n"),
            (Crossing::Held(..), false) => format!("  c_put_held(call: c_call, value: {code}.it)\n"),
            (Crossing::Held(..), true) => format!("  if {code} is Some(c_it) {{ c_put_held(call: c_call, value: c_it.it) }} else {{ c_put(call: c_call, value: 0) }}\n"),
            (Crossing::Record(_, fields), false) => {
                for field in fields {
                    if let Some(kind) = &field.kind {
                        self.put(&format!("{code}.{}", field.name.text), kind, body, depth)?;
                    }
                }
                String::new()
            }
            (Crossing::Record(_, fields), true) => {
                let own = format!("c_in{depth}");
                let mut inside = format!("  if {code} is Some({own}) {{\n  c_put(call: c_call, value: 1)\n");
                for field in fields {
                    if let Some(kind) = &field.kind {
                        self.put(&format!("{own}.{}", field.name.text), kind, &mut inside, depth + 1)?;
                    }
                }
                inside + "  } else { c_put(call: c_call, value: 0) }\n"
            }
        };
        *body += &added;
        Ok(())
    }

    /// Takes a value out of the answer, piece by piece, and gives the code for it.
    /// What is `lent` is the library's, and only for as long as a function of the program runs.
    fn take(&self, kind: &TypeRef, body: &mut String, count: &mut usize, lent: bool) -> Read<String> {
        let (crossing, maybe) = self.crossing(kind)?;
        *count += 1;
        let own = format!("c_{count}");
        let added = match (crossing, maybe) {
            (Crossing::Plain(name), _) => format!("  const {own}: {name} = c_take(c_call)\n"),
            (Crossing::Bytes, _) => format!("  const {own} = c_take_bytes(c_call)\n"),
            (Crossing::Text, false) => format!("  const {own} = c_take_text(c_call)\n"),
            (Crossing::Text, true) => format!("  const {own} = c_take_maybe(c_call)\n"),
            (Crossing::Held(held, at), false) => format!("  const {own} = {}(it: c_take_held(call: c_call, freed: {}))\n", held.name.text, if lent { -2 } else { self.frees(held, at) }),
            (Crossing::Held(held, at), true) => format!("  const {own} = if c_is_missing(c_call) {{ None }} else {{ Some({}(it: c_take_held(call: c_call, freed: {}))) }}\n", held.name.text, if lent { -2 } else { self.frees(held, at) }),
            (Crossing::Record(name, fields), maybe) => {
                let mut inside = String::new();
                let mut given = Vec::new();
                for field in fields {
                    if let Some(kind) = &field.kind {
                        given.push(format!("{}: {}", field.name.text, self.take(kind, &mut inside, count, lent)?));
                    }
                }
                let made = format!("{name}({})", given.join(", "));
                if maybe {
                    format!("  const {own} = if c_is_missing(c_call) {{ None }} else {{\n{inside}  Some({made})\n  }}\n")
                } else {
                    format!("{inside}  const {own} = {made}\n")
                }
            }
        };
        *body += &added;
        Ok(own)
    }

    /// Where the function stands that frees a held type, after all the shapes.
    fn frees(&self, held: &Held, at: usize) -> i64 {
        if held.freed.as_deref().is_none_or(|by| by == "nobody") { -1 } else { (self.shapes.len() + at) as i64 }
    }
}
