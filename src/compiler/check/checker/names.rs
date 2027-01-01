//! The places of a function and the names made in them.

use super::*;

impl<'a> Checker<'a> {
    pub fn enter(&mut self, kind: PlaceKind, name: &str) {
        self.place = Place { kind, name: name.into(), ..Place::default() };
    }

    /// Ends a place, reporting names that nothing used.
    pub fn leave(&mut self) -> Code {
        let place = std::mem::take(&mut self.place);
        self.unused_names(&place);
        Code { params: vec![], locals: place.locals, body: Body::default() }
    }

    // @spec STR-016, LANG-052
    pub fn unused_names(&mut self, place: &Place) {
        if self.file == 0 {
            return;
        }
        for (local, about) in place.locals.iter().zip(&place.about) {
            if local.name == "_" || about.kind == LocalKind::State {
                continue;
            }
            if !about.used {
                let changed = if about.changed { "is changed but never read" } else { "is never used" };
                self.problems.push(Problem::new(about.span, format!("{} {changed}", local.name)).note("try: _ in its place, or take it out"));
            } else if about.kind == LocalKind::Var && !about.changed {
                self.report(about.span, format!("{} never changes, so it is a const", local.name));
            }
        }
    }

    /// Makes a name in this place.
    // @spec STR-015, STR-017
    pub fn local(&mut self, name: &str, span: Span, of: Type, kind: LocalKind) -> LocalId {
        // Typings are written after a library, which knows no such rule.
        if name != "_" && self.file > 0 && self.world.trees[self.file].library.is_none() {
            self.not_system(self.file, &Name { text: name.into(), span });
            if let Some((what, line)) = self.taken(name) {
                let line = line.map_or(String::new(), |line| format!(" on line {line}"));
                self.report(span, format!("{name} is already {what}{line}, and one name means one thing"));
            }
        }
        self.place.locals.push(Local { name: name.into(), of, lent: kind == LocalKind::Lent });
        self.place.about.push(About { span, kind, used: false, changed: false, errors: None });
        let id = self.place.locals.len() - 1;
        if name != "_" {
            self.place.scope.push(id);
        }
        id
    }

    /// Makes a parameter, which can change if the call lends it.
    // @spec PTR-001
    pub fn param(&mut self, name: &str, span: Span, of: &Type) -> LocalId {
        match of {
            Type::Lent(inner) => self.local(name, span, Type::clone(inner), LocalKind::Lent),
            _ => self.local(name, span, of.clone(), LocalKind::Param),
        }
    }

    /// What a name already is here, and on which line of this file.
    pub fn taken(&self, name: &str) -> Option<(&'static str, Option<usize>)> {
        let line = |span: Span| Some(self.world.files.line(span)).filter(|_| span.file as usize == self.file);
        let mut place = Some(&self.place);
        while let Some(here) = place {
            if let Some(id) = here.scope.iter().rev().find(|id| here.locals[**id].name == name) {
                let what = match here.about[*id].kind {
                    LocalKind::Param | LocalKind::Lent => "a parameter",
                    LocalKind::Const => "a const",
                    LocalKind::Var => "a var",
                    LocalKind::Name => "a name",
                    LocalKind::State => "a state",
                };
                return Some((what, line(here.about[*id].span)));
            }
            if let Some((_, state)) = here.state {
                if self.world.fields(state, &[]).is_some_and(|fields| fields.iter().any(|field| field.name == name)) {
                    return Some(("a state", None));
                }
            }
            place = here.outer.as_deref();
        }
        let meaning = *self.world.names[self.file].get(name)?;
        if let Some((_, import, _)) = self.imported.iter().find(|(file, known, _)| *file == self.file && known.text == name) {
            return Some(("imported", line(import.span)));
        }
        let span = match meaning {
            Meaning::Function(id) => self.world.functions[id].tree.name.span,
            Meaning::Const(id) => self.world.consts[id].span,
            Meaning::Packed(_) => Span::default(),
            _ => return None,
        };
        Some((self.what(meaning), line(span)))
    }
}
