//! The C that calls a library's functions for the program.

use super::*;

pub(super) struct Bridge<'b> {
    pub(super) typings: &'b Typings,
    pub(super) header: &'b Header,
    /// The names of errors that imports ask for.
    pub(super) errors: &'b [String],
}

/// The least and the most that a whole number type of Lidra holds, in C.
pub(super) fn range(name: &str) -> [&'static str; 2] {
    match name {
        "Int8" => ["INT8_MIN", "INT8_MAX"],
        "Int16" => ["INT16_MIN", "INT16_MAX"],
        "Int32" => ["INT32_MIN", "INT32_MAX"],
        "UInt8" => ["0", "UINT8_MAX"],
        "UInt16" => ["0", "UINT16_MAX"],
        "UInt32" => ["0", "UINT32_MAX"],
        "UInt64" => ["0", "UINT64_MAX"],
        _ => ["INT64_MIN", "INT64_MAX"],
    }
}

/// What a pointer points to, without `const`.
pub(super) fn target(c: &str) -> String {
    let c = header::bare(c).0;
    header::bare(c.strip_suffix('*').unwrap_or(c)).0.to_string()
}

impl Bridge<'_> {
    fn field<'f>(&self, fields: &'f [Input], ours: &Param) -> Option<&'f Input> {
        fields.iter().find(|known| is_named(&ours.name.text, &known.name))
    }

    /// Reads the next value of a message into a place of this C type.
    fn read(&self, place: &str, c: &str, of: &TypeRef, what: &str) -> String {
        let Ok((crossing, maybe)) = self.typings.crossing(of) else { return String::new() };
        let c = header::bare(c).0;
        match crossing {
            Crossing::Plain(name) if name.starts_with("Float") => format!("{place} = ({c})lidra_next_real(&in); "),
            Crossing::Plain(name) => format!("LIDRA_WHOLE({}, {c}, {place}, {}, {}) ", if name == "UInt64" { "uint64_t" } else { "int64_t" }, quoted(&format!("{what}:")), quoted(&a(c))),
            Crossing::Text | Crossing::Bytes => format!("{{ int64_t size; {place} = ({c})lidra_next_bytes(&in, &size); if ({place} && {} && strlen((const char *){place}) != (size_t)size) {{ lidra_misfit(out, {}, \"has a zero inside, where a C text ends\"); return; }} }} ", u8::from(matches!(crossing, Crossing::Text)), quoted(what)),
            Crossing::Held(..) => format!("{place} = ({c})(intptr_t)lidra_next(&in); "),
            Crossing::Record(_, fields) => {
                let (at, each) = if c.ends_with('*') { (format!("{place}_it"), target(c)) } else { (place.to_string(), c.to_string()) };
                let theirs = self.header.fields(&each);
                let read: String = fields.iter().filter_map(|field| {
                    let known = self.field(&theirs, field)?;
                    Some(self.read(&format!("{at}.{}", known.name), &known.c, field.kind.as_ref()?, &format!("{what}'s {}", field.name.text)))
                }).collect();
                match (c.ends_with('*'), maybe) {
                    (true, true) => format!("if (lidra_next(&in)) {{ {place} = &{at}; {read}}} "),
                    (true, false) => format!("{place} = &{at}; {read}"),
                    _ => read,
                }
            }
        }
    }

    /// Puts what C gave in the answer.
    fn put(&self, place: &str, c: &str, of: &TypeRef, what: &str) -> String {
        let Ok((crossing, maybe)) = self.typings.crossing(of) else { return String::new() };
        let c = header::bare(c).0;
        let nothing = |shown: &str| format!("if (!{place}) {{ lidra_misfit(out, {}, {}); return; }} ", quoted(what), quoted(&format!("gave nothing, not {}", a(shown))));
        match crossing {
            Crossing::Plain(name) if name.starts_with("Float") => format!("lidra_put_real(out, {place}); "),
            Crossing::Plain("Bool") => format!("lidra_put(out, !!{place}); "),
            Crossing::Plain(name) => {
                let [least, most] = range(name);
                format!("LIDRA_GIVE({place}, {least}, {most}, {}, {}) ", quoted(what), quoted(&a(name)))
            }
            Crossing::Text => format!("if (!lidra_put_text(out, (const char *){place}, {place} ? strlen((const char *){place}) : 0, {maybe}, {})) return; ", quoted(what)),
            Crossing::Bytes => String::new(),
            Crossing::Held(held, _) => format!("{}lidra_put(out, (int64_t)(intptr_t){place}); ", if maybe { String::new() } else { nothing(&held.name.text) }),
            Crossing::Record(name, fields) => {
                let (dot, each) = if c.ends_with('*') { ("->", target(c)) } else { (".", c.to_string()) };
                let theirs = self.header.fields(&each);
                let put: String = fields.iter().filter_map(|field| {
                    let known = self.field(&theirs, field)?;
                    Some(self.put(&format!("{place}{dot}{}", known.name), &known.c, field.kind.as_ref()?, &format!("{what}'s {}", field.name.text)))
                }).collect();
                match (dot, maybe) {
                    ("->", true) => format!("if (!{place}) lidra_put(out, 0); else {{ lidra_put(out, 1); {put}}} "),
                    ("->", false) => nothing(name) + &put,
                    _ => put,
                }
            }
        }
    }

    /// The function that frees something, by its name in C, and what it takes.
    fn frees(&self, by: Option<&str>, place: &str) -> String {
        match by {
            None | Some("nobody") => String::new(),
            Some(by) => match self.header.function(by).and_then(|function| Some((&function.name, function.inputs.first()?))) {
                Some((name, input)) => format!("{name}(({})(intptr_t){place}); ", input.c),
                None => format!("{by}((void *)(intptr_t){place}); "),
            },
        }
    }

    /// Every function that some shape has C given: its shape and input by their places,
    /// what the shape says of it, and its type in C.
    fn given(&self) -> Vec<(usize, usize, &Given, &Input)> {
        let mut all = Vec::new();
        for (at, shape) in self.typings.shapes.iter().enumerate() {
            let Some(function) = self.header.function(shape.theirs.as_ref().unwrap_or(&shape.name.text)) else { continue };
            let inputs = function.inputs.iter().skip(usize::from(shape.on.is_some()));
            all.extend(shape.params.iter().zip(inputs).enumerate().filter_map(|(place, (param, input))| Some((at, place, param.given.as_ref()?, input))));
        }
        all
    }

    /// The C functions that stand for the program's in one input: 64 that say which they
    /// are, and what they share.
    // @spec CLIB-030, CLIB-031, CLIB-032, CLIB-035, CLIB-039
    fn stands(&self, which: usize, shape: &Shape, param: &ShapeParam, given: &Given, c: &str) -> String {
        let (Some((gives, inputs)), TypeRefKind::Function(function)) = (self.header.given(c), &param.kind.kind) else { return String::new() };
        let what = format!("{}'s {}", shape.name.text, param.name.text);
        let takes: Vec<String> = inputs.iter().enumerate().map(|(at, c)| format!("__typeof__({c}) a{at}")).collect();
        let (with, names) = (|first: &str| [&[first.to_string()][..], &takes].concat().join(", "), (0..inputs.len()).map(|at| format!(", a{at}")).collect::<String>());
        let mut puts = String::new();
        for (at, (input, c)) in given.inputs.iter().zip(&inputs).enumerate().filter(|(_, (input, _))| input.fixed.is_none()) {
            let what = input.name.as_ref().map_or(format!("{what}: its input {}", at + 1), |name| format!("{what}: {}", name.text));
            puts += &match (self.typings.crossing(&input.kind), given.count_of(at)) {
                (Ok((Crossing::Bytes, _)), Some(count)) => format!("if ((int64_t)a{count} < 0 || (!a{at} && a{count})) {{ lidra_misfit(out, {}, \"has a count that cannot be\"); return; }} lidra_put_bytes(out, (const void *)a{at}, (int64_t)a{count}); ", quoted(&what)),
                _ => self.put(&format!("a{at}"), c, &input.kind, &what),
            };
        }
        let how = if given.fails.is_some() { 3 } else { 2 };
        let mut code = format!("static void lidra_give_{which}({}) {{ {puts}}} ", with("lidra_answer *out"));
        let starts = format!("lidra_answer its = {{0}}; lidra_starts(&its, {which}, at, {how}, {}); if (!*(int64_t *)its.at) lidra_give_{which}(&its{names}); char *back = lidra_asked(&its, {how}); ", quoted(&what));
        let result = function.result.as_ref();
        if let Some(result) = result {
            code += &format!("static void lidra_back_{which}(const char *in, lidra_answer *out, __typeof__({gives}) *to) {{ {}}} ", self.read("*to", &gives, result, &format!("{what} gave")));
            let failed = given.fails.as_ref().map_or("memset(&result, 0, sizeof result)".to_string(), |value| format!("result = ({value})"));
            code += &format!("static __typeof__({gives}) lidra_run_{which}({}) {{ __typeof__({gives}) result, made; {failed}; {starts}if (back) {{ its.size = 0; lidra_back_{which}(back + 8, &its, &made); if (its.size) lidra_lose(&its, {how}); else result = made; }} free(back); free(its.at); return result; }}\n", with("int at"));
        } else {
            code += &format!("static void lidra_run_{which}({}) {{ {starts}free(back); free(its.at); }}\n", with("int at"));
        }
        code += &format!("#define LIDRA_ONE(n) static __typeof__({gives}) lidra_stand_{which}_##n({}) {{ {}lidra_run_{which}(n{names}); }}\nLIDRA_64(LIDRA_ONE)\n#undef LIDRA_ONE\n", if takes.is_empty() { "void".into() } else { takes.join(", ") }, if result.is_some() { "return " } else { "" });
        code + &format!("#define LIDRA_ONE(n) lidra_stand_{which}_##n,\nstatic const __typeof__({}) lidra_stands_{which}[] = {{ LIDRA_64(LIDRA_ONE) }};\n#undef LIDRA_ONE\n", header::bare(c).0)
    }

    /// The body of one shape's function, on one line.
    // @spec CLIB-003, CLIB-005, CLIB-007, CLIB-008, CLIB-009, CLIB-011, CLIB-034, CLIB-038
    fn shape(&self, place: usize, shape: &Shape) -> String {
        let name = shape.theirs.as_ref().unwrap_or(&shape.name.text);
        let Some(function) = self.header.function(name) else { return String::new() };
        let shown = &shape.name.text;
        let mut code = String::new();
        let mut given = Vec::new();
        let declare = |code: &mut String, c: &str, place: &str, of: &TypeRef| {
            let c = header::bare(c).0;
            *code += &format!("{c} {place}; memset(&{place}, 0, sizeof {place}); ");
            if let (true, Ok((Crossing::Record(..), _))) = (c.ends_with('*'), self.typings.crossing(of)) {
                *code += &format!("{} {place}_it; memset(&{place}_it, 0, sizeof {place}_it); ", target(c));
            }
        };
        // Which of all the given functions are this shape's.
        let all = self.given();
        let lends: Vec<(usize, &Given, &ShapeParam)> = all.iter().enumerate().filter(|(_, (at, ..))| *at == place).map(|(which, (_, input, given, _))| (which, *given, &shape.params[*input])).collect();
        for (which, _, param) in &lends {
            code += &format!("int f_{} = lidra_lend({which}, lidra_next(&in)); ", param.name.text);
        }
        for (_, _, param) in &lends {
            code += &format!("if (f_{} < 0) {{ lidra_misfit(out, {}, \"the library already holds 64 functions for it\"); return; }} ", param.name.text, quoted(&format!("{shown}'s {}:", param.name.text)));
        }
        let mut inputs = function.inputs.iter();
        if let (Some(on), Some(input)) = (&shape.on, shape.on.as_ref().and_then(|_| inputs.next())) {
            let of = TypeRef { span: on.span, kind: crate::compiler::ast::tree::TypeRefKind::Named { name: on.text.clone(), inside: vec![] } };
            declare(&mut code, &input.c, "v_self", &of);
            code += &self.read("v_self", &input.c, &of, shown);
            given.push("v_self".to_string());
        }
        // What the program gives, in the order of the shape.
        let pairs: Vec<(&ShapeParam, &Input)> = shape.params.iter().zip(inputs).collect();
        for (param, input) in &pairs {
            let place = format!("v_{}", param.name.text);
            if param.fixed == Some(Fixed::Room) {
                code += &format!("int64_t room = lidra_next(&in); if (room < 0) {{ lidra_misfit(out, {}, \"has a room below 0\"); return; }} ", quoted(shown));
            } else if param.fixed.is_none() && !param.out && param.given.is_none() {
                declare(&mut code, &input.c, &place, &param.kind);
                code += &self.read(&place, &input.c, &param.kind, &format!("{shown}'s {}", param.name.text));
            }
        }
        let out = pairs.iter().find(|(param, _)| param.out);
        let mut used = "room".to_string();
        for (param, input) in &pairs {
            let place = format!("v_{}", param.name.text);
            let narrow = |code: &mut String, c: &str, value: &str| {
                let c = header::bare(c).0;
                *code += &format!("{c} {place} = ({c})({value}); if ((int64_t){place} != (int64_t)({value})) {{ lidra_misfit(out, {}, {}); return; }} ", quoted(&format!("{shown}'s {}:", param.name.text)), quoted(&format!("that much does not fit {}", a(c))));
            };
            if let Some((which, ..)) = lends.iter().find(|(_, _, lent)| lent.name == param.name) {
                given.push(format!("lidra_stands_{which}[f_{}]", param.name.text));
                continue;
            }
            given.push(match &param.fixed {
                Some(Fixed::Code(value)) => value.clone(),
                Some(Fixed::Nothing) => "0".into(),
                Some(Fixed::CountOf(of)) => {
                    narrow(&mut code, &input.c, &format!("(v_{of} ? ((const int64_t *)v_{of})[-1] : 0)"));
                    place
                }
                Some(Fixed::Room) if input.c.contains('*') => {
                    narrow(&mut code, &target(&input.c), "room");
                    used = format!("(int64_t){place}");
                    format!("&{place}")
                }
                Some(Fixed::Room) => {
                    narrow(&mut code, &input.c, "room");
                    place
                }
                None if param.out && has_room(shape) && !matches!(self.header.kind(&input.c), Kind::Pointer(..)) => {
                    code += &format!("__attribute__((cleanup(lidra_drop))) char *{place} = calloc(room + 1, 1); if (!{place}) {{ lidra_misfit(out, {}, \"has more room than this machine\"); return; }} ", quoted(shown));
                    format!("(void *){place}")
                }
                None if param.out => {
                    declare(&mut code, &target(&input.c), &place, &param.kind);
                    format!("&{place}")
                }
                None => place,
            });
        }
        let call = format!("{}({})", function.name, given.join(", "));
        let gives = self.header.kind(&function.gives);
        if gives == Kind::Nothing {
            code += &format!("{call}; ");
        } else {
            code += &format!("{} result = {call}; ", header::bare(&function.gives).0);
        }
        let keeps = |late: bool| lends.iter().filter_map(move |(which, given, param)| {
            let kept = &given.kept.as_ref()?.text;
            let is_late = shape.params.iter().any(|param| param.out && param.name.text == *kept);
            let by = if kept == "library" && !shape.params.iter().any(|param| param.name.text == *kept) { "0".into() } else { format!("(intptr_t)v_{kept}") };
            (late == is_late).then(|| format!("lidra_keep({which}, f_{}, {by}); ", param.name.text))
        }).collect::<String>();
        code += &keeps(false);
        // What a call made that fails for a function of the program is of use to nobody.
        let unmade = |kind: &TypeRef, freed: Option<&str>, place: &str| {
            let by = match self.typings.crossing(kind) {
                Ok((Crossing::Held(held, _), _)) => held.freed.as_deref(),
                _ => freed,
            };
            let frees = self.frees(by, place);
            if frees.is_empty() { frees } else { format!("if ({place}) {{ {frees}}} ") }
        };
        if !all.is_empty() {
            let undo = match (out, &shape.result) {
                (Some((param, _)), _) if !has_room(shape) => unmade(&param.kind, param.freed.as_deref(), &format!("v_{}", param.name.text)),
                (None, Some(result)) => unmade(result, shape.freed.as_deref(), "result"),
                _ => String::new(),
            };
            code += &format!("if (lidra_failed(out)) {{ {undo}return; }} ");
        }
        if let Some(fails) = shape.fails.as_ref().filter(|_| gives != Kind::Nothing) {
            code += &self.failed(fails, shown, &gives, out);
        }
        code += &keeps(true);
        code + &self.answer(shape, function, &gives, out, used, shown)
    }

    /// The C that tells the program that the library gave an error.
    fn failed(&self, fails: &Fails, shown: &str, gives: &Kind, out: Option<&(&ShapeParam, &Input)>) -> String {
        let mut code = String::new();
        let any = fails.values.iter().map(|value| format!("result == ({value})")).collect::<Vec<_>>().join(" || ");
        code += &format!("if ({}({any})) {{ ", if fails.unless { "!" } else { "" });
        let is_number = matches!(gives, Kind::Number(_) | Kind::Bool);
        code += "const char *name = \"\", *said = 0; char number[40], plain[200]; ";
        if is_number {
            code += "snprintf(number, sizeof number, \"%lld\", (long long)result); ";
            for error in self.errors.iter().filter(|error| error.starts_with(|first: char| first.is_ascii_alphabetic() || first == '_')) {
                code += &format!("if (result == ({error})) name = {}; ", quoted(error));
            }
        } else {
            code += "strcpy(number, \"0\"); ";
        }
        code += &format!("snprintf(plain, sizeof plain, \"%s gave %s\", {}, {}); ", quoted(shown), if is_number { "number" } else { "\"nothing\"" });
        if let Some((says, of)) = &fails.says {
            let says = self.header.function(says).map_or(says, |function| &function.name);
            code += &format!("said = (const char *){says}({}); if (said && !lidra_is_text(said, strlen(said))) said = 0; ", of.iter().map(|of| format!("v_{of}")).collect::<Vec<_>>().join(", "));
        }
        code += "lidra_fail(out, name, number, said && *said ? said : plain); ";
        if let Some((param, _)) = out {
            if let Ok((Crossing::Held(held, _), _)) = self.typings.crossing(&param.kind) {
                let place = format!("v_{}", param.name.text);
                let frees = self.frees(held.freed.as_deref(), &place);
                if !frees.is_empty() {
                    code += &format!("if ({place}) {{ {frees}}} ");
                }
            }
        }
        code += "return; } ";
        code
    }

    /// The C that puts what the library gave in the answer, and frees it.
    fn answer(&self, shape: &Shape, function: &Function, gives: &Kind, out: Option<&(&ShapeParam, &Input)>, used: String, shown: &str) -> String {
        let mut code = String::new();
        if let Some((param, input)) = out {
            let place = format!("v_{}", param.name.text);
            let what = shown.to_string();
            let filled = has_room(shape) && !matches!(self.header.kind(&input.c), Kind::Pointer(..));
            match self.typings.crossing(&param.kind) {
                Ok((Crossing::Bytes, _)) if filled => {
                    // A result that is no error may say how much was used.
                    let says = shape.fails.as_ref().is_none_or(|fails| !fails.unless) && matches!(gives, Kind::Number(_));
                    let used = if says && used == "room" { "(int64_t)result".to_string() } else { used };
                    code += &format!("int64_t used = {used}; if (used < 0 || used > room) used = room; lidra_put_bytes(out, {place}, used); ");
                }
                Ok((Crossing::Text, _)) if filled => code += &format!("if (!lidra_put_text(out, {place}, strlen({place}), false, {})) return; ", quoted(shown)),
                _ => {
                    code += &self.put(&place, &target(&input.c), &param.kind, &what);
                    if param.freed.is_some() {
                        code += &self.frees(param.freed.as_deref(), &place);
                    }
                }
            }
        } else if let Some(result) = &shape.result {
            code += &self.put("result", &function.gives, result, shown);
            if shape.freed.is_some() {
                code += &self.frees(shape.freed.as_deref(), "result");
            }
        }
        code
    }

    // @spec CLIB-022
    pub(super) fn text(&self, include: &str) -> String {
        let mut text = format!("{BRIDGE}\n{include}\n");
        let given = self.given();
        if !given.is_empty() {
            text += &format!("#define LIDRA_GIVEN {}\n#line 1 \"lidra-given\"\n{GIVEN}\n", given.len());
        }
        for (which, (at, input, given, theirs)) in given.iter().enumerate() {
            let shape = &self.typings.shapes[*at];
            let stands: String = self.stands(which, shape, &shape.params[*input], given, &theirs.c).split_inclusive('\n').map(|line| format!("#line {} \"lidra-shape\"\n{line}", at + 1)).collect();
            text += &stands;
        }
        for (at, shape) in self.typings.shapes.iter().enumerate() {
            text += &format!("#line {} \"lidra-shape\"\nstatic void lidra_shape_{at}(const char *in, lidra_answer *out) {{ {}}}\n", at + 1, self.shape(at, shape));
        }
        let count = self.typings.shapes.len();
        text += "#line 1 \"lidra-bridge\"\nvoid lidra_entry(const char *in, char **answer, int64_t *size) {\n  lidra_answer made = {0};\n  lidra_put(&made, 0);\n";
        if !given.is_empty() {
            text += "  lidra_running own = {.below = lidra_here};\n  lidra_here = &own;\n";
        }
        text += "  switch (lidra_next(&in)) {\n";
        for at in 0..count {
            text += &format!("  case {at}: lidra_shape_{at}(in, &made); break;\n");
        }
        for (at, held) in self.typings.held.iter().enumerate() {
            let frees = self.frees(held.freed.as_deref(), "it");
            let let_go = if given.is_empty() { "" } else { "lidra_let_go(0, it); " };
            text += &format!("  case {}: {{ intptr_t it = lidra_next(&in); {frees}{let_go}break; }}\n", count + at);
        }
        text += "  }\n";
        if !given.is_empty() {
            text += "  lidra_over(&own, &made);\n";
        }
        text + "  *answer = made.at;\n  *size = made.size;\n}\n"
    }
}

pub(super) fn quoted(text: &str) -> String {
    crate::shared::names::letters(text)
}
