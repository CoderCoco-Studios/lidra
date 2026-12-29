//! Where a name or a part of one is, and how a line changes it.

use super::*;

impl<'m, 'w> Writer<'m, 'w> {
    pub(super) fn is_map(&self, owner: &Type) -> bool {
        self.maker.shapes.world.inside(&self.fill.of_type(owner), self.maker.shapes.world.known.map).is_some()
    }

    pub(super) fn is_bytes(&self, owner: &Type) -> bool {
        self.maker.shapes.world.inside(&self.fill.of_type(owner), self.maker.shapes.world.known.bytes).is_some()
    }

    pub(super) fn is_pool(&self, owner: &Type) -> bool {
        self.maker.shapes.world.inside(&self.fill.of_type(owner), self.maker.shapes.world.known.pool).is_some()
    }

    /// A function of the runtime that finds something in a list, a map, a pool or bytes.
    pub(super) fn finder(&mut self, does: &str, owner: &Type) -> String {
        let holder = match () {
            _ if self.is_map(owner) => "map",
            _ if self.is_bytes(owner) => "bytes",
            _ if self.is_pool(owner) => {
                if let Type::Made(_, inside) = self.fill.of_type(owner) {
                    self.maker.shapes.pool_parts(&inside[0]);
                }
                "pool"
            }
            _ => "list",
        };
        self.owner_native(&format!("{holder}_{does}"), owner)
    }

    /// A function of the runtime for what a list or map holds.
    pub(super) fn owner_native(&mut self, name: &str, owner: &Type) -> String {
        let Type::Made(_, inside) = self.fill.of_type(owner) else { return name.into() };
        self.maker.shapes.native(name, &inside)
    }

    /// Lines that find the place that holds the last part of a path, making sure on
    /// the way that nothing else holds what will change. Each place is `p` and a number.
    pub(super) fn opened(&mut self, on: LocalId, path: &[Step], keys: &[Option<Var>], site: &Code, args: &mut Args) -> Vec<Line> {
        let of = self.vars[on].of.clone();
        let mut lines = vec![set(Code::To, Code::Arg(0)), let_("p0", code::of(of).at(), Code::To.place())];
        for (at, step) in path.iter().enumerate().take(path.len() - 1) {
            lines.extend(self.stepped(step, at, keys[at], site, &format!("p{}", at + 1), args));
        }
        lines
    }

    /// Lines that go from a place to one inside it.
    pub(super) fn stepped(&mut self, step: &Step, at: usize, key: Option<Var>, site: &Code, to: &str, args: &mut Args) -> Vec<Line> {
        let from = || name(format!("p{at}"));
        match step {
            Step::Field(owner, index) => {
                let owner = self.fill.of_type(owner);
                let of = self.maker.shapes.field(&owner, *index);
                let of = self.maker.shapes.of(&of).at();
                let part = format!("f{index}");
                if self.maker.shapes.is_plain(&owner) {
                    return vec![let_(to, of, from().through(part).place())];
                }
                let open = call!(format!("open_{}", self.maker.shapes.name(&owner)), from().there());
                vec![set(from().there(), open), let_(to, of, from().there().through(part).place())]
            }
            Step::Item(owner, _) => {
                let filled = self.fill.of_type(owner);
                let Type::Made(_, inside) = &filled else { return vec![] };
                let is_map = self.is_map(owner);
                let of = self.maker.shapes.of(&inside[usize::from(is_map)]).at();
                let place = self.finder("place", owner);
                args.push((key.unwrap_or_default(), Mode::Borrow));
                vec![let_(to, of, call!(place, from(), Code::Arg(args.len() - 1), site))]
            }
        }
    }

    /// Where a line changes a part of a name to a new form of the same part, takes
    /// the part out first, so that it can change where it is. Gives the new form.
    // @spec MEM-010
    pub(super) fn lifted(&mut self, on: LocalId, path: &[Step], keys: &[Option<Var>], value: &Value, site: &Code) -> Option<Var> {
        let mut value = value.clone();
        let mut found = Found::default();
        find(&mut value, on, path, &mut found);
        let of = self.fill.of_type(&found.of.clone()?);
        if found.others > 0 || found.places != 1 || found.leaves || self.maker.shapes.is_plain(&of) {
            return None;
        }
        let mut args = vec![(on, Mode::Own)];
        let last = path.len() - 1;
        let lines = self.opened(on, path, keys, site, &mut args);
        self.fill_in(on, vec![Line::Scope(lines)], args);
        // Every holder on the way is alone now, so the place has a name.
        let mut at = Code::Arg(0);
        let mut args = vec![(on, Mode::Borrow)];
        for (step, key) in path[..last].iter().zip(keys) {
            at = match step {
                Step::Field(owner, index) => {
                    let owner = self.fill.of_type(owner);
                    at.field(self.maker.shapes.is_plain(&owner), format!("f{index}"))
                }
                Step::Item(owner, _) => {
                    let place = self.finder("place", owner);
                    args.push((key.unwrap_or_default(), Mode::Borrow));
                    call!(place, at.place(), Code::Arg(args.len() - 1), site).there()
                }
            };
        }
        let lines = match &path[last] {
            Step::Field(owner, index) => {
                let owner = self.fill.of_type(owner);
                let plain = self.maker.shapes.is_plain(&owner);
                let part = at.clone().field(plain, format!("f{index}"));
                let mut lines = if plain { vec![] } else { vec![set(&at, call!(format!("open_{}", self.maker.shapes.name(&owner)), &at))] };
                lines.extend([set(Code::To, &part), Line::Clear(part)]);
                lines
            }
            Step::Item(owner, _) => {
                let lift = self.finder("lift", owner);
                args.push((keys[last].unwrap_or_default(), Mode::Borrow));
                vec![set(Code::To, call!(lift, at.place(), Code::Arg(args.len() - 1)))]
            }
        };
        let part = self.new_var(&of);
        self.fill_in(part, lines, args);
        put(&mut value, on, path, part);
        Some(self.value(&value, false))
    }

    // ---- Naming a value ----

    /// Where a value is, if it is a name or a part of one.
    pub(super) fn spot(&mut self, value: &Value) -> Option<Spot> {
        match &value.kind {
            Kind::Local(id) => Some(self.spot_of(*id)),
            Kind::Const(id) => Some(Spot { base: None, code: self.maker.constant(*id).into() }),
            Kind::Unwrap(inner) => Some(self.spot_or_made(inner)),
            Kind::Field(on, index) => {
                let of = self.of(on);
                let index = self.place_of(&on.of, *index);
                let plain = self.maker.shapes.is_plain(&of);
                Some(self.spot_or_made(on).with(|on| on.field(plain, format!("f{index}"))))
            }
            Kind::ErrorField(on, index) => {
                let Type::Error(id) = self.of(on) else { return None };
                let error = self.maker.error(id);
                Some(self.spot_or_made(on).with(|on| on.cast(whole(error)).through(format!("f{index}"))))
            }
            _ => None,
        }
    }

    /// Where a field is. What is known of a name in `< >` are the fields of its parts,
    /// which stand elsewhere in each type that has them.
    // @spec REUSE-010
    pub(super) fn place_of(&self, of: &Type, index: usize) -> usize {
        let (Type::Generic(id), Type::Made(made, inside)) = (of, self.fill.of_type(of)) else { return index };
        let world = self.maker.shapes.world;
        let name = &world.part_fields(*id)[index].name;
        world.fields(made, &inside).and_then(|fields| fields.iter().position(|field| field.name == *name)).unwrap_or(index)
    }

    pub(super) fn spot_of(&self, var: Var) -> Spot {
        if self.vars[var].counted { Spot { base: Some(var), code: Code::Arg(0) } } else { Spot { base: None, code: Code::Var(var) } }
    }

    pub(super) fn spot_or_made(&mut self, value: &Value) -> Spot {
        if let Some(spot) = self.spot(value) {
            return spot;
        }
        let made = self.value(value, false);
        self.spot_of(made)
    }

    /// The code of a spot among what else a step uses.
    pub(super) fn spelled(spot: &Spot, args: &mut Args) -> Code {
        let Some(base) = spot.base else { return spot.code.clone() };
        args.push((base, Mode::Borrow));
        spot.code.clone().using(args.len() - 1)
    }
}

/// What a line's value does with the part that the line changes.
#[derive(Default)]
pub(super) struct Found {
    /// How often it uses the part, and what type that gives.
    places: usize,
    of: Option<Type>,
    /// How often it uses the rest of the name.
    others: usize,
    /// Whether it may leave without finishing the line, or change something itself.
    leaves: bool,
}

/// Looks for a part of a name in a value.
pub(super) fn find(value: &mut Value, name: LocalId, path: &[Step], found: &mut Found) {
    if is_part(value, name, path) {
        found.places += 1;
        found.of = Some(value.of.clone());
        return;
    }
    match &value.kind {
        Kind::Local(id) | Kind::Lend { name: id, .. } if *id == name => found.others += 1,
        Kind::If { .. } | Kind::Match(_) | Kind::With { .. } | Kind::Together(_) | Kind::Break | Kind::Continue => found.leaves = true,
        _ => {}
    }
    value.kind.each_mut(&mut |part| match part {
        Part::Value(value) => find(value, name, path, found),
        Part::Body(_) => found.leaves = true,
    });
}

/// Puts a variable in place of the part, which `find` left as the only one of its kind.
pub(super) fn put(value: &mut Value, name: LocalId, path: &[Step], part: Var) {
    if is_part(value, name, path) {
        value.kind = Kind::Local(part);
        return;
    }
    value.kind.each_mut(&mut |inner| {
        if let Part::Value(value) = inner {
            put(value, name, path, part);
        }
    });
}

pub(super) fn is_part(value: &Value, name: LocalId, path: &[Step]) -> bool {
    let Some((last, before)) = path.split_last() else { return matches!(value.kind, Kind::Local(id) if id == name) };
    match (&value.kind, last) {
        (Kind::Field(on, index), Step::Field(_, wanted)) => index == wanted && is_part(on, name, before),
        (Kind::Item(on, key), Step::Item(_, wanted)) => same_key(key, wanted) && is_part(on, name, before),
        _ => false,
    }
}

/// Whether two keys are surely the same value.
pub(super) fn same_key(a: &Value, b: &Value) -> bool {
    match (&a.kind, &b.kind) {
        (Kind::Local(a), Kind::Local(b)) => a == b,
        (Kind::Const(a), Kind::Const(b)) => a == b,
        (Kind::Number(a), Kind::Number(b)) => a == b,
        (Kind::Field(a, i), Kind::Field(b, j)) => i == j && same_key(a, b),
        (Kind::Unwrap(a), Kind::Unwrap(b)) => same_key(a, b),
        (Kind::Text(a), Kind::Text(b)) => matches!((&a[..], &b[..]), ([TextPart::Plain(a)], [TextPart::Plain(b)]) if a == b),
        _ => false,
    }
}

/// Whether working out a value can give a name a new one.
pub(super) fn changes(value: &Value) -> bool {
    fn in_body(body: &mut Body) -> bool {
        body.lines.iter_mut().any(|line| match &mut line.kind {
            LineKind::Change { .. } => true,
            LineKind::Set(_, value) | LineKind::Value(value) | LineKind::Check(value) => inside(value),
            LineKind::Swap(_) => true,
            LineKind::Step(_) => false,
            LineKind::For { over, body, .. } => inside(over) || in_body(body),
            LineKind::While { test, body } => inside(test) || in_body(body),
        })
    }
    fn inside(value: &mut Value) -> bool {
        let mut found = matches!(value.kind, Kind::Lend { .. });
        value.kind.each_mut(&mut |part| {
            found |= match part {
                Part::Value(value) => inside(value),
                Part::Body(body) => in_body(body),
            };
        });
        found
    }
    match &value.kind {
        Kind::Local(_) | Kind::Const(_) | Kind::Number(_) | Kind::Bool(_) | Kind::Function(_) | Kind::Named(..) => false,
        Kind::Field(on, _) | Kind::Unwrap(on) => changes(on),
        _ => inside(&mut value.clone()),
    }
}
