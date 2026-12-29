//! What compares, orders, hashes and shows values.

use super::*;

fn mixed(hash: Code, of: Code) -> Code {
    call!("mixed", hash.by(By::Mix, of))
}

fn say(to: impl Into<Code>, words: impl AsRef<[u8]>) -> Code {
    call!("text_say", to.into(), letters(words))
}

impl Shapes<'_> {
    // @spec EXPR-050, DATA-005
    pub(super) fn same(&mut self, of: &Type) -> Item {
        let known = self.world.known;
        let plain = || vec![give(name("a").is("b"))];
        let body = match of {
            Type::Nothing | Type::Never | Type::Wrong => vec![give(true)],
            Type::Bool | Type::Num(_) if *of != Type::DECIMAL => plain(),
            Type::Num(_) => vec![give(call!("equals", "a", "b"))],
            Type::Text => vec![give(call!("text_same", "a", "b"))],
            Type::Made(id, _) if *id == known.bytes => vec![give(call!("text_same", "a", "b"))],
            Type::Made(id, inside) if *id == known.option => {
                let inner = call!(format!("same_{}", self.name(&inside[0])), name("a").part("value"), name("b").part("value"));
                vec![give(name("a").part("has").is(name("b").part("has")).and(name("a").part("has").not().or(inner)))]
            }
            Type::Made(id, inside) if *id == known.list => vec![give(call!(self.native("list_same", inside), "a", "b"))],
            Type::Made(id, inside) if *id == known.map || *id == known.set => vec![give(call!(self.native("map_same", inside), "a", "b"))],
            Type::Made(..) => self.same_parts(of),
            // @spec VIEW-088
            Type::Function(_) => vec![give(call!("same_function", "a", "b"))],
            _ => plain(),
        };
        self.small(Some(Of::Bool), of, &["a", "b"], body)
    }

    /// Compares two records or cases part by part.
    fn same_parts(&mut self, of: &Type) -> Vec<Line> {
        let parts = self.parts(of);
        let plain = self.is_plain(of);
        let is_cases = matches!(&self.world.types[made_id(of)].kind, TypeKind::Cases(_));
        if parts.is_empty() || plain && is_cases {
            return vec![give(name("a").is("b"))];
        }
        let each = |shapes: &mut Self, fields: &[Field], a: Code, b: Code| -> Vec<Line> {
            let one = |(at, field): (usize, &Field)| {
                let [a, b] = [&a, &b].map(|side| side.clone().field(plain, format!("f{at}")));
                when(call!(format!("same_{}", shapes.name(&field.of)), a, b).not(), vec![give(false)])
            };
            fields.iter().enumerate().map(one).collect()
        };
        let mut body = if plain { vec![] } else { vec![when(name("a").is("b"), vec![give(true)])] };
        if is_cases {
            body.push(when(name("a").through("tag").by(By::Differs, name("b").through("tag")), vec![give(false)]));
            let mut arms = Vec::new();
            for (case, fields) in parts.iter().enumerate().filter(|(_, fields)| !fields.is_empty()) {
                let own = whole(self.case(of, case));
                arms.push((case, each(self, fields, name("a").cast(own.clone()), name("b").cast(own))));
            }
            body.push(Line::Switch { on: name("a").through("tag"), arms, other: None });
        } else {
            body.extend(each(self, &parts[0], name("a"), name("b")));
        }
        body.push(give(true));
        body
    }

    // @spec TIME-002
    fn order_parts(&mut self, of: &Type) -> Vec<Line> {
        let plain = self.is_plain(of);
        let mut body = vec![later("order", Of::Small)];
        for (at, field) in self.parts(of).concat().iter().enumerate() {
            let [a, b] = ["a", "b"].map(|side| name(side).field(plain, format!("f{at}")));
            body.push(set("order", call!(format!("order_{}", self.name(&field.of)), a, b)));
            body.push(when("order", vec![give("order")]));
        }
        body.push(give(0));
        body
    }

    // @spec EXPR-051
    pub(super) fn order(&mut self, of: &Type) -> Item {
        let body = match of {
            Type::Text => vec![give(call!("text_order", "a", "b"))],
            Type::Num(Num::Decimal) => vec![give(call!("decimal_order", "a", "b"))],
            // A date or a time, which its largest part comes first in.
            Type::Made(..) => self.order_parts(of),
            _ => vec![give(name("a").more("b").minus(name("a").less("b")))],
        };
        self.small(Some(Of::Small), of, &["a", "b"], body)
    }

    pub(super) fn hash(&mut self, of: &Type) -> Item {
        let known = self.world.known;
        let it = || name("it");
        let number = |code: Code| code.cast(Of::UInt);
        let body = match of {
            Type::Num(Num::Decimal) => {
                let high = number(it().part("digits").by(By::Right, 64));
                let power = number(it().part("power")).by(By::Left, 40);
                let minus = number(it().part("minus")).by(By::Left, 63);
                vec![give(mixed(number(it().part("digits")), call!("mixed", high.by(By::Mix, power).by(By::Mix, minus))))]
            }
            Type::Bool | Type::Num(_) => vec![give(call!("mixed", number(it())))],
            Type::Text => vec![give(call!("text_hash", it()))],
            Type::Made(id, _) if *id == known.bytes => vec![give(call!("text_hash", it()))],
            Type::Made(id, inside) if *id == known.option => {
                let inner = call!(format!("hash_{}", self.name(&inside[0])), it().part("value"));
                vec![give(it().part("has").choose(mixed(Code::from(1), inner), 1))]
            }
            Type::Made(id, inside) if *id == known.list => vec![give(call!(self.native("list_hash", inside), it()))],
            Type::Made(id, inside) if *id == known.map || *id == known.set => vec![give(call!(self.native("map_hash", inside), it()))],
            Type::Made(id, _) => {
                let parts = self.parts(of);
                let plain = self.is_plain(of);
                let each = |shapes: &mut Self, fields: &[Field], from: Code| -> Vec<Line> {
                    let one = |(at, field): (usize, &Field)| set("hash", mixed(name("hash"), call!(format!("hash_{}", shapes.name(&field.of)), from.clone().field(plain, format!("f{at}")))));
                    fields.iter().enumerate().map(one).collect()
                };
                if let TypeKind::Record(_) = self.world.types[*id].kind {
                    let mut body = vec![let_("hash", Of::UInt, 7)];
                    body.extend(each(self, &parts[0], it()));
                    body.push(give("hash"));
                    body
                } else if plain || parts.is_empty() {
                    vec![give(call!("mixed", number(it())))]
                } else {
                    let mut arms = Vec::new();
                    for (case, fields) in parts.iter().enumerate().filter(|(_, fields)| !fields.is_empty()) {
                        let from = it().cast(whole(self.case(of, case)));
                        arms.push((case, each(self, fields, from)));
                    }
                    vec![let_("hash", Of::UInt, call!("mixed", it().through("tag"))), Line::Switch { on: it().through("tag"), arms, other: None }, give("hash")]
                }
            }
            _ => vec![give(0)],
        };
        self.small(Some(Of::UInt), of, &["it"], body)
    }

    /// Writes a value the way Lidra code would.
    // @spec TOOL-012
    pub(super) fn show(&mut self, of: &Type) -> Item {
        let known = self.world.known;
        let it = || name("it");
        let says = |words: &str| vec![give(say("to", words))];
        let body = match of {
            Type::Nothing | Type::Never | Type::Wrong => says("nothing"),
            Type::Bool => vec![give(call!("text_say", "to", it().choose(letters("true"), letters("false"))))],
            Type::Num(Num::Decimal) => vec![give(call!("text_add_decimal", "to", it()))],
            Type::Num(num) if num.is_float() => vec![give(call!("text_add_float", "to", it(), *num == Num::Float32))],
            Type::Num(Num::UInt64) => vec![give(call!("text_add_uint", "to", it()))],
            Type::Num(_) => vec![give(call!("text_add_int", "to", it()))],
            Type::Text => vec![give(call!("text_quote", "to", it()))],
            Type::Function(_) => says("a function"),
            Type::Error(_) | Type::AnyError => vec![give(Code::CallAt { at: it().through("kind").through("show").into(), gives: Some(native("text")), takes: vec![native("text"), native("error")], given: vec![name("to"), it()] })],
            Type::Made(id, inside) if *id == known.option => {
                let inner = call!(format!("show_{}", self.name(&inside[0])), say("to", "Some("), it().part("value"));
                vec![when(it().part("has").not(), says("None")), give(say(inner, ")"))]
            }
            Type::Made(id, inside) if *id == known.list => vec![give(call!(self.native("list_show", inside), "to", it()))],
            Type::Made(id, inside) if *id == known.pool => {
                self.pool_parts(&inside[0]);
                vec![give(call!(self.native("pool_show", inside), "to", it()))]
            }
            Type::Made(id, _) if *id == known.reference => {
                let renewed = set("to", call!("text_add_int", say("to", "."), it().part("f1")));
                vec![set("to", call!("text_add_int", say("to", "Ref("), it().part("f0").plus(1))), when(it().part("f1").by(By::Differs, 1), vec![renewed]), give(say("to", ")"))]
            }
            Type::Made(id, inside) if *id == known.map => vec![give(call!(self.native("map_show", inside), "to", it()))],
            Type::Made(id, inside) if *id == known.set => vec![give(call!(self.native("set_show", &[inside[0].clone(), Type::Nothing]), "to", it()))],
            Type::Made(id, _) => {
                let parts = self.parts(of);
                let plain = self.is_plain(of);
                let info = &self.world.types[*id];
                match &info.kind {
                    TypeKind::Record(_) => {
                        let mut body = self.show_parts(&info.name, &parts[0], |at| it().field(plain, format!("f{at}")));
                        body.push(give("to"));
                        body
                    }
                    TypeKind::Cases(cases) => {
                        let mut arms = Vec::new();
                        for (case, fields) in parts.iter().enumerate() {
                            let own = whole(self.case(of, case));
                            arms.push((case, self.show_parts(&cases[case].name, fields, |at| it().cast(own.clone()).through(format!("f{at}")))));
                        }
                        vec![Line::Switch { on: it().tag(plain), arms, other: None }, give("to")]
                    }
                    _ => says(&format!("a {}", info.name)),
                }
            }
            _ => says("something"),
        };
        self.small(Some(native("text")), of, &["to", "it"], body)
    }

    /// Writes `Name(first: 1, second: 2)`, or `Name(1)` when it holds one thing.
    pub fn show_parts(&mut self, own: &str, fields: &[Field], from: impl Fn(usize) -> Code) -> Vec<Line> {
        if fields.is_empty() {
            return vec![set("to", say("to", own))];
        }
        let mut body = Vec::new();
        let mut before = format!("{own}(");
        for (at, field) in fields.iter().enumerate() {
            if fields.len() > 1 {
                before += &format!("{}: ", field.name);
            }
            body.push(set("to", call!(format!("show_{}", self.name(&field.of)), say("to", &before), from(at))));
            before = ", ".into();
        }
        body.push(set("to", say("to", ")")));
        body
    }
}
