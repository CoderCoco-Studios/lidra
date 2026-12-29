//! What a Rust type is in Lidra.

use super::*;

impl<'d> Reader<'d> {
    /// A type with all the lifetimes it asks for.
    pub(super) fn whole(&self, path: &str, inner: &Data) -> String {
        let count = generics(inner).iter().filter(|param| is_lifetime(param)).count();
        if count == 0 { path.into() } else { format!("{path}<{}>", vec!["'static"; count].join(", ")) }
    }

    pub(super) fn impls(&self, id: &str) -> Vec<&'d Data> {
        let Some((_, _, inner)) = self.item(id) else { return vec![] };
        let all = list(inner.get("impls")).iter().filter_map(|of| self.item(self::id(Some(of)))).map(|(_, _, inner)| inner);
        all.filter(|of| !is(of, "is_negative") && !is(of, "is_synthetic") && matches!(of.get("blanket_impl"), None | Some(Data::Null))).collect()
    }

    pub(super) fn has(&self, id: &str, what: &str) -> bool {
        self.trait_of(id, what).is_some()
    }

    pub(super) fn trait_of(&self, id: &str, what: &str) -> Option<&'d Data> {
        self.impls(id).into_iter().find(|of| of.get("trait").is_some_and(|of| last(text(of, "path")) == what))
    }

    /// The items of an iterator, if a type is one.
    // @spec RUST-005
    pub(super) fn items_of(&self, id: &str) -> Option<&'d Data> {
        let of = self.trait_of(id, "Iterator")?;
        list(of.get("items")).iter().filter_map(|item| self.item(self::id(Some(item)))).find(|(item, kind, _)| *kind == "assoc_type" && text(item, "name") == "Item").and_then(|(_, _, inner)| inner.get("type"))
    }

    /// Whether some function changes a value of this type where it is.
    pub(super) fn changes(&self, id: &str) -> bool {
        self.has(id, "Drop")
            || self.impls(id).iter().filter(|of| matches!(of.get("trait"), None | Some(Data::Null))).flat_map(|of| list(of.get("items"))).filter_map(|item| self.item(self::id(Some(item)))).any(|(item, kind, inner)| {
                let first = list(inner.get("sig").and_then(|sig| sig.get("inputs"))).first();
                kind == "function" && item.get("visibility").and_then(Data::text) == Some("public") && matches!(first, Some(Data::Items(first)) if first[0].text() == Some("self") && first[1].get("borrowed_ref").is_some_and(|of| is(of, "is_mutable")))
            })
    }

    pub(super) fn fields(&self, items: &[Data], tuple: bool, place: &Place<'d>) -> Option<Vec<Field>> {
        let mut fields = Vec::new();
        for (at, field) in items.iter().enumerate() {
            let (item, _, inner) = self.item(id(Some(field)))?;
            let shown = self.kind(inner, place).ok()?;
            if shown.reads {
                return None;
            }
            let theirs = text(item, "name").to_string();
            let name = if tuple { PLACES.get(at)?.to_string() } else { own(&theirs) };
            fields.push(Field { name, theirs, kind: shown.kind });
        }
        Some(fields)
    }

    /// What a type is in Lidra.
    // @spec RUST-003
    pub(super) fn body(&self, id: &str, name: &str, kind: &str, inner: &'d Data, deep: usize) -> Body {
        if let Some(item) = self.items_of(id) {
            let (_, fails, its) = self.result(Some(item), &Place::default());
            return Body::Items(fails.map(|fails| self.faults(fails, &its)));
        }
        let place = Place { own: Some(self.named(name, self.whole(&self.public[id], inner), inner)), group: name.into(), ..Place::default() };
        let open = |id: &str| self.index.get(id).is_some_and(|item| !list(item.get("attrs")).iter().any(|attr| one(attr).0 == "non_exhaustive"));
        if kind == "enum" {
            let mut cases = Vec::new();
            for case in list(inner.get("variants")) {
                let Some((item, _, inner)) = self.item(self::id(Some(case))) else { return Body::Held };
                let theirs = text(item, "name");
                let (how, of) = one(inner.get("kind").unwrap_or(&Data::Null));
                let fields = match how {
                    "tuple" => self.fields(list(Some(of)), true, &place),
                    "struct" => self.fields(list(of.get("fields")), false, &place),
                    _ => Some(vec![]),
                };
                let Some(fields) = fields else { return Body::Held };
                let taken = known(theirs) || self.names.values().any(|known| known == theirs);
                cases.push((if taken { format!("{name}{theirs}") } else { camel(theirs) }, theirs.to_string(), fields));
            }
            return if cases.is_empty() || !open(id) && cases.iter().any(|(_, _, fields)| !fields.is_empty()) && self.changes(id) { Body::Held } else { Body::Cases(cases) };
        }
        let (how, of) = one(inner.get("kind").unwrap_or(&Data::Null));
        let fields = match how {
            _ if kind != "struct" || !open(id) || self.changes(id) || deep > 8 => None,
            "tuple" if !list(Some(of)).contains(&Data::Null) => self.fields(list(Some(of)), true, &place),
            "plain" if !is(of, "has_stripped_fields") => self.fields(list(of.get("fields")), false, &place),
            _ => None,
        };
        match fields {
            // One with a part that stays in the library stays there too.
            Some(fields) if !fields.is_empty() && !fields.iter().any(|field| self.stays(&field.kind, deep)) => Body::Record(fields),
            _ => Body::Held,
        }
    }

    /// Whether a type as Lidra writes it names one that stays in the library.
    pub(super) fn stays(&self, kind: &str, deep: usize) -> bool {
        kind.split(|letter: char| !letter.is_alphanumeric()).any(|word| {
            let Some((id, name)) = self.names.iter().find(|(_, name)| *name == word) else { return false };
            let Some((_, kind, inner)) = self.item(id) else { return true };
            deep < 8 && match self.body(id, name, kind, inner, deep + 1) {
                Body::Held | Body::Items(_) => true,
                Body::Record(_) => false,
                Body::Cases(cases) => cases.iter().flat_map(|(_, _, fields)| fields).any(|field| field.kind != *name && self.stays(&field.kind, deep + 1)),
            }
        })
    }

    pub(super) fn named(&self, name: &str, rust: String, inner: &Data) -> Shown {
        let borrows = generics(inner).iter().any(is_lifetime);
        Shown { rust, kind: name.into(), borrows, uses: BTreeSet::from([name.to_string()]), ..Shown::default() }
    }

    // ---- Types ----

    pub(super) fn kind(&self, of: &'d Data, place: &Place<'d>) -> Way {
        let place = &Place { deep: place.deep + 1, ..place.clone() };
        let cannot = || Err(format!("{}, for which Lidra has no type", said(of)));
        if place.deep > 12 {
            return cannot();
        }
        let (what, inner) = one(of);
        let plain = |rust: &str, kind: &str| Ok(Shown { rust: rust.into(), kind: kind.into(), ..Shown::default() });
        match what {
            "primitive" => {
                let name = inner.text().unwrap_or_default();
                let kind = match name {
                    "bool" => "Bool",
                    "char" => "Text",
                    "i8" => "Int8",
                    "i16" => "Int16",
                    "i32" => "Int32",
                    "u8" => "UInt8",
                    "u16" => "UInt16",
                    "u32" => "UInt32",
                    "u64" => "UInt64",
                    "i64" | "isize" | "usize" => "Int",
                    "f32" => "Float32",
                    "f64" => "Float",
                    _ => return cannot(),
                };
                plain(name, kind)
            }
            "tuple" => {
                let parts = list(Some(inner));
                if parts.is_empty() {
                    return plain("()", "");
                }
                let mut made = Shown::default();
                let mut fields = Vec::new();
                for (at, part) in parts.iter().enumerate() {
                    let shown = self.kind(part, &Place { group: format!("{}{}", place.group, camel(PLACES.get(at).unwrap_or(&""))), ..place.clone() })?;
                    let Some(name) = PLACES.get(at).filter(|_| !shown.reads && !shown.kind.is_empty()) else { return cannot() };
                    made.rust += &format!("{}, ", shown.rust);
                    made.borrows |= shown.borrows;
                    made.uses.extend(shown.uses);
                    fields.push(Field { name: name.to_string(), theirs: at.to_string(), kind: shown.kind });
                }
                made.rust = format!("({})", made.rust.trim_end());
                made.kind = place.group.clone();
                while known(&made.kind) || self.names.values().any(|name| *name == made.kind) {
                    made.kind += "Parts";
                }
                self.grouped.borrow_mut().insert(made.kind.clone(), fields);
                Ok(made)
            }
            "array" => {
                let shown = self.kind(inner.get("type").unwrap_or(&Data::Null), place)?;
                let kind = if shown.rust == "u8" { "Bytes".into() } else { format!("List<{}>", shown.kind) };
                self.over(shown, |rust| format!("[{rust}; {}]", text(inner, "len")), kind)
            }
            "slice" => Err(format!("{}, whose size Rust does not know", said(of))),
            "borrowed_ref" => self.lent(of, inner, place),
            "generic" => {
                let name = inner.text().unwrap_or_default();
                if let Some((_, given)) = place.given.iter().find(|(known, _)| *known == name) {
                    return self.kind(given, &Place { given: vec![], ..place.clone() });
                }
                if name == "Self" {
                    return place.own.clone().ok_or_else(|| "Self, which is not known here".into());
                }
                let bounds = place.generics.iter().find(|(known, _)| *known == name).map(|(_, bounds)| bounds.clone()).unwrap_or_default();
                self.asked(&bounds, place).unwrap_or_else(|| self.bound(&bounds, place).ok_or_else(|| format!("{name}, a type that each call would have to name")))
            }
            "impl_trait" => {
                let bounds: Vec<&Data> = list(Some(inner)).iter().collect();
                self.asked(&bounds, place).unwrap_or_else(|| self.bound(&bounds, place).ok_or_else(|| format!("{}, a type that each call would have to name", said(of))))
            }
            "qualified_path" => {
                let (name, on) = (text(inner, "name"), inner.get("self_type").unwrap_or(&Data::Null));
                let (_, generic) = one(on);
                if let Some((_, bounds)) = place.items.iter().find(|(known, _)| name == "Item" && Some(*known) == generic.text()) {
                    return self.bound(bounds, place).ok_or_else(|| format!("{}, a type that each call would have to name", said(of)));
                }
                Err(format!("{}, a type that each call would have to name", said(of)))
            }
            "resolved_path" => self.path(of, inner, place),
            "dyn_trait" => self.given(&list(inner.get("traits")).iter().collect::<Vec<_>>(), place, false).unwrap_or_else(cannot),
            "function_pointer" => Err("a plain pointer to a function, which has no room for one of the program's".into()),
            _ => cannot(),
        }
    }

    pub(super) fn over(&self, inside: Shown, rust: impl Fn(&str) -> String, kind: String) -> Way {
        if inside.reads || inside.writes || inside.streams || inside.kind.is_empty() || inside.take.is_some() || inside.pass.as_ref().is_some_and(|pass| pass != "§") {
            return Err(format!("{}, for which Lidra has no type", rust(&inside.rust)));
        }
        Ok(Shown { rust: rust(&inside.rust), kind, ..inside })
    }
}
