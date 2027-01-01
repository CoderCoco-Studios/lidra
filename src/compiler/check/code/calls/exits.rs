//! How a program ends: `system.exit`, and the codes after `exits`.

use super::*;
use crate::compiler::ast::layout::exit_codes;

/// The highest exit code. Shells use those above for what they say themselves.
pub const LAST_CODE: i64 = 125;

/// Exit codes, one bit for each.
pub type Codes = u128;

/// The codes that `exits` lists, those that no program can end with left out.
pub fn codes_in(listed: &[Exits]) -> Codes {
    listed.iter().map(one_or_range).fold(0, |all, more| all | more)
}

fn one_or_range(listed: &Exits) -> Codes {
    (listed.first..=listed.last.min(LAST_CODE)).fold(0, |all, code| all | 1 << code)
}

/// Codes as `exits` lists them: `2` and `10 to 12`.
fn listed(codes: Codes) -> Vec<String> {
    let has = |code: i64| code <= LAST_CODE && codes >> code & 1 == 1;
    let mut all = Vec::new();
    let mut code = 0;
    while code <= LAST_CODE {
        let first = code;
        while has(code) {
            code += 1;
        }
        // Two codes beside each other are still two.
        if code - first == 2 {
            all.extend([first.to_string(), (first + 1).to_string()]);
        } else if code > first {
            all.push(exit_codes(&Exits { span: Span::default(), first, last: code - 1 }));
        }
        code += 1;
    }
    all
}

impl<'a> Checker<'a> {
    /// `system.exit(2, saying: "Nobody pays.")`
    // @spec ACCESS-007, ACCESS-011, ACCESS-012, ACCESS-013
    pub(super) fn exit(&mut self, span: Span, args: &'a [Arg]) -> Value {
        let param = |name: &str, of: Type, start: Option<Value>| ParamInfo { name: name.into(), of, start, choices: vec![], loose: false };
        let params = [
            param("code", Type::INT, None),
            param("saying", Type::Text, Some(Value::wrong(span))),
        ];
        let mut given = self.values(span, "system.exit", &params, args, None).into_iter();
        let (Some(code), Some(words)) = (given.next(), given.next()) else { return Value::wrong(span) };
        if matches!(code.kind, Kind::Wrong) {
            return Value::wrong(span);
        }
        let words = Some(words).filter(|words| !matches!(words.kind, Kind::Wrong)).map(Box::new);
        let codes = match self.known_code(&code) {
            Some(known) if (0..=LAST_CODE).contains(&known) => 1 << known,
            Some(known) => {
                self.report(code.span, format!("an exit code is from 0 to {LAST_CODE}, and {known} is not"));
                self.place.unsure = true;
                return Value::new(Kind::Wrong, Type::Never, span);
            }
            None => self.ranges_for(&code),
        };
        let what = self.written(span);
        self.can_exit(span, &format!("{what} ends the program with"), codes);
        Value::new(Kind::Exit { code: Box::new(code), words, codes }, Type::Never, span)
    }

    /// The code, if it is known while checking: a number, or a const that is one.
    fn known_code(&self, code: &Value) -> Option<i64> {
        match &code.kind {
            Kind::Number(digits) => Some(digits.parse().unwrap_or(i64::MAX)),
            Kind::Negative(inner) => self.known_code(inner).map(|code| -code),
            Kind::Const(id) => match &self.world.consts[*id].code.body.lines.last()?.kind {
                LineKind::Value(value) => self.known_code(value),
                _ => None,
            },
            _ => None,
        }
    }

    /// The ranges that a code which is worked out while running may be in.
    // @spec ACCESS-013
    fn ranges_for(&mut self, code: &Value) -> Codes {
        let place = self.whole_place();
        if matches!(place.kind, PlaceKind::Test | PlaceKind::Mock) {
            return Codes::MAX >> (Codes::BITS as i64 - 1 - LAST_CODE);
        }
        let (ranges, name) = (place.exit_ranges, place.name.clone());
        if ranges == 0 && self.lists_exits() {
            let what = self.written(code.span);
            let problem = Problem::new(code.span, format!("{what} is worked out while running, so {name} lists the range it is in"));
            self.problems.push(problem.note(format!("try: exits 0 to {LAST_CODE}")));
            self.place.unsure = true;
        }
        ranges
    }

    /// The function, or whatever else it is, that this code is part of.
    fn whole_place(&self) -> &Place {
        let mut place = &self.place;
        while let Some(outer) = &place.outer {
            place = outer;
        }
        place
    }

    fn lists_exits(&self) -> bool {
        matches!(self.whole_place().kind, PlaceKind::Function | PlaceKind::Main)
    }

    /// Notes that what this function calls, makes or names can end the program.
    // @spec ACCESS-009
    pub fn may_exit(&mut self, span: Span, id: FunctionId) {
        let codes = codes_in(&self.world.functions[id].tree.exits);
        // What a function does by calling itself it also does without that.
        if codes == 0 || self.doing == Some(id) {
            return;
        }
        let what = self.written(span);
        self.can_exit(span, &format!("{what} can end the program with"), codes);
    }

    /// Notes that this code can end the program, and checks that the function says so.
    // @spec ACCESS-009, ACCESS-014
    fn can_exit(&mut self, span: Span, what: &str, codes: Codes) {
        let mut place = &mut self.place;
        while place.outer.is_some() {
            place = place.outer.as_deref_mut().expect("it was there");
        }
        place.exited |= codes;
        let missing = codes & !place.exit_codes;
        let all = codes | place.exit_codes;
        let why = match place.kind {
            PlaceKind::Test | PlaceKind::Mock => return,
            PlaceKind::Action => "an action cannot",
            PlaceKind::View => "a view cannot",
            PlaceKind::Words => "an error's words cannot",
            PlaceKind::Start => "a starting value cannot",
            PlaceKind::Rule => "a rule cannot",
            PlaceKind::Const => "a value that is worked out while building cannot",
            _ if missing == 0 => return,
            _ => {
                let problem = Problem::new(span, format!("{what} {}, and {} does not list it", listed(missing).join(" and "), place.name));
                self.problems.push(problem.note(format!("try: exits {}", listed(all).join(", "))));
                return;
            }
        };
        self.report(span, format!("{what} {}, and {why}", listed(codes).join(" and ")));
    }

    /// Checks the codes after `exits`, and notes them for the lines of the function.
    // @spec ACCESS-008, ACCESS-010, ACCESS-012, ACCESS-014
    pub fn exits_of(&mut self, tree: &'a tree::Function, mock: bool) {
        let Some(first) = tree.exits.first() else { return };
        if tree.test || mock {
            let what = if mock { "an action of a mock" } else { "a test fn" };
            self.report(first.span, format!("{what} lists no exit codes, since an exit that turns up ends the test"));
            return;
        }
        if tree.role != Role::Function {
            let what = if tree.role == Role::Action { "an action" } else { "a view" };
            self.report(first.span, format!("{what} cannot end the program, so it lists no exit codes"));
            return;
        }
        let name = &tree.name.text;
        for listed in &tree.exits {
            if let Some(wrong) = [listed.first, listed.last].into_iter().find(|code| *code > LAST_CODE) {
                self.report(listed.span, format!("an exit code is from 0 to {LAST_CODE}, and {wrong} is not"));
                self.place.unsure = true;
                continue;
            }
            if listed.first > listed.last {
                self.report(listed.span, format!("this range is empty, because {} comes after {}", listed.first, listed.last));
                self.place.unsure = true;
                continue;
            }
            let codes = one_or_range(listed);
            let twice = codes & self.place.exit_codes;
            if twice != 0 {
                let twice = self::listed(twice).join(" and ");
                self.report(listed.span, format!("{name} lists the exit code {twice} twice"));
            }
            self.place.exit_codes |= codes;
            if listed.first < listed.last {
                self.place.exit_ranges |= codes;
            }
        }
    }

    /// Reports codes that are listed, but that the function never ends the program with.
    // @spec ACCESS-010
    pub fn exits_never(&mut self, tree: &'a tree::Function) {
        if self.place.unsure {
            return;
        }
        for listed in &tree.exits {
            let never = one_or_range(listed) & self.place.exit_codes & !self.place.exited;
            if never != 0 {
                let never = self::listed(never).join(" and ");
                self.report(listed.span, format!("{} lists the exit code {never}, but never ends the program with it", tree.name.text));
            }
        }
    }

    /// Whether what a test does can end the program with this code.
    // @spec ACCESS-016
    pub fn can_end_with(&self, code: &Exits) -> bool {
        self.place.unsure || self.place.exited & one_or_range(code) != 0
    }
}
