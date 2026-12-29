//! Checks patterns, and that the branches of a `match` fit every value.

use crate::compiler::check::checker::{Checker, LocalKind};
use crate::compiler::ast::problem::{Problem};
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::{self, ExprKind, Name, PatternKind};
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;

impl<'a> Checker<'a> {
    // @spec FLOW-003, FLOW-004, FLOW-005, FLOW-006, FLOW-011, FLOW-013, FLOW-014
    pub fn pattern(&mut self, tree: &'a tree::Pattern, of: &Type) -> Pattern {
        let span = tree.span;
        let of = &self.settled(of);
        let known = !matches!(of, Type::Wrong | Type::Never);
        let list = self.world.inside(of, self.world.known.list).map(|inside| inside[0].clone());
        match &tree.kind {
            PatternKind::Any => Pattern::Any,
            PatternKind::Name(name) => Pattern::Name(self.local(name, span, of.clone(), LocalKind::Name)),
            PatternKind::As { inner, name } => {
                let inner = self.pattern(inner, of);
                Pattern::As(Box::new(inner), self.local(&name.text, name.span, of.clone(), LocalKind::Name))
            }
            PatternKind::Either(patterns) => {
                let patterns = self.nameless(span, |checker| patterns.iter().map(|pattern| checker.pattern(pattern, of)).collect());
                Pattern::Either(patterns)
            }
            PatternKind::Case { name, fields, .. } => self.case_pattern(span, name, fields, of),
            PatternKind::Number(digits) if of.num().is_some_and(|num| holds(num, digits)) => {
                let num = of.num().unwrap_or(Num::Int);
                self.pattern_number(span, digits, num);
                Pattern::Number(digits.clone(), num)
            }
            PatternKind::Range { from, end, whole } if of.num().is_some_and(|num| holds(num, from) && holds(num, end)) => {
                let num = of.num().unwrap_or(Num::Int);
                self.pattern_number(span, from, num);
                self.pattern_number(span, end, num);
                Pattern::Range { from: from.clone(), end: end.clone(), whole: *whole, of: num }
            }
            PatternKind::Bool(value) if *of == Type::Bool => Pattern::Bool(*value),
            PatternKind::Text { words } if *of == Type::Text => self.text_pattern(words),
            PatternKind::List { items, rest } if list.is_some() || !known => {
                let inner = list.unwrap_or_default();
                let inner = if known { inner } else { Type::Wrong };
                let items = items.iter().map(|item| self.pattern(item, &inner)).collect();
                let rest = rest.as_ref().map(|name| if name.text == "_" { None } else { Some(self.local(&name.text, name.span, of.clone(), LocalKind::Name)) });
                Pattern::List { items, rest }
            }
            _ => {
                if known {
                    let (of, what) = (self.world.a(of), self.written(span));
                    self.report(span, format!("{of} is never {what}"));
                }
                Pattern::Any
            }
        }
    }

    fn pattern_number(&mut self, span: Span, digits: &str, num: Num) {
        match digits.strip_prefix('-') {
            Some(digits) => self.number_fits(span, digits, true, num),
            None => self.number_fits(span, digits, false, num),
        }
    }

    /// Checks patterns of which only one fits, so none can make a name.
    fn nameless(&mut self, span: Span, check: impl FnOnce(&mut Self) -> Vec<Pattern>) -> Vec<Pattern> {
        let before = self.place.scope.len();
        let patterns = check(self);
        if self.place.scope.len() > before {
            self.report(span, "patterns joined by | make no names, because only one of them fits");
            for id in self.place.scope.split_off(before) {
                self.place.about[id].used = true;
            }
        }
        patterns
    }

    // @spec FLOW-006, FLOW-007
    fn text_pattern(&mut self, words: &'a tree::Words) -> Pattern {
        let mut parts = Vec::new();
        let mut before: Option<String> = None;
        for part in &words.parts {
            match part {
                tree::Part::Plain(text) => {
                    before = None;
                    parts.push(TextPattern::Plain(text.clone()));
                }
                tree::Part::Insert(expr) => {
                    let ExprKind::Name(name) = &expr.kind else {
                        self.report(expr.span, "braces in a text pattern hold only a name for what stands there");
                        continue;
                    };
                    if let Some(before) = before {
                        self.report(words.span, format!("{{{before}}} and {{{name}}} touch, so nothing says where one ends"));
                    }
                    before = Some(name.clone());
                    parts.push(TextPattern::Name(if name == "_" { None } else { Some(self.local(name, expr.span, Type::Text, LocalKind::Name)) }));
                }
            }
        }
        Pattern::Text(parts)
    }

    fn case_pattern(&mut self, span: Span, name: &str, fields: &'a [(Option<Name>, tree::Pattern)], of: &Type) -> Pattern {
        let short = name.rsplit('.').next().unwrap_or(name);
        if let Type::Made(id, inside) = of {
            let cases = self.world.cases(*id);
            let owner = name.rsplit_once('.').is_none_or(|(owner, _)| self.meaning(owner) == Some(Meaning::Type(*id)));
            if let Some(case) = cases.iter().position(|case| case.name == short).filter(|_| owner) {
                name.split_once('.').into_iter().for_each(|(owner, _)| self.uses(owner));
                let known = self.world.case_fields(*id, inside, case);
                self.uses_case(span, *id);
                return Pattern::Case { case, fields: self.field_patterns(span, short, &known, fields) };
            }
            let known: Vec<String> = cases.iter().map(|case| case.name.clone()).collect();
            let problem = Problem::new(span, format!("{} has no case called {name}", self.world.a(of)));
            self.problems.push(problem.suggest(short, known.iter().map(String::as_str)));
        } else if !matches!(of, Type::Wrong | Type::Never) {
            let of = self.world.a(of);
            self.report(span, format!("{of} has no case called {name}"));
        }
        // The names it makes are still names, whatever they hold.
        self.unknown_fields(fields);
        Pattern::Any
    }

    fn unknown_fields(&mut self, fields: &'a [(Option<Name>, tree::Pattern)]) {
        fields.iter().for_each(|(_, pattern)| {
            self.pattern(pattern, &Type::Wrong);
        });
    }

    // @spec FLOW-008, FLOW-009, FLOW-010
    fn field_patterns(&mut self, span: Span, owner: &str, known: &[Field], given: &'a [(Option<Name>, tree::Pattern)]) -> Vec<(usize, Pattern)> {
        if known.is_empty() && !given.is_empty() {
            self.report(span, format!("{owner} holds nothing, so it has no ( )"));
        }
        let mut checked: Vec<(usize, Pattern)> = Vec::new();
        for (field, pattern) in given.iter().filter(|_| !known.is_empty()) {
            let named = |name: &str| known.iter().position(|known| known.name == name);
            let only = Some(0).filter(|_| known.len() == 1);
            let (index, missing) = match (field, &pattern.kind) {
                (Some(field), _) => (named(&field.text), format!("{owner} has no field called {}", field.text)),
                (None, PatternKind::Name(name)) => (named(name).or(only), format!("{owner} has no field called {name}. To name a field something else, write field: {name}")),
                _ => (only, format!("{owner} has {} fields, so this pattern needs a field's name", known.len())),
            };
            let Some(index) = index else {
                self.report(field.as_ref().map_or(pattern.span, |field| field.span), missing);
                self.pattern(pattern, &Type::Wrong);
                continue;
            };
            if checked.iter().any(|(earlier, _)| *earlier == index) {
                self.report(pattern.span, format!("{} already has a pattern", known[index].name));
            }
            checked.push((index, self.pattern(pattern, &known[index].of)));
        }
        checked
    }

    // ---- Errors ----

    /// Whether a branch is for an error, and not for a case of the value.
    pub fn is_error(&self, tree: &tree::Pattern, of: &Type) -> bool {
        match &tree.kind {
            PatternKind::Case { name, .. } => {
                let is_case = matches!(of, Type::Made(id, _) if self.world.cases(*id).iter().any(|case| case.name == *name));
                let rule = name.split_once('.').is_some_and(|(owner, rule)| {
                    matches!(self.meaning(owner), Some(Meaning::Type(id)) if self.world.types[id].rules.iter().any(|known| known.name == rule))
                });
                let generic = self.scope.get(name).is_some_and(|id| self.world.generics[*id].errors);
                !is_case && (rule || generic || matches!(self.meaning(name), Some(Meaning::Error(_))))
            }
            PatternKind::As { inner, .. } => self.is_error(inner, of),
            PatternKind::Either(patterns) => patterns.iter().any(|pattern| self.is_error(pattern, of)),
            _ => false,
        }
    }

    // @spec FLOW-020, DATA-043, ERR-006
    pub fn error_pattern(&mut self, tree: &'a tree::Pattern, caught: &Fails, what: &str, known: bool) -> Pattern {
        let span = tree.span;
        match &tree.kind {
            PatternKind::Case { name, fields, .. } => {
                if let Some(id) = self.scope.get(name).copied() {
                    if known && !caught.contains(&Fail::Generic(id)) {
                        self.report(span, format!("{what} cannot fail with {name}"));
                    }
                    return Pattern::Errors;
                }
                let Some(error) = self.error_named(&Name { text: name.clone(), span }) else {
                    self.unknown_fields(fields);
                    return Pattern::Any;
                };
                if known && !caught.contains(&Fail::Known(error)) {
                    self.report(span, format!("{what} cannot fail with {name}"));
                }
                let of = self.world.errors[error].fields.clone();
                Pattern::Error { error, fields: self.field_patterns(span, name, &of, fields) }
            }
            PatternKind::As { inner, name } => {
                let inner = self.error_pattern(inner, caught, what, known);
                let errors = errors_of(&inner, caught);
                let of = match errors.first() {
                    Some(Fail::Known(id)) if errors.len() == 1 => Type::Error(*id),
                    _ => Type::AnyError,
                };
                let id = self.local(&name.text, name.span, of, LocalKind::Name);
                self.place.about[id].errors = Some(errors);
                Pattern::As(Box::new(inner), id)
            }
            PatternKind::Either(patterns) => {
                let patterns = self.nameless(span, |checker| patterns.iter().map(|pattern| checker.error_pattern(pattern, caught, what, known)).collect());
                Pattern::Either(patterns)
            }
            _ => {
                self.report(span, "this pattern joins an error with something else");
                Pattern::Any
            }
        }
    }

    // ---- Fitting everything ----

    // @spec FLOW-016, FLOW-017, FLOW-018, ERR-006
    pub fn coverage(&mut self, span: Span, of: &Type, caught: &Fails, branches: &[Branch], what: &str) {
        let any_error = |fail: &Fail| matches!(fail, Fail::Known(_));
        let mut rows: Vec<Vec<Shape>> = Vec::new();
        let mut errors: Vec<(Fail, Vec<Vec<Shape>>)> = caught.iter().map(|fail| (*fail, vec![])).collect();
        for branch in branches {
            let mut reached = false;
            if branch.error {
                for (fail, shapes) in self.error_shapes(&branch.pattern, caught) {
                    let Some((_, rows)) = errors.iter_mut().find(|(known, _)| *known == fail) else {
                        // Reported as an error that cannot happen.
                        reached = true;
                        continue;
                    };
                    let types = self.error_types(fail);
                    if self.useful(rows, &shapes, &types).is_some() {
                        reached = true;
                    }
                    if branch.test.is_none() {
                        rows.push(shapes);
                    }
                }
            } else {
                let shape = vec![self.shape(&branch.pattern)];
                reached = *of == Type::Nothing || self.useful(&rows, &shape, std::slice::from_ref(of)).is_some();
                if branch.test.is_none() {
                    rows.push(shape);
                }
            }
            if !reached {
                self.report(branch.span, "this branch can never be reached");
            }
        }
        if of.is_value() {
            if !caught.is_empty() && !branches.iter().any(|branch| !branch.error) {
                self.report(span, "this match has no branch for the value, such as value => value");
            } else {
                self.missing_value(span, of, &rows);
            }
        } else if caught.is_empty() && !branches.is_empty() {
            self.report(span, format!("{what} gives nothing and cannot fail, so there is nothing to match"));
        }
        for (fail, rows) in &errors {
            let types = self.error_types(*fail);
            let every = vec![Shape::Any; types.len()];
            let Some(missing) = self.useful(rows, &every, &types) else { continue };
            let name = self.world.fail_names(&Fails::from([*fail])).join("");
            let fields: Vec<String> = match fail {
                Fail::Known(id) if any_error(fail) => self.world.errors[*id].fields.iter().map(|field| field.name.clone()).collect(),
                _ => vec![],
            };
            let missing = Missing::Case(name, fields, missing);
            self.report(span, format!("this match has no branch for {}", missing.words()));
        }
    }

    fn error_types(&self, fail: Fail) -> Vec<Type> {
        match fail {
            Fail::Known(id) => self.world.errors[id].fields.iter().map(|field| field.of.clone()).collect(),
            _ => vec![],
        }
    }

    fn missing_value(&mut self, span: Span, of: &Type, rows: &[Vec<Shape>]) {
        let missing = self.useful(rows, &[Shape::Any], std::slice::from_ref(of)).and_then(|mut missing| missing.pop());
        let is_list = self.world.inside(of, self.world.known.list).is_some();
        let any = rows.iter().any(|row| row[0] == Shape::Any);
        let longer = rows.iter().any(|row| matches!(&row[0], Shape::Of(Make::Longer(1), inside) if inside.iter().all(|shape| *shape == Shape::Any)));
        let message = match missing {
            Some(Missing::Other) => format!("this match has no _ branch for every other {}", if *of == Type::Text { "text" } else { "number" }),
            Some(Missing::List(items)) if is_list && !items.is_empty() => "this match has no branch for longer lists, such as [first, ..rest]".into(),
            Some(Missing::Any) if !rows.is_empty() || !is_list => "this match has no branch for every other value".into(),
            Some(missing) => format!("this match has no branch for {}", missing.words()),
            None if is_list && !any && !longer => "this match has no branch for longer lists, such as [first, ..rest]".into(),
            None => return,
        };
        self.report(span, message);
    }

    /// The errors a branch's pattern is for, each with what its fields must be.
    fn error_shapes(&self, pattern: &Pattern, caught: &Fails) -> Vec<(Fail, Vec<Shape>)> {
        match pattern {
            Pattern::Error { error, fields } => {
                let mut shapes = vec![Shape::Any; self.world.errors[*error].fields.len()];
                fields.iter().for_each(|(index, pattern)| shapes[*index] = self.shape(pattern));
                vec![(Fail::Known(*error), shapes)]
            }
            Pattern::Errors => caught.iter().filter(|fail| matches!(fail, Fail::Generic(_))).map(|fail| (*fail, vec![])).collect(),
            Pattern::As(inner, _) => self.error_shapes(inner, caught),
            Pattern::Either(patterns) => patterns.iter().flat_map(|pattern| self.error_shapes(pattern, caught)).collect(),
            _ => vec![],
        }
    }

    fn shape(&self, pattern: &Pattern) -> Shape {
        match pattern {
            Pattern::Any | Pattern::Name(_) | Pattern::Error { .. } | Pattern::Errors => Shape::Any,
            Pattern::As(inner, _) => self.shape(inner),
            Pattern::Either(patterns) => Shape::Either(patterns.iter().map(|pattern| self.shape(pattern)).collect()),
            Pattern::Bool(value) => Shape::Of(Make::Case(usize::from(!*value)), vec![]),
            Pattern::Number(digits, _) => Shape::Of(Make::Numbers(Amount::of(digits), Amount::of(digits), true), vec![]),
            Pattern::Range { from, end, whole, .. } => Shape::Of(Make::Numbers(Amount::of(from), Amount::of(end), *whole), vec![]),
            Pattern::Text(parts) => match parts.as_slice() {
                [TextPattern::Name(_)] => Shape::Any,
                parts => {
                    let part = |part: &TextPattern| if let TextPattern::Plain(text) = part { text.chars().map(Some).collect() } else { vec![None] };
                    Shape::Of(Make::Text(parts.iter().flat_map(part).collect()), vec![])
                }
            },
            // The places of fields not listed are filled in when the type is known.
            Pattern::Case { case, fields } => Shape::Case(*case, fields.iter().map(|(index, pattern)| (*index, self.shape(pattern))).collect()),
            Pattern::List { items, rest } => {
                let items: Vec<Shape> = items.iter().map(|item| self.shape(item)).collect();
                if rest.is_some() && items.is_empty() {
                    return Shape::Any;
                }
                let make = if rest.is_some() { Make::Longer(items.len()) } else { Make::Items(items.len()) };
                Shape::Of(make, items)
            }
        }
    }

    /// A value that fits these shapes and none of the rows before, if there is one.
    /// This is the usual way to check pattern matches, by Maranget.
    fn useful(&self, rows: &[Vec<Shape>], wanted: &[Shape], types: &[Type]) -> Option<Vec<Missing>> {
        let (Some(first), Some(of)) = (wanted.first(), types.first()) else {
            return if rows.is_empty() { Some(vec![]) } else { None };
        };
        let of = &self.settled(of);
        if let Shape::Either(shapes) = first {
            return shapes.iter().find_map(|shape| self.useful(rows, &[std::slice::from_ref(shape), &wanted[1..]].concat(), types));
        }
        let mut heads = Vec::new();
        rows.iter().for_each(|row| row[0].makes(&mut heads));
        let longest = heads.iter().map(Make::items).chain([match first { Shape::Of(make, _) => make.items(), _ => 0 }]).max().unwrap_or(0) + 1;
        let tries: Vec<Make> = match first {
            Shape::Of(Make::Longer(least), _) => (*least..=longest).map(Make::Items).collect(),
            Shape::Of(make, _) => vec![make.clone()],
            Shape::Case(case, _) => vec![Make::Case(*case)],
            _ if heads.is_empty() => vec![],
            _ => match of {
                Type::Bool => vec![Make::Case(0), Make::Case(1)],
                Type::Made(id, _) if *id == self.world.known.list => (0..=longest).map(Make::Items).collect(),
                Type::Made(id, _) if !self.world.cases(*id).is_empty() => (0..self.world.cases(*id).len()).map(Make::Case).collect(),
                _ => vec![],
            },
        };
        if tries.is_empty() {
            // Only rows that fit anything can fit what no shape here says.
            let rest: Vec<Vec<Shape>> = rows.iter().flat_map(|row| row[0].fits_all().then(|| row[1..].to_vec())).collect();
            let mut found = self.useful(&rest, &wanted[1..], &types[1..])?;
            found.insert(0, if heads.is_empty() { Missing::Any } else { Missing::Other });
            return Some(found);
        }
        tries.into_iter().find_map(|make| {
            let inside = self.inside(of, &make);
            let types: Vec<Type> = inside.iter().cloned().chain(types[1..].iter().cloned()).collect();
            let narrow = |row: &[Shape]| row[0].as_made(&make, inside.len()).into_iter().map(|shapes| [&shapes, &row[1..]].concat()).collect::<Vec<_>>();
            let rows: Vec<Vec<Shape>> = rows.iter().flat_map(|row| narrow(row)).collect();
            let wanted = narrow(wanted).pop()?;
            let mut found = self.useful(&rows, &wanted, &types)?;
            let rest = found.split_off(inside.len());
            let whole = match (&make, of) {
                (Make::Case(case), Type::Bool) => Missing::Case(if *case == 0 { "true" } else { "false" }.into(), vec![], vec![]),
                (Make::Case(case), Type::Made(id, _)) => {
                    let info = &self.world.cases(*id)[*case];
                    Missing::Case(info.name.clone(), info.fields.iter().map(|field| field.name.clone()).collect(), found)
                }
                (Make::Items(_), _) => Missing::List(found),
                _ => Missing::Other,
            };
            Some(std::iter::once(whole).chain(rest).collect())
        })
    }

    /// The types of what stands inside a value made like this.
    fn inside(&self, of: &Type, make: &Make) -> Vec<Type> {
        match (make, of) {
            (Make::Case(case), Type::Made(id, inside)) => self.world.case_fields(*id, inside, *case).into_iter().map(|field| field.of).collect(),
            (Make::Items(count), Type::Made(_, inside)) => vec![inside[0].clone(); *count],
            _ => vec![],
        }
    }
}

/// The errors that a pattern is for.
fn errors_of(pattern: &Pattern, caught: &Fails) -> Fails {
    match pattern {
        Pattern::Error { error, .. } => Fails::from([Fail::Known(*error)]),
        Pattern::Errors => caught.iter().filter(|fail| matches!(fail, Fail::Generic(_))).copied().collect(),
        Pattern::As(inner, _) => errors_of(inner, caught),
        Pattern::Either(patterns) => patterns.iter().flat_map(|pattern| errors_of(pattern, caught)).collect(),
        _ => Fails::new(),
    }
}

/// Whether a type has numbers written like this.
fn holds(num: Num, digits: &str) -> bool {
    !num.is_whole() || !digits.contains(['.', 'e'])
}

/// What a pattern asks of a value, without its names.
#[derive(Clone, PartialEq, Debug)]
enum Shape {
    Any,
    Of(Make, Vec<Shape>),
    /// A case, with shapes for some of its fields.
    Case(usize, Vec<(usize, Shape)>),
    Either(Vec<Shape>),
}

/// How a value is made.
#[derive(Clone, PartialEq, Debug)]
enum Make {
    /// A case, or 0 for `true` and 1 for `false`.
    Case(usize),
    Numbers(Amount, Amount, bool),
    /// Letters, and `None` where any text fits.
    Text(Vec<Option<char>>),
    /// A list with this many items.
    Items(usize),
    /// A list with at least this many.
    Longer(usize),
}

impl Make {
    fn items(&self) -> usize {
        if let Make::Items(count) | Make::Longer(count) = self { *count } else { 0 }
    }

    /// Whether everything made like the other is also made like this.
    fn covers(&self, other: &Make) -> bool {
        match (self, other) {
            (Make::Numbers(from, end, whole), Make::Numbers(other_from, other_end, other_whole)) => {
                self == other || from.at_most(other_from) && (other_end.below(end) || other_end.at_most(end) && (*whole || !*other_whole))
            }
            (Make::Longer(least), Make::Items(count)) => least <= count,
            (Make::Text(own), Make::Text(other)) => text_covers(own, other),
            _ => self == other,
        }
    }
}

/// Whether a text pattern fits every text that the other fits. What stands for any
/// text in the other can only be taken by what stands for any text here.
fn text_covers(own: &[Option<char>], other: &[Option<char>]) -> bool {
    // Which starts of `own` fit the part of `other` read so far.
    let skip = |fits: &mut Vec<bool>| (0..own.len()).for_each(|at| fits[at + 1] |= fits[at] && own[at].is_none());
    let mut fits = vec![false; own.len() + 1];
    fits[0] = true;
    skip(&mut fits);
    for letter in other {
        let mut next = vec![false; own.len() + 1];
        for (at, wanted) in own.iter().enumerate() {
            if wanted.is_none() {
                next[at] |= fits[at];
            } else if wanted == letter {
                next[at + 1] |= fits[at];
            }
        }
        skip(&mut next);
        fits = next;
    }
    fits[own.len()]
}

impl Shape {
    fn fits_all(&self) -> bool {
        match self {
            Shape::Any => true,
            Shape::Either(shapes) => shapes.iter().any(Shape::fits_all),
            _ => false,
        }
    }

    fn makes(&self, found: &mut Vec<Make>) {
        match self {
            Shape::Any => {}
            Shape::Of(make, _) => found.push(make.clone()),
            Shape::Case(case, _) => found.push(Make::Case(*case)),
            Shape::Either(shapes) => shapes.iter().for_each(|shape| shape.makes(found)),
        }
    }

    /// What this asks of the insides of a value made like this, for each way it fits.
    fn as_made(&self, make: &Make, count: usize) -> Vec<Vec<Shape>> {
        match self {
            Shape::Any => vec![vec![Shape::Any; count]],
            Shape::Either(shapes) => shapes.iter().flat_map(|shape| shape.as_made(make, count)).collect(),
            Shape::Case(case, fields) if Make::Case(*case) == *make => {
                let mut inside = vec![Shape::Any; count];
                fields.iter().for_each(|(index, shape)| inside[*index] = shape.clone());
                vec![inside]
            }
            Shape::Of(own, shapes) if own.covers(make) => {
                let mut inside = shapes.clone();
                inside.resize(count, Shape::Any);
                vec![inside]
            }
            _ => vec![],
        }
    }
}

/// A number in a pattern, held exactly where that is easy.
#[derive(Clone, PartialEq, Debug)]
enum Amount {
    /// In millionths of a millionth.
    Exact(i128),
    Written(String),
}

impl Amount {
    fn of(digits: &str) -> Amount {
        const PLACES: usize = 12;
        let exact = || {
            let (whole, part) = digits.split_once('.').unwrap_or((digits, ""));
            if part.len() > PLACES {
                return None;
            }
            format!("{whole}{part}{}", "0".repeat(PLACES - part.len())).parse().ok()
        };
        exact().map_or_else(|| Amount::Written(digits.into()), Amount::Exact)
    }

    fn below(&self, other: &Amount) -> bool {
        matches!((self, other), (Amount::Exact(a), Amount::Exact(b)) if a < b)
    }

    fn at_most(&self, other: &Amount) -> bool {
        self == other || self.below(other)
    }
}

/// A value that no branch fits, as far as it matters.
#[derive(Debug)]
enum Missing {
    Any,
    /// Any but the numbers or texts that branches are for.
    Other,
    Case(String, Vec<String>, Vec<Missing>),
    List(Vec<Missing>),
}

impl Missing {
    fn words(&self) -> String {
        if self.is_every() { format!("every {}", self.shown()) } else { self.shown() }
    }

    fn is_every(&self) -> bool {
        match self {
            Missing::Any => false,
            Missing::Other => true,
            Missing::Case(_, _, inside) | Missing::List(inside) => inside.iter().any(Missing::is_every),
        }
    }

    fn shown(&self) -> String {
        match self {
            Missing::Any | Missing::Other => "_".into(),
            Missing::Case(name, _, inside) if inside.iter().all(|inner| matches!(inner, Missing::Any)) => name.clone(),
            Missing::Case(name, _, inside) if inside.len() == 1 && !matches!(inside[0], Missing::Other) => format!("{name}({})", inside[0].shown()),
            Missing::Case(name, fields, inside) => {
                let fields = fields.iter().zip(inside).filter(|(_, inner)| !matches!(inner, Missing::Any));
                let fields: Vec<String> = fields.map(|(field, inner)| format!("{field}: {}", inner.shown())).collect();
                format!("{name}({})", fields.join(", "))
            }
            Missing::List(items) => format!("[{}]", items.iter().map(Missing::shown).collect::<Vec<_>>().join(", ")),
        }
    }
}
