//! What lists, pools and maps can do. What runs often and is short is made for each type
//! here. The rest is in the runtime once, and is told about the type.

use super::*;

fn any_list(code: impl Into<Code>) -> Code {
    code.into().cast(native("any_list"))
}

fn any_map(code: impl Into<Code>) -> Code {
    code.into().cast(native("any_map"))
}

fn item(list: Code, at: impl Into<Code>) -> Code {
    list.through("items").item(at)
}

/// Whether a place is outside a list, counted from 0.
fn outside(at: &str, list: Code) -> Code {
    name(at).cast(Of::UInt).by(By::AtLeast, list.through("count").cast(Of::UInt))
}

fn text() -> (Of, String) {
    (native("text"), "to".into())
}

fn site() -> (Of, String) {
    (Of::Native("site").at(), "site".into())
}

/// A function that is put where it is called.
pub(super) fn small(gives: Option<Of>, takes: Vec<(Of, String)>, body: Vec<Line>) -> Option<Item> {
    Some(Item::Function(Function { small: true, ..Function::new(gives, takes, body) }))
}

pub(super) fn large(gives: Option<Of>, takes: Vec<(Of, String)>, body: Vec<Line>) -> Option<Item> {
    Some(Item::Function(Function::new(gives, takes, body)))
}

/// Adds words to a text that is being written.
fn say(words: &str) -> Line {
    set("to", call!("text_say", "to", letters(words)))
}

impl Shapes<'_> {
    /// What a list, a pool or a map of these types can do, by the start of its name.
    pub(super) fn held(&mut self, what: &str, types: &[Type]) -> Option<Item> {
        match (what.split_once('_')?, types) {
            (("list", what), [of]) => self.on_list(what, of),
            (("pool", what), [of]) => self.on_pool(what, of),
            (("map" | "set", _), [key, value]) => self.on_map(what, key, value),
            _ => None,
        }
    }

    fn on_list(&mut self, what: &str, of: &Type) -> Option<Item> {
        let own = self.name(of);
        let list_type = self.world.list(of.clone());
        let list = self.of(&list_type);
        let one = self.of(of);
        let (facts, end) = (self.facts(of), format!("list_end_{own}"));
        let it = || name("list");
        let whole = || (list.clone(), "list".to_string());
        let number = |name: &str| (Of::Int, name.to_string());
        // A list that a function of the runtime makes out of this one.
        let made = |does: &str, given: Vec<Code>| vec![give(Code::Call(format!("any_list_{does}"), [vec![facts.clone(), end.as_str().into()], given].concat()).cast(list.clone()))];
        let same = |shapes: &mut Self, a: Code, b: Code| call!(format!("same_{}", shapes.name(of)), a, b);
        match what {
            "end" => large(None, vec![(native("head"), "it".into())], vec![Line::Do(call!("any_list_end", "it", facts))]),
            "room" => large(Some(list.clone()), vec![number("room")], made("room", vec!["room".into()])),
            "open" => large(Some(list.clone()), vec![whole(), number("more")], made("open", vec![any_list("list"), "more".into()])),
            "add" => {
                let full = it().through("head").part("count").by(By::Differs, 1).or(it().through("count").is(it().through("room")));
                let body = vec![when(full, vec![set("list", call!(format!("list_open_{own}"), "list", 1))]), set(item(it(), it().through("count").next()), "item"), give("list")];
                small(Some(list.clone()), vec![whole(), (one, "item".into())], body)
            }
            "wide" => {
                let (is_float, is_signed) = if let Type::Num(num) = self.plain(of) { (num.is_float(), !matches!(num, Num::UInt8 | Num::UInt16 | Num::UInt32 | Num::UInt64)) } else { (false, false) };
                let given = vec![facts, end.into(), "from".into(), name("to").cast(native("any_list").at()), "written".into(), is_float.into(), is_signed.into()];
                let takes = vec![(native("json_from"), "from".into()), (list.at(), "to".into()), (native("text").at(), "written".into())];
                large(Some(Of::Bool), takes, vec![give(Code::Call("any_list_wide".into(), given))])
            }
            "count" => small(Some(Of::Int), vec![whole()], vec![give(it().through("count"))]),
            // @spec DATA-023
            "get" => {
                let option = self.option_of(of);
                let body = vec![
                    empty("found", option.clone()),
                    when(outside("at", it()), vec![give("found")]),
                    set(name("found").part("has"), true),
                    set(name("found").part("value"), item(it(), "at")),
                    Line::Do(call!(format!("keep_{own}"), name("found").part("value"))),
                    give("found"),
                ];
                small(Some(option), vec![whole(), number("at")], body)
            }
            // Takes an item out to change it. The place it leaves is filled right after.
            "lift" => {
                let option = self.option_of(of);
                let body = vec![
                    empty("found", option.clone()),
                    let_("list", list.clone(), name("from").there()),
                    when(outside("at", it()), vec![give("found")]),
                    set("list", call!(format!("list_open_{own}"), "list", 0)),
                    set(name("from").there(), "list"),
                    set(name("found").part("has"), true),
                    set(name("found").part("value"), item(it(), "at")),
                    Line::Clear(item(it(), "at")),
                    give("found"),
                ];
                small(Some(option), vec![(list.at(), "from".into()), number("at")], body)
            }
            // Where an item is, in a list that nothing else holds.
            "place" => {
                let body = vec![
                    let_("list", list.clone(), name("from").there()),
                    when(outside("at", it()), vec![Line::Do(call!("nothing_there", "site", letters("list"), it().through("count")))]),
                    set("list", call!(format!("list_open_{own}"), "list", 0)),
                    set(name("from").there(), "list"),
                    give(item(it(), "at").place()),
                ];
                small(Some(one.at()), vec![(list.at(), "from".into()), number("at"), site()], body)
            }
            "take" => large(Some(list.clone()), vec![whole(), number("most")], made("take", vec![any_list("list"), "most".into()])),
            "from" | "drop" => large(Some(list.clone()), vec![whole(), number("few")], made(what, vec![any_list("list"), "few".into()])),
            "reversed" => large(Some(list.clone()), vec![whole()], made(what, vec![any_list("list")])),
            "joined" => large(Some(list.clone()), vec![whole(), (list.clone(), "other".into())], made(what, vec![any_list("list"), any_list("other")])),
            "contains" => {
                let found = same(self, item(it(), "i"), "item".into());
                large(Some(Of::Bool), vec![whole(), (one, "item".into())], vec![count("i", it().through("count"), vec![when(found, vec![give(true)])]), give(false)])
            }
            "place_of" => {
                let option = self.option_of(&Type::INT);
                let found = same(self, item(it(), "i"), "item".into());
                let there = give(code::made(option.clone(), vec![true.into(), "i".into()]));
                large(Some(option.clone()), vec![whole(), (one, "item".into())], vec![count("i", it().through("count"), vec![when(found, vec![there])]), give(Code::Empty(option))])
            }
            // @spec VAL-044
            "order" | "quick" => {
                let plain = self.plain(of);
                let whole_number = matches!(&plain, Type::Num(num) if !num.is_float() && ![Num::Decimal, Num::UInt64].contains(num));
                let real = matches!(&plain, Type::Num(num) if num.is_float());
                let reads = |is: bool, how: &str| if is { name(format!("{how}_{own}")) } else { Code::None };
                let given = vec![facts, any_list("list"), "largest_first".into(), (what == "quick").into(), name(format!("order_at_{own}")), reads(whole_number, "whole_at"), reads(real, "real_at")];
                let places = self.world.list(Type::INT);
                let places = self.of(&places);
                large(Some(places), vec![whole(), (Of::Bool, "largest_first".into())], vec![give(Code::Call("any_list_order".into(), given))])
            }
            "same" => {
                let differs = same(self, item(name("a"), "i"), item(name("b"), "i")).not();
                let body = vec![
                    when(name("a").is("b"), vec![give(true)]),
                    when(name("a").through("count").by(By::Differs, name("b").through("count")), vec![give(false)]),
                    count("i", name("a").through("count"), vec![when(differs, vec![give(false)])]),
                    give(true),
                ];
                large(Some(Of::Bool), vec![(list.clone(), "a".into()), (list.clone(), "b".into())], body)
            }
            "hash" => {
                let next = call!("mixed", name("hash").by(By::Mix, call!(format!("hash_{own}"), item(it(), "i"))));
                large(Some(Of::UInt), vec![whole()], vec![let_("hash", Of::UInt, it().through("count")), count("i", it().through("count"), vec![set("hash", next)]), give("hash")])
            }
            "show" => {
                let body = vec![when("i", vec![say(", ")]), set("to", call!(format!("show_{own}"), "to", item(it(), "i")))];
                large(Some(native("text")), vec![text(), whole()], vec![say("["), count("i", it().through("count"), body), say("]"), give("to")])
            }
            _ => None,
        }
    }

    fn option_of(&mut self, of: &Type) -> Of {
        let option = self.world.option(of.clone());
        self.of(&option)
    }

    fn on_pool(&mut self, what: &str, of: &Type) -> Option<Item> {
        self.pool_parts(of);
        let own = self.name(of);
        let known = self.world.known;
        let [pool, reference] = [known.pool, known.reference].map(|id| self.of(&Type::Made(id, vec![of.clone()])));
        let option = self.option_of(of);
        let one = self.of(of);
        let it = || name("pool");
        let (items, rows) = (|| it().through("f1"), || it().through("f2"));
        let whole = || (pool.clone(), "pool".to_string());
        let found_at = |from: Code| let_("at", Of::Int, call!(format!("pool_at_{own}"), from, "ref"));
        let wants = || (reference.clone(), "ref".to_string());
        // The pool with its items, held by nothing else.
        let opened = || {
            let list = set(items(), call!(format!("list_open_Option_{own}"), items(), 0));
            vec![let_("pool", pool.clone(), call!(format!("open_Pool_{own}"), name("from").there())), set(name("from").there(), it()), list]
        };
        match what {
            // Where an item is among a pool's own, or -1. A pool that was read from JSON may
            // hold anything, so nothing in it is believed.
            // @spec PTR-021
            "at" => {
                let at = || name("ref").part("f0");
                let outside = at().cast(Of::UInt).by(By::AtLeast, items().through("count").cast(Of::UInt)).or(at().by(By::AtLeast, rows().through("count")));
                let is_it = item(rows(), at()).part("f0").is(name("ref").part("f1")).and(item(items(), at()).part("has"));
                small(Some(Of::Int), vec![whole(), wants()], vec![when(outside, vec![give(-1)]), give(is_it.choose(at(), -1))])
            }
            "get" => {
                let body = vec![
                    empty("found", option.clone()),
                    found_at("pool".into()),
                    when(name("at").less(0), vec![give("found")]),
                    set("found", item(items(), "at")),
                    Line::Do(call!(format!("keep_{own}"), name("found").part("value"))),
                    give("found"),
                ];
                small(Some(option), vec![whole(), wants()], body)
            }
            // Where an item is, in a pool that nothing else holds.
            // @spec PTR-022
            "place" => {
                let mut body = vec![found_at(name("from").there()), when(name("at").less(0), vec![Line::Do(call!("removed_there", "site"))])];
                body.extend(opened());
                body.push(give(item(items(), "at").part("value").place()));
                small(Some(one.at()), vec![(pool.clone().at(), "from".into()), wants(), site()], body)
            }
            // Takes an item out to change it. The place it leaves is filled right after.
            "lift" => {
                let mut body = vec![empty("found", option.clone()), found_at(name("from").there()), when(name("at").less(0), vec![give("found")])];
                body.extend(opened());
                body.extend([set("found", item(items(), "at")), Line::Clear(item(items(), "at").part("value")), give("found")]);
                small(Some(option), vec![(pool.clone().at(), "from".into()), wants()], body)
            }
            // The place of the next item, or -1.
            "next" => {
                let inside = name("at").cast(Of::UInt).less(items().through("count").cast(Of::UInt)).and(name("at").less(rows().through("count"))).and(item(items(), "at").part("has"));
                small(Some(Of::Int), vec![whole(), (Of::Int, "at".into())], vec![give(inside.choose("at", -1))])
            }
            // The items alone, in order.
            "show" => {
                let next = |at: Code| call!(format!("pool_next_{own}"), "pool", at);
                let body = vec![
                    when("shown", vec![say(", ")]),
                    set("shown", name("shown").plus(1)),
                    set("to", call!(format!("show_{own}"), "to", item(items(), "at").part("value"))),
                    set("at", next(item(rows(), "at").part("f2"))),
                ];
                let goes_on = name("at").by(By::AtLeast, 0).and(name("shown").less(it().through("f0")));
                let lines = vec![let_("shown", Of::Int, 0), let_("at", Of::Int, next(it().through("f3"))), say("Pool("), Line::While(goes_on, body), say(")"), give("to")];
                large(Some(native("text")), vec![text(), whole()], lines)
            }
            _ => None,
        }
    }

    fn on_map(&mut self, what: &str, key: &Type, value: &Type) -> Option<Item> {
        let both = self.names(&[key.clone(), value.clone()]);
        let map = Of::Type(format!("Map_{both}"));
        self.name(&Type::Made(self.world.known.map, vec![key.clone(), value.clone()]));
        let facts = self.map_facts(key, value);
        let (key_name, value_name) = (self.name(key), self.name(value));
        let (key_type, value_type) = (self.of(key), self.of(value));
        let whole = || (map.clone(), "map".to_string());
        let wants = || (key_type.clone(), "key".to_string());
        let entry = |map: &str, at: &str| name(map).through("entries").item(at);
        let hash = || call!(format!("hash_{key_name}"), "key");
        let find = |from: Code| let_("at", Of::Int, call!("any_map_find", facts.clone(), any_map(from), name("key").place(), hash()));
        let own = || let_("at", Of::Int, call!("any_map_own", facts.clone(), name("from").cast(native("any_map").at()), name("key").place(), hash()));
        // Goes through the entries that are there.
        let each = |map: &str, lines: Vec<Line>| count("i", name(map).through("used"), vec![when(entry(map, "i").part("live"), lines)]);
        match what {
            "map_end" => large(None, vec![(native("head"), "it".into())], vec![Line::Do(call!("any_map_end", "it", facts))]),
            "map_empty" => large(Some(map.clone()), vec![], vec![give(call!("any_map_room", facts, 0).cast(map))]),
            "map_put" => large(Some(map.clone()), vec![whole(), wants(), (value_type, "value".into())], vec![give(call!("any_map_put", facts, any_map("map"), name("key").place(), hash(), name("value").place()).cast(map))]),
            "map_add" => {
                let body = vec![empty("value", value_type), give(call!("any_map_put", facts, any_map("map"), name("key").place(), hash(), name("value").place()).cast(map.clone()))];
                large(Some(map.clone()), vec![whole(), wants()], body)
            }
            "map_count" => small(Some(Of::Int), vec![whole()], vec![give(name("map").through("count"))]),
            "map_contains" => large(Some(Of::Bool), vec![whole(), wants()], vec![find("map".into()), give(name("at").by(By::AtLeast, 0))]),
            "map_get" => {
                let option = self.option_of(value);
                let body = vec![
                    empty("found", option.clone()),
                    find("map".into()),
                    when(name("at").less(0), vec![give("found")]),
                    set(name("found").part("has"), true),
                    set(name("found").part("value"), entry("map", "at").part("value")),
                    Line::Do(call!(format!("keep_{value_name}"), name("found").part("value"))),
                    give("found"),
                ];
                large(Some(option), vec![whole(), wants()], body)
            }
            // Takes a value out to change it. The place it leaves is filled right after.
            "map_lift" => {
                let option = self.option_of(value);
                let there = || name("from").there().through("entries").item("at").part("value");
                let body = vec![
                    empty("found", option.clone()),
                    own(),
                    when(name("at").less(0), vec![give("found")]),
                    set(name("found").part("has"), true),
                    set(name("found").part("value"), there()),
                    Line::Clear(there()),
                    give("found"),
                ];
                large(Some(option), vec![(map.at(), "from".into()), wants()], body)
            }
            "map_place" => {
                let body = vec![
                    own(),
                    when(name("at").less(0), vec![Line::Do(call!("nothing_there", "site", letters("map"), -1))]),
                    give(name("from").there().through("entries").item("at").part("value").place()),
                ];
                large(Some(value_type.at()), vec![(map.at(), "from".into()), wants(), site()], body)
            }
            "map_remove" => large(Some(map.clone()), vec![whole(), wants()], vec![give(call!("any_map_remove", facts, any_map("map"), name("key").place(), hash()).cast(map))]),
            // Two maps are the same when they hold the same, in any order.
            "map_same" => {
                let there = let_("at", Of::Int, call!("any_map_find", facts, any_map("b"), entry("a", "i").part("key").place(), entry("a", "i").part("hash")));
                let differs = name("at").less(0).or(call!(format!("same_{value_name}"), entry("a", "i").part("value"), entry("b", "at").part("value")).not());
                let body = vec![
                    when(name("a").is("b"), vec![give(true)]),
                    when(name("a").through("count").by(By::Differs, name("b").through("count")), vec![give(false)]),
                    each("a", vec![there, when(differs, vec![give(false)])]),
                    give(true),
                ];
                large(Some(Of::Bool), vec![(map.clone(), "a".into()), (map, "b".into())], body)
            }
            "map_hash" => {
                let one = call!("mixed", entry("map", "i").part("hash").by(By::Mix, call!(format!("hash_{value_name}"), entry("map", "i").part("value"))));
                large(Some(Of::UInt), vec![whole()], vec![let_("hash", Of::UInt, name("map").through("count")), each("map", vec![set("hash", name("hash").plus(one))]), give("hash")])
            }
            "map_show" | "set_show" => {
                let is_set = what == "set_show";
                let mut one = vec![when(name("first").not(), vec![say(", ")]), set("first", false), set("to", call!(format!("show_{key_name}"), "to", entry("map", "i").part("key")))];
                if !is_set {
                    one.extend([say(": "), set("to", call!(format!("show_{value_name}"), "to", entry("map", "i").part("value")))]);
                }
                let mut body = if is_set { vec![] } else { vec![when(name("map").through("count").not(), vec![give(call!("text_say", "to", letters("[:]")))])] };
                body.extend([say(if is_set { "Set([" } else { "[" }), let_("first", Of::Bool, true), each("map", one), say(if is_set { "])" } else { "]" }), give("to")]);
                large(Some(native("text")), vec![text(), whole()], body)
            }
            _ => None,
        }
    }
}
