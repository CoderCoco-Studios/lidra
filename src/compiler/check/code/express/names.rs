//! Checks a name: a local, a state, or something the file declares.

use super::*;

impl<'a> Checker<'a> {
    // @spec LANG-020, APP-004
    pub(super) fn name(&mut self, span: Span, name: &str, wanted: Option<&Type>) -> Value {
        if name == "_" {
            self.report(span, "_ stands for a value that is not needed, so there is nothing to use");
            return Value::wrong(span);
        }
        if name.starts_with(|first: char| first.is_ascii_uppercase()) {
            return self.capital(span, name, wanted);
        }
        if let Some(value) = self.local_value(span, name) {
            return value;
        }
        if let Some(id) = self.own_action(name) {
            return self.function_value(span, id, wanted);
        }
        if let Some(meaning) = self.world.names[self.file].get(name).copied() {
            self.uses(name);
            return match meaning {
                Meaning::Const(id) => {
                    let of = self.constant(id);
                    Value::new(Kind::Const(id), of, span)
                }
                Meaning::Function(id) => self.function_value(span, id, wanted),
                Meaning::Packed(at) => {
                    let path = &self.world.packed[at];
                    let short = path.strip_prefix(&self.world.files.0[self.file].folder).unwrap_or(path).to_string_lossy().into_owned();
                    let fields = vec![Value::new(Kind::Text(vec![TextPart::Plain(short)]), Type::Text, span), Value::new(Kind::Number(at.to_string()), Type::INT, span)];
                    Value::new(Kind::Record { fields, rules: Rules::None }, self.core_type("PackedFile"), span)
                }
                _ => Value::wrong(span),
            };
        }
        if !self.no_value_yet(span, name) {
            if self.state_named(self.file, name) {
                let app = self.world.trees[crate::compiler::check::checker::home(self.world.trees, self.file)].module.as_ref().map_or("", |module| &module.name.text);
                let how = if self.in_a_view() { "a view sees it only through an input" } else { "a function sees it only through a parameter" };
                self.report(span, format!("{name} is state, so {how} of type {app}"));
            } else {
                let known = self.known_names();
                let problem = Problem::new(span, format!("nothing here is called {name}")).suggest(name, known.iter().map(String::as_str));
                self.problems.push(problem);
            }
        }
        Value::wrong(span)
    }

    /// The value of a name from this function or of a state, if there is one.
    pub fn local_value(&mut self, span: Span, name: &str) -> Option<Value> {
        if let Some(found) = self.find_local(name, span) {
            return Some(match found {
                Some(id) => {
                    self.place.about[id].used = true;
                    Value::new(Kind::Local(id), self.place.locals[id].of.clone(), span)
                }
                None => Value::wrong(span),
            });
        }
        self.state_part(span, name)
    }

    /// Reports a name used in the value it is being given.
    // @spec EXPR-076, EXPR-083
    pub fn no_value_yet(&mut self, span: Span, name: &str) -> bool {
        if self.made_beside(span, name) {
            return true;
        }
        let defines = |place: &Place| place.defining.iter().any(|known| known == name);
        if defines(&self.place) {
            let message = if self.place.kind == PlaceKind::Start {
                format!("the value of {} is worked out while building, so it cannot use {name}", self.place.name)
            } else {
                format!("{name} has no value yet, so it cannot use itself")
            };
            self.report(span, message);
            return true;
        }
        let mut place = self.place.outer.as_deref();
        while let Some(outer) = place {
            if defines(outer) {
                self.report(span, format!("{name} cannot use itself. Make it a recursive fn with a name"));
                return true;
            }
            place = outer.outer.as_deref();
        }
        false
    }

    /// The names that could stand here, for a suggestion.
    pub fn known_names(&self) -> Vec<String> {
        let mut known: Vec<String> = Vec::new();
        let mut place = Some(&self.place);
        while let Some(here) = place {
            known.extend(here.scope.iter().map(|id| here.locals[*id].name.clone()));
            if let Some((_, state)) = here.state {
                known.extend(self.world.fields(state, &[]).unwrap_or_default().into_iter().map(|field| field.name));
            }
            place = here.outer.as_deref();
        }
        let usable = self.world.names[self.file].iter().filter(|(name, meaning)| matches!(meaning, Meaning::Function(_) | Meaning::Const(_) | Meaning::Packed(_)) && *name != "main");
        known.extend(usable.map(|(name, _)| name.clone()));
        known.sort();
        known
    }

    /// Finds a name in this place, or takes it from around a function value.
    /// Gives `Some(None)` once it has reported why the name cannot be taken.
    // @spec EXPR-083, EXPR-084
    pub fn find_local(&mut self, name: &str, span: Span) -> Option<Option<LocalId>> {
        if let Some(id) = self.place.scope.iter().rev().find(|id| self.place.locals[**id].name == name) {
            return Some(Some(*id));
        }
        if let Some((_, inside)) = self.place.takes.iter().find(|(_, inside)| self.place.locals[*inside].name == name) {
            return Some(Some(*inside));
        }
        let outer = self.place.outer.take()?;
        let mut inner = std::mem::replace(&mut self.place, *outer);
        let found = self.find_local(name, span);
        let mut result = found;
        if let Some(Some(id)) = found {
            self.place.about[id].used = true;
            let about = self.place.about[id].clone();
            if about.kind == LocalKind::Lent && !inner.task {
                // @spec PTR-007
                self.report(span, format!("{name} is lent to this function, so a function value cannot use it. Give its value to a const first"));
                result = Some(None);
            } else if about.kind == LocalKind::Var && !inner.task {
                self.report(span, format!("{name} is a var, so a function value cannot use it. Give its value to a const first"));
                result = Some(None);
            } else {
                inner.locals.push(Local { lent: false, ..self.place.locals[id].clone() });
                inner.about.push(About { kind: LocalKind::Const, ..about });
                let inside = inner.locals.len() - 1;
                inner.takes.push((id, inside));
                if self.place.not_zero.contains(&id) {
                    inner.not_zero.insert(inside);
                }
                result = Some(Some(inside));
            }
        }
        let outer = std::mem::replace(&mut self.place, inner);
        self.place.outer = Some(Box::new(outer));
        result
    }

    /// A state's value, where its name alone can be used.
    pub(super) fn state_part(&mut self, span: Span, name: &str) -> Option<Value> {
        if self.place.task && self.place.state.is_none() {
            // A line of a `together` sees the state as it was when the block began.
            let outer = self.place.outer.take()?;
            let inner = std::mem::replace(&mut self.place, *outer);
            let found = self.state_part(span, name);
            let outer = std::mem::replace(&mut self.place, inner);
            let mut found = found;
            if let Some(Value { kind: Kind::Field(on, _), .. }) = &mut found {
                if let Kind::Local(id) = on.kind {
                    on.kind = Kind::Local(self.take(id, &outer));
                }
            }
            self.place.outer = Some(Box::new(outer));
            return found;
        }
        let mut place = &self.place;
        let mut inside = false;
        while place.state.is_none() {
            place = place.outer.as_deref()?;
            inside = true;
        }
        let (now, state) = place.state?;
        let fields = self.world.fields(state, &[])?;
        let index = fields.iter().position(|field| field.name == name)?;
        if inside {
            self.report(span, format!("{name} is state, so a function value cannot use it. Give its value to a const first"));
            return Some(Value::wrong(span));
        }
        let whole = Value::new(Kind::Local(now), Type::Made(state, vec![]), span);
        Some(Value::new(Kind::Field(Box::new(whole), index), fields[index].of.clone(), span))
    }
}
