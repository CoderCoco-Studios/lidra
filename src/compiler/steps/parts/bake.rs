//! Consts that are worked out while building: what writes a value down in the program that
//! works it out, and what makes the value part of the finished one.

use super::*;

/// The words that a value was written down in, one after the other.
pub type Words<'t> = std::str::SplitAsciiWhitespace<'t>;

fn text() -> Of {
    native("text")
}

/// Adds a number to what is written.
fn number(to: Code, value: impl Into<Code>) -> Code {
    call!("bake_int", to, value.into())
}

impl Shapes<'_> {
    /// Writes a value down in words. A counted one is told as an item of its own first, and
    /// is written as that item's number.
    // @spec LANG-054
    pub(super) fn bake(&mut self, of: &Type) -> Item {
        let own = self.of(of);
        let it = || name("it");
        let to = || name("to");
        let body = match self.layout(of) {
            Layout::Bool | Layout::Tag => vec![give(number(to(), it()))],
            Layout::Number(num) => vec![give(match num {
                Num::Decimal => call!("bake_decimal", to(), it()),
                Num::Float | Num::Float32 => call!("bake_double", to(), it()),
                Num::UInt64 => call!("bake_uint", to(), it()),
                _ => number(to(), it()),
            })],
            Layout::Text => vec![give(call!("bake_letters", to(), it()))],
            Layout::Range => vec![give(number(number(number(to(), it().part("from")), it().part("end")), it().part("whole")))],
            Layout::Option(inner) => {
                let bakes = format!("bake_{}", self.name(&inner));
                vec![set(to(), number(to(), it().part("has"))), when(it().part("has").not(), vec![give(to())]), give(call!(bakes, to(), it().part("value")))]
            }
            Layout::Record { plain: true, fields } => {
                let mut body = self.bake_fields("to", &fields, |part| it().part(part));
                body.push(give(to()));
                body
            }
            Layout::Record { fields, .. } => {
                let holds = self.bake_fields("holds", &fields, |part| it().through(part));
                item(self.name(of), holds)
            }
            Layout::List(inner) => {
                let bakes = format!("bake_{}", self.name(&inner));
                let each = count("i", it().through("count"), vec![set("holds", call!(bakes, "holds", it().through("items").item("i")))]);
                item(self.name(of), vec![set("holds", number(name("holds"), it().through("count"))), each])
            }
            Layout::Map(key, value) => {
                let [key, value] = [key, value].map(|of| format!("bake_{}", self.name(&of)));
                let entry = || it().through("entries").item("i");
                let counts = ["count", "used", "slots"].into_iter().fold(name("holds"), |to, part| number(to, it().through(part)));
                let holds = vec![
                    set("holds", counts),
                    count("i", it().through("slots"), vec![set("holds", number(name("holds"), it().through("index").item("i")))]),
                    count(
                        "i",
                        it().through("used"),
                        vec![
                            set("holds", number(call!("bake_uint", "holds", entry().part("hash")), entry().part("live"))),
                            when(entry().part("live"), vec![set("holds", call!(key, "holds", entry().part("key"))), set("holds", call!(value, "holds", entry().part("value")))]),
                        ],
                    ),
                ];
                item(self.name(of), holds)
            }
            Layout::Cases(cases) => {
                let whole_name = self.name(of);
                let mut arms = Vec::new();
                for (case, fields) in cases.iter().enumerate().filter(|(_, fields)| !fields.is_empty()) {
                    let own = self.case(of, case);
                    let mut holds = vec![set("holds", number(name("holds"), case))];
                    holds.extend(self.bake_fields("holds", fields, |part| it().cast(whole(&own)).through(part)));
                    arms.push((case, item(whole_name.clone(), holds)));
                }
                vec![set(to(), number(to(), it().through("tag"))), Line::Switch { on: it().through("tag"), arms, other: None }, give(to())]
            }
            Layout::Error => {
                let mut body = Vec::new();
                for id in 0..self.world.errors.len() {
                    let own = self.error(id);
                    let fields = self.world.errors[id].fields.clone();
                    let mut lines = vec![set(to(), number(to(), id))];
                    if fields.is_empty() {
                        lines.push(give(to()));
                    } else {
                        let holds = self.bake_fields("holds", &fields, |part| it().cast(whole(&own)).through(part));
                        lines.extend(item(format!("!{id}"), holds));
                    }
                    body.push(when(it().through("kind").is(name(format!("{own}_kind")).place()), lines));
                }
                body.push(give(to()));
                body
            }
            Layout::Nothing | Layout::Function | Layout::Lent(_) | Layout::Native { .. } => vec![give(to())],
        };
        Item::Function(Function::new(Some(text()), vec![(text(), "to".into()), (own, "it".into())], body))
    }

    fn bake_fields(&mut self, to: &str, fields: &[Field], from: impl Fn(String) -> Code) -> Vec<Line> {
        fields.iter().enumerate().map(|(at, field)| set(to, call!(format!("bake_{}", self.name(&field.of)), to, from(format!("f{at}"))))).collect()
    }

    /// Makes a value that was written down part of the program, with what it holds. Gives
    /// what it is there.
    pub fn baked(&mut self, of: &Type, words: &mut Words) -> Option<Code> {
        let own = self.of(of);
        let item = |words: &mut Words| Some(name(format!("baked{}", words.next()?)).place().cast(own.clone()));
        Some(match self.layout(of) {
            Layout::Bool => Code::Bool(words.next()? == "1"),
            Layout::Tag => Code::Number(words.next()?.parse().ok()?, None),
            Layout::Number(Num::Decimal) => {
                let (high, low): (u128, u128) = (words.next()?.parse().ok()?, words.next()?.parse().ok()?);
                Code::Decimal { digits: high << 64 | low, power: words.next()?.parse().ok()?, minus: words.next()? == "1" }
            }
            Layout::Number(num) if num.is_float() => {
                let number = f64::from_bits(words.next()?.parse().ok()?);
                Code::Float { digits: format!("{number:e}"), single: num == Num::Float32 }
            }
            Layout::Number(num) => Code::Number(words.next()?.parse().ok()?, (num == Num::Int).then_some(Of::Int)),
            Layout::Text | Layout::List(_) | Layout::Map(..) | Layout::Record { plain: false, .. } => item(words)?,
            Layout::Range => {
                let mut number = || Some(Code::Number(words.next()?.parse().ok()?, Some(Of::Int)));
                made(own, vec![number()?, number()?, Code::Bool(words.next()? == "1")])
            }
            Layout::Option(inner) => {
                if words.next()? == "1" { made(own, vec![true.into(), self.baked(&inner, words)?]) } else { Code::Empty(own) }
            }
            Layout::Record { fields, .. } => {
                let parts = self.baked_fields(&fields, words)?;
                made(own, parts.into_iter().map(|(_, value)| value).collect())
            }
            Layout::Cases(cases) => {
                let case: usize = words.next()?.parse().ok()?;
                if cases[case].is_empty() { name(self.case(of, case)).place() } else { item(words)? }
            }
            Layout::Error => {
                let id: usize = words.next()?.parse().ok()?;
                if self.world.errors[id].fields.is_empty() { name(format!("{}_only", self.error(id))).place().cast(own) } else { item(words)? }
            }
            Layout::Nothing | Layout::Function | Layout::Lent(_) | Layout::Native { .. } => Code::Empty(own),
        })
    }

    fn baked_fields(&mut self, fields: &[Field], words: &mut Words) -> Option<Vec<(Of, Code)>> {
        fields.iter().map(|field| Some((self.of(&field.of), self.baked(&field.of, words)?))).collect()
    }

    /// The same for an item that the value holds, by its number.
    pub fn baked_item(&mut self, number: &str, of: &str, words: &mut Words) -> Option<()> {
        let head = (Of::Native("head"), Code::Empty(Of::Native("head")));
        let item = format!("baked{number}");
        if let Some(id) = of.strip_prefix('!') {
            let id: usize = id.parse().ok()?;
            let (own, fields) = (self.error(id), self.world.errors[id].fields.clone());
            let base = made(Of::Native("error"), vec![head.1, name(format!("{own}_kind")).place()]);
            let parts = [(Of::Native("error"), base)].into_iter().chain(self.baked_fields(&fields, words)?).collect();
            self.items.insert(item, Item::Standing(parts));
            return Some(());
        }
        let of = self.plain(self.named.get(of)?.first()?);
        let count = |count: usize| (Of::Int, Code::Number(count as i128, Some(Of::Int)));
        let parts = match self.layout(&of) {
            Layout::Text => {
                let letters = words.next().unwrap_or_default();
                let bytes = (0..letters.len() / 2).map(|at| u8::from_str_radix(&letters[at * 2..at * 2 + 2], 16).ok()).collect::<Option<_>>()?;
                self.items.insert(item, Item::Text(bytes));
                return Some(());
            }
            Layout::List(inner) => {
                let size: usize = words.next()?.parse().ok()?;
                let values = (0..size).map(|_| self.baked(&inner, words)).collect::<Option<_>>()?;
                vec![head, count(size), count(size), row(self.of(&inner), values)]
            }
            Layout::Map(key, value) => {
                let mut number = || words.next()?.parse::<usize>().ok();
                let (size, used, slots) = (number()?, number()?, number()?);
                let places = (0..slots).map(|_| Some(Code::Number(words.next()?.parse().ok()?, Some(Of::Int)))).collect::<Option<_>>()?;
                let entry = Of::Whole(self.entry(&key, &value));
                let mut entries = Vec::new();
                for _ in 0..used {
                    let hash = Code::Number(words.next()?.parse().ok()?, Some(Of::UInt));
                    let live = words.next()? == "1";
                    let mut parts = vec![hash, live.into()];
                    if live {
                        parts.extend([self.baked(&key, words)?, self.baked(&value, words)?]);
                    }
                    entries.push(made(entry.clone(), parts));
                }
                let [index, all] = ["index", "entries"].map(|part| format!("{item}_{part}"));
                self.items.insert(index.clone(), Item::Standing(vec![row(Of::Int, places)]));
                self.items.insert(all.clone(), Item::Standing(vec![row(entry.clone(), entries)]));
                let at = |part: String, of: Of| (of.clone().at(), name(part).place().cast(of.at()));
                vec![head, count(size), count(used), count(used), count(slots), at(index, Of::Int), at(all, entry)]
            }
            Layout::Record { fields, .. } => [head].into_iter().chain(self.baked_fields(&fields, words)?).collect(),
            Layout::Cases(cases) => {
                let case: usize = words.next()?.parse().ok()?;
                [head, (Of::Small, case.into())].into_iter().chain(self.baked_fields(&cases[case], words)?).collect()
            }
            _ => return None,
        };
        self.items.insert(item, Item::Standing(parts));
        Some(())
    }
}

/// Tells a counted value as an item, unless it is one already, and writes its number.
fn item(of: String, holds: Vec<Line>) -> Vec<Line> {
    let mut lines = vec![let_("holds", text(), call!("text_room", 64))];
    lines.extend(holds);
    lines.push(Line::Do(call!("bake_it", "it", letters(of), "holds")));
    vec![when(call!("is_baked", "it").not(), lines), give(call!("say_baked", "to", "it"))]
}

/// Values in a row, or room for one where there are none.
fn row(of: Of, values: Vec<Code>) -> (Of, Code) {
    let of = Of::Row(of.into(), values.len().max(1));
    (of.clone(), made(of, values))
}
