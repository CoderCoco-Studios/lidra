//! Values for tests: made up until they keep their rules, and mock data.

use super::*;

/// The lines that make a value, up to where its rules are tested and from there on.
#[derive(Default)]
struct Making {
    first: Vec<Line>,
    before: Vec<Line>,
    rules: Vec<Line>,
    after: Vec<Line>,
}

impl Making {
    fn whole(lines: Vec<Line>) -> Making {
        Making { before: lines, ..Making::default() }
    }

    /// Makes a value again until it keeps its rules.
    fn lines(self) -> Vec<Line> {
        if self.rules.is_empty() {
            return [self.first, self.before, self.after].concat();
        }
        let again = vec![
            let_("start", Of::Int, chosen("next")),
            let_("deep", Of::Small, chosen("deep")),
            let_("tries", Of::Small, 0),
            let_("plain", Of::Small, chosen("plain")),
            Line::Mark("again".into()),
            set(chosen("deep"), "deep"),
        ];
        [self.first, again, self.before, self.rules, vec![set(chosen("plain"), "plain")], self.after].concat()
    }
}

/// What the runtime keeps of the choices made so far.
fn chosen(what: &str) -> Code {
    name("chosen").part(what)
}

fn deeper() -> Line {
    set(chosen("deep"), chosen("deep").plus(1))
}

fn back() -> Line {
    set(chosen("deep"), chosen("deep").minus(1))
}

fn vary(at: usize, of: usize) -> Line {
    Line::Do(call!("any_vary", "tries", "plain", at, of))
}

fn any_int(from: i128, to: i128) -> Code {
    call!("any_int", Code::Number(from, None), Code::Number(to, None))
}

impl<'w> Shapes<'w> {
    /// The name of the function for one rule of a type.
    pub fn rule(&mut self, id: TypeId, at: usize, of: &[Type]) -> String {
        let (home, at, ..) = self.world.rule_of(id, at);
        let of = if home == id { of } else { &[] };
        let id = home;
        let info = &self.world.types[id];
        let name = format!("r_{}_{}_{}", self.module(info.file), info.name, info.rules[at].name);
        if of.is_empty() { name } else { format!("{name}_{}", self.names(of)) }
    }

    fn any_part(&mut self, of: &Type) -> Code {
        call!(self.any_name(of))
    }

    /// Makes up a value of a type for a test that tries many. The type is as code
    /// names it, since a named type may have rules.
    // @spec STR-064, STR-065
    pub(super) fn any(&mut self, of: &Type) -> Item {
        let known = self.world.known;
        let own = self.name(of);
        let gives = || self::of(&own);
        let making = match of {
            Type::Bool => Making::whole(vec![give(call!("any_choice", 1, call!("any_random", 2)))]),
            Type::Num(Num::Decimal) => Making::whole(vec![give(call!("any_decimal"))]),
            Type::Num(Num::Float | Num::Float32) => Making::whole(vec![give(call!("any_float"))]),
            Type::Num(Num::UInt64) => Making::whole(vec![later("lower", Of::Bool), give(call!("any_place", 0, Code::Number(u64::MAX.into(), None), name("lower").place()))]),
            Type::Num(num) => {
                let (from, to) = num.limits().unwrap_or_default();
                Making::whole(vec![give(any_int(from, to))])
            }
            Type::Text => Making::whole(vec![give(call!("any_letters"))]),
            Type::Made(id, _) if *id == known.bytes => Making::whole(vec![give(call!("any_bytes"))]),
            // Numbers made up for these would hardly ever be on a calendar or a clock.
            // @spec TIME-042
            Type::Made(id, _) if *id == known.date => {
                let list = self.world.list(Type::INT);
                let day = chosen("plain").choose(call!("any_plain", 10957, 20000), any_int(-719_162, 2_932_896));
                let parts = (0..3).map(|at: usize| name("parts").through("items").item(at)).collect();
                Making::whole(vec![let_("parts", self.of(&list), call!("day_parts", day)), let_("made", gives(), made(gives(), parts)), Line::Do(call!("drop", "parts")), give("made")])
            }
            Type::Made(id, _) if [known.year_month, known.year_week, known.month_day].contains(id) => {
                let (first, last) = if *id == known.month_day { (12, 28) } else { (9999, if *id == known.year_month { 12 } else { 52 }) };
                Making::whole(vec![let_("first", Of::Int, any_int(1, first)), give(made(gives(), vec!["first".into(), any_int(1, last)]))])
            }
            Type::Made(id, _) if *id == known.time_of_day => {
                let mut lines = vec![let_("hour", Of::Int, any_int(0, 23)), let_("minute", Of::Int, any_int(0, 59)), let_("second", self::of("Decimal"), call!("any_second", 0, 59))];
                lines.extend(self.record_of(of, ["hour", "minute", "second"].map(Code::from).to_vec(), |made| vec![give(made)]));
                Making::whole(lines)
            }
            Type::Made(id, _) if *id == known.time => {
                let plain = call!("decimal_of", call!("any_plain", 946_728_000, 2_000_000_000));
                Making::whole(vec![give(chosen("plain").choose(plain, call!("any_second", -62_135_596_800i64, 253_402_300_799i64)))])
            }
            Type::Made(id, inside) if *id == known.option => {
                let inner = self.any_part(&inside[0]);
                let some = call!("any_choice", 1, call!("any_random", 4).more(0));
                Making::whole(vec![when(chosen("deep").more(4).or(some.not()), vec![give(Code::Empty(gives()))]), deeper(), let_("made", gives(), made(gives(), vec![true.into(), inner])), back(), give("made")])
            }
            Type::Made(id, inside) if *id == known.list => {
                let inner = self.any_part(&inside[0]);
                let [room, add] = ["list_room", "list_add"].map(|name| self.native(name, inside));
                Making::whole(vec![let_("made", gives(), call!(room, 4)), deeper(), Line::While(call!("any_more"), vec![set("made", call!(add, "made", inner))]), back(), give("made")])
            }
            Type::Made(id, inside) if *id == known.pool => Making::whole(self.any_pool(of, &inside[0])),
            Type::Made(id, _) if *id == known.reference => Making::whole(vec![give(made(gives(), vec![any_int(0, 7), any_int(1, 3)]))]),
            Type::Made(id, inside) if *id == known.map || *id == known.set => {
                let key = self.of(&inside[0]);
                let value = inside.get(1).map_or(made(self::of("Unit"), vec![]), |value| self.any_part(value));
                let (from, [empty, put]) = (self.any_part(&inside[0]), ["map_empty", "map_put"].map(|name| self.native(name, inside)));
                let body = vec![let_("key", key, from), set("made", call!(put, "made", "key", value))];
                Making::whole(vec![let_("made", gives(), call!(empty)), deeper(), Line::While(call!("any_more"), body), back(), give("made")])
            }
            // @spec TEST-035
            Type::Made(id, _) if self.world.types[*id].file == 0 && self.world.types[*id].name == "Trouble" => Making::whole(self.any_trouble(of)),
            Type::Made(id, inside) => self.any_made(of, *id, inside),
            _ => Making::whole(vec![give(made(self::of("Unit"), vec![]))]),
        };
        Item::Function(Function::new(Some(gives()), vec![], making.lines()))
    }

    fn any_pool(&mut self, of: &Type, inside: &Type) -> Vec<Line> {
        self.pool_parts(inside);
        let Type::Made(_, link) = self.field(of, 2) else { return vec![] };
        let option = [self.world.option(inside.clone())];
        let [items, add_item] = ["list_room", "list_add"].map(|name| self.native(name, &option));
        let [links, add_link] = ["list_room", "list_add"].map(|name| self.native(name, &link));
        let (own, option, link, inner) = (self.of(of), self.of(&option[0]), self.of(&link[0]), self.any_part(inside));
        let part = |at: usize| name("made").through(format!("f{at}"));
        let mut lines = vec![let_("made", own, self.room(of)), set(part(0), 0), set(part(1), call!(items, 4)), set(part(2), call!(links, 4))];
        lines.extend([5, 4, 3].map(|at| set(part(at), -1)));
        let body = vec![
            let_("item", option.clone(), made(option, vec![true.into(), inner])),
            let_("link", link.clone(), made(link, vec![1.into(), part(4), (-1).into()])),
            Line::If(part(0), vec![set(part(2).through("items").item(part(4)).part("f2"), part(0))], vec![set(part(3), 0)]),
            set(part(4), part(0)),
            set(part(0), part(0).plus(1)),
            set(part(1), call!(add_item, part(1), "item")),
            set(part(2), call!(add_link, part(2), "link")),
        ];
        lines.extend([deeper(), Line::While(call!("any_more"), body), back(), give("made")]);
        lines
    }

    fn any_trouble(&mut self, of: &Type) -> Vec<Line> {
        let own = self.of(of);
        let row = || name("row");
        let mut slow = self.case_room(of, 1);
        slow.extend([set(name("made").through("f0"), call!("decimal_of", name("by").item(row().minus(1)))), give(name("made").cast(own))]);
        let arms = [0, 2, 3, 4, 5].map(|case| (case, vec![give(name(self.case(of, case)).place())])).to_vec();
        vec![
            Line::Numbers { name: "by".into(), all: vec![1, 30, 300] },
            let_("row", Of::Small, call!("any_row", 8)),
            when(row().more(0).and(row().less(4)), slow),
            Line::Switch { on: row().choose(row().minus(2), 0), arms, other: None },
            give(Code::None),
        ]
    }

    /// Makes up a value of a type that a program or the library declares.
    fn any_made(&mut self, of: &Type, id: TypeId, inside: &[Type]) -> Making {
        match self.world.types[id].kind.clone() {
            TypeKind::Named(base) => {
                let before = vec![let_("made", self.of(&base), self.any_part(&base))];
                let rules = self.any_rules(id, inside, &[(base, "made".into())]);
                Making { before, rules, after: vec![give("made")], ..Making::default() }
            }
            TypeKind::Record(fields) => {
                let fields = self.world.fill_fields(id, inside, &fields);
                let mut before = vec![deeper()];
                for (at, field) in fields.iter().enumerate() {
                    if !self.world.types[id].rules.is_empty() {
                        before.push(vary(at, fields.len()));
                    }
                    before.push(let_(format!("f{at}"), self.of(&field.of), self.any_part(&field.of)));
                }
                before.push(back());
                let values = numbered("f", fields.len());
                let given: Vec<(Type, Code)> = fields.iter().map(|field| field.of.clone()).zip(values.clone()).collect();
                let rules = self.any_rules(id, inside, &given);
                Making { before, rules, after: self.record_of(of, values, |made| vec![give(made)]), ..Making::default() }
            }
            TypeKind::Cases(cases) => {
                let least = self.shallowest(id, inside);
                let last = cases.len().saturating_sub(1);
                let deep = chosen("deep").more(chosen("plain").choose(1, 4));
                let tag = deep.choose(least, call!("any_choice", last, call!("any_random", cases.len())).cast(Of::Small));
                let mut lines = vec![let_("tag", Of::Small, tag)];
                if self.is_plain(of) {
                    lines.push(give("tag"));
                    return Making::whole(lines);
                }
                let mut arms = Vec::new();
                for case in 0..cases.len() {
                    let fields = self.world.case_fields(id, inside, case);
                    if fields.is_empty() {
                        arms.push((case, vec![back(), give(name(self.case(of, case)).place())]));
                        continue;
                    }
                    let mut arm = self.case_room(of, case);
                    let parts = fields.iter().map(|field| self.any_part(&field.of)).collect();
                    arm.extend(set_fields("made", parts));
                    arm.extend([back(), give(name("made").cast(self.of(of)))]);
                    arms.push((case, arm));
                }
                lines.extend([deeper(), Line::Switch { on: "tag".into(), arms, other: None }, give(Code::None)]);
                Making::whole(lines)
            }
            TypeKind::Native => Making::whole(vec![give(Code::None)]),
        }
    }

    /// The name of the function that makes data for a test, given some fields.
    pub fn mock_name(&mut self, of: &Type, given: Vec<bool>) -> String {
        let which: String = given.iter().map(|given| if *given { '1' } else { '0' }).collect();
        let name = format!("mock_{}_{which}", self.apart(of));
        self.mocks.insert(name.clone(), (of.clone(), given));
        name
    }

    /// Makes data for a test, always the same.
    // @spec TESTLIB-001, TESTLIB-003
    pub(super) fn mock(&mut self, of: &Type, given: &[bool]) -> Item {
        let Type::Made(id, inside) = of else { return Item::Function(Function::new(None, vec![], vec![])) };
        let info = &self.world.types[*id];
        let (own, whole) = (info.name.clone(), self.of(of));
        // The library makes its own as a whole, such as a date that a calendar has.
        let whole_one = info.file == 0 && !given.contains(&true);
        let TypeKind::Record(fields) = (if whole_one { TypeKind::Native } else { info.kind.clone() }) else {
            // What to write out in place of a call that has nothing to give.
            let form = self.world.cases(*id).first().map_or(format!("{own}(...)"), |case| case.name.clone());
            let body = vec![Line::Do(call!("plain_start", letters(form))), let_("made", whole.clone(), self.any_part(of)), Line::Do(call!("plain_end")), give("made")];
            return Item::Function(Function::new(Some(whole), vec![], body));
        };
        let fields = self.world.fill_fields(*id, inside, &fields);
        let is_given = |at: usize| given.get(at).is_some_and(|given| *given);
        let form = |only: Option<usize>| {
            let names: Vec<String> = fields.iter().enumerate().filter(|(at, _)| only.map_or(!is_given(*at), |only| only == *at)).map(|(_, field)| format!("{}: ...", field.name)).collect();
            set(chosen("form"), letters(format!("{own}.mock({})", names.join(", "))))
        };
        let mut before = Vec::new();
        let mut takes = Vec::new();
        let (mut varied, left) = (0, given.iter().filter(|given| !**given).count());
        for (at, field) in fields.iter().enumerate() {
            let part = self.of(&field.of);
            if is_given(at) {
                before.push(let_(format!("f{at}"), part.clone(), format!("g{at}")));
                takes.push((part, format!("g{at}")));
            } else {
                before.push(form(Some(at)));
                if !self.world.types[*id].rules.is_empty() {
                    before.push(vary(varied, left));
                }
                before.push(let_(format!("f{at}"), part, self.any_part(&field.of)));
                varied += 1;
            }
        }
        before.push(form(None));
        let values = numbered("f", fields.len());
        let parts: Vec<(Type, Code)> = fields.iter().map(|field| field.of.clone()).zip(values.clone()).collect();
        let rules = self.any_rules(*id, inside, &parts);
        let mut after = vec![Line::Do(call!("plain_end"))];
        after.extend(self.record_of(of, values, |made| vec![give(made)]));
        let making = Making { first: vec![Line::Do(call!("plain_start", Code::None))], before, rules, after };
        Item::Function(Function::new(Some(whole), takes, making.lines()))
    }

    /// A name for a type that no other type has, for functions that differ between
    /// types that look the same to the machine.
    pub fn apart(&mut self, of: &Type) -> String {
        match of {
            Type::Made(id, inside) if !inside.is_empty() || matches!(self.world.types[*id].kind, TypeKind::Named(_)) => {
                let info = &self.world.types[*id];
                let own = format!("{}_{}", self.module(info.file), info.name);
                inside.iter().fold(own, |name, of| format!("{name}_{}", self.apart(of)))
            }
            _ => self.name(of),
        }
    }

    /// The name of the start of the app's state.
    pub fn start_name(&self) -> String {
        self.world.app.as_ref().map_or(String::new(), |app| format!("start_{}", self.module(app.file)))
    }

    /// The name of the function that makes up a value of a type.
    pub fn any_name(&mut self, of: &Type) -> String {
        let name = format!("any_{}", self.apart(of));
        self.anys.insert(name.clone(), of.clone());
        name
    }

    /// Steps that choose again when something made up breaks a rule of its type.
    fn any_rules(&mut self, id: TypeId, inside: &[Type], given: &[(Type, Code)]) -> Vec<Line> {
        let mut lines = Vec::new();
        for at in 0..self.world.types[id].rules.len() {
            let (_, _, first, count) = self.world.rule_of(id, at);
            let given = &given[first..count.map_or(given.len(), |count| first + count)];
            let info = &self.world.types[id];
            let words = format!("{} of {}", info.rules[at].name, info.name);
            let again = vec![Line::Do(call!("other_choices", "start", name("tries").place(), letters(words))), Line::Go("again".into())];
            let rule = self.rule(id, at, inside);
            lines.extend(unless_kept(self, rule, given, again));
        }
        lines
    }

    /// The case that needs the fewest others inside it.
    fn shallowest(&self, id: TypeId, inside: &[Type]) -> usize {
        let deep = |case: usize| self.world.case_fields(id, inside, case).iter().map(|field| self.deepness(&field.of, 8)).max().unwrap_or_default();
        (0..self.world.cases(id).len()).min_by_key(|case| deep(*case)).unwrap_or_default()
    }

    fn deepness(&self, of: &Type, most: usize) -> usize {
        let known = self.world.known;
        let Type::Made(id, inside) = of else { return 0 };
        if most == 0 || [known.option, known.list, known.map, known.set, known.bytes].contains(id) {
            return 0;
        }
        let of_fields = |fields: Vec<Field>| fields.iter().map(|field| self.deepness(&field.of, most - 1)).max().unwrap_or_default();
        1 + match &self.world.types[*id].kind {
            TypeKind::Named(base) => self.deepness(base, most - 1),
            TypeKind::Record(fields) => of_fields(self.world.fill_fields(*id, inside, fields)),
            TypeKind::Cases(cases) => (0..cases.len()).map(|case| of_fields(self.world.case_fields(*id, inside, case))).min().unwrap_or_default(),
            TypeKind::Native => 0,
        }
    }
}
