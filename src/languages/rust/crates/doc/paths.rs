//! What a function is lent, and the Lidra type for a path of Rust.

use super::*;

impl<'d> Reader<'d> {
    /// What a function is lent, or gives a look at.
    pub(super) fn lent(&self, of: &'d Data, inner: &'d Data, place: &Place<'d>) -> Way {
        let to = inner.get("type").unwrap_or(&Data::Null);
        let changes = is(inner, "is_mutable");
        let (what, inside) = one(to);
        let text_of = |rust: &str, kind: &str| Ok(Shown { rust: format!("&'static {rust}"), kind: kind.into(), borrows: true, ..Shown::default() });
        let lent = |shown: Shown| Shown { rust: format!("&'static {}{}", if changes { "mut " } else { "" }, shown.rust), borrows: true, ..shown };
        if changes {
            let shown = self.kind(to, place).map_err(|_| format!("{}, which it would change", said(of)))?;
            if shown.writes || shown.streams || shown.asks {
                let pass = shown.pass.clone().unwrap_or_default();
                return Ok(Shown { pass: Some(if pass.starts_with("&mut") { pass } else { format!("&mut {pass}") }), ..shown });
            }
            let stays = self.names.iter().find(|(_, name)| **name == shown.kind).is_some_and(|(id, name)| self.item(id).is_none_or(|(_, kind, inner)| matches!(self.body(id, name, kind, inner, 0), Body::Held)));
            if !stays || place.gives && !place.lends {
                return Err(format!("{}, which it would change", said(of)));
            }
            let take = format!("c.lend_to_change::<{}>()?", shown.rust);
            return Ok(Shown { take: Some(take), ..lent(shown) });
        }
        match (what, inside) {
            ("primitive", name) if name.text() == Some("str") => text_of("str", "Text"),
            ("slice", inside) => {
                let shown = self.kind(inside, place)?;
                let kind = if shown.rust == "u8" { "Bytes".into() } else { format!("List<{}>", shown.kind) };
                self.over(shown, |rust| format!("[{rust}]"), kind).map(lent)
            }
            ("resolved_path", path) if ["Path", "OsStr"].contains(&last(text(path, "path"))) && self.is_std(path) => text_of(if last(text(path, "path")) == "Path" { "Path" } else { "OsStr" }, "Text"),
            _ => {
                let shown = self.kind(to, place)?;
                if shown.reads || shown.kind.is_empty() {
                    return Err(format!("{}, for which Lidra has no type", said(of)));
                }
                if shown.streams || shown.writes {
                    return Ok(shown);
                }
                // A generic one stands for something that is lent already.
                if let Some(pass) = &shown.pass {
                    return Ok(Shown { pass: Some(format!("&{pass}")), ..shown });
                }
                Ok(lent(shown))
            }
        }
    }

    pub(super) fn is_std(&self, path: &Data) -> bool {
        let of = self.paths.get(id(path.get("id")));
        of.is_none_or(|of| matches!(list(of.get("path")).first().and_then(Data::text), Some("std" | "core" | "alloc")))
    }

    pub(super) fn path(&self, of: &'d Data, path: &'d Data, place: &Place<'d>) -> Way {
        let id = id(path.get("id"));
        let args = inside(path);
        let cannot = || Err(format!("{}, for which Lidra has no type", said(of)));
        if let Some((_, "type_alias", inner)) = self.item(id) {
            let names = generics(inner).iter().filter(|param| !is_lifetime(param)).map(|param| text(param, "name"));
            let mut given: Vec<(&'d str, &'d Data)> = names.zip(args.iter().copied()).collect();
            given.extend(place.given.iter().copied());
            return self.kind(inner.get("type").unwrap_or(&Data::Null), &Place { given, ..place.clone() });
        }
        if let Some(name) = self.names.get(id) {
            if self.dropped.contains_key(name) {
                return cannot();
            }
            let Some((_, _, inner)) = self.item(id) else { return Ok(Shown { rust: self.public[id].clone(), kind: name.clone(), uses: BTreeSet::from([name.clone()]), ..Shown::default() }) };
            if generics(inner).iter().any(|param| !is_lifetime(param)) {
                return Err(format!("{}, whose own type each call would have to name", said(of)));
            }
            let shown = self.named(name, self.whole(&self.public[id], inner), inner);
            if let Some(item) = self.items_of(id) {
                // The first that is an error ends the call.
                let (item, _, its) = self.result(Some(item), &Place { own: Some(shown.clone()), ..place.clone() });
                let item = self.kind(item.unwrap_or(&Data::Null), &its)?;
                if !place.gives || item.reads || item.kind.is_empty() {
                    return cannot();
                }
                return Ok(Shown { kind: format!("List<{}>", item.kind), uses: &shown.uses | &item.uses, ..shown });
            }
            return Ok(shown);
        }
        if self.item(id).is_some() || !self.is_std(path) {
            return cannot();
        }
        let plain = |rust: &str, kind: &str| Ok(Shown { rust: rust.into(), kind: kind.into(), ..Shown::default() });
        let name = last(text(path, "path"));
        let first = || args.first().copied().unwrap_or(&Data::Null);
        match name {
            "String" => plain("String", "Text"),
            "PathBuf" => plain("PathBuf", "Text"),
            "OsString" => plain("OsString", "Text"),
            "Duration" => plain("Duration", "Duration"),
            // Below 0, 0 or above it, as `sort_by` has it.
            "Ordering" if self.paths.get(id).is_some_and(|of| list(of.get("path")).iter().any(|part| part.text() == Some("cmp"))) => plain("std::cmp::Ordering", "Int"),
            "SystemTime" => plain("SystemTime", "Time"),
            "Vec" | "VecDeque" => {
                let shown = self.kind(first(), place)?;
                let kind = if shown.rust == "u8" && name == "Vec" { "Bytes".into() } else { format!("List<{}>", shown.kind) };
                self.over(shown, |rust| format!("{name}<{rust}>"), kind)
            }
            "Option" => {
                let shown = self.kind(first(), place)?;
                let kind = format!("Option<{}>", shown.kind);
                self.over(shown, |rust| format!("Option<{rust}>"), kind)
            }
            "HashSet" | "BTreeSet" => {
                let shown = self.kind(first(), place)?;
                let kind = format!("Set<{}>", shown.kind);
                self.over(shown, |rust| format!("{name}<{rust}>"), kind)
            }
            "HashMap" | "BTreeMap" if args.len() >= 2 => {
                let (key, value) = (self.kind(args[0], place)?, self.kind(args[1], place)?);
                let uses = &key.uses | &value.uses;
                let kind = format!("Map<{}, {}>", key.kind, value.kind);
                let borrows = key.borrows || value.borrows;
                let key = self.over(key, str::to_string, String::new())?.rust;
                self.over(value, |rust| format!("{name}<{key}, {rust}>"), kind).map(|shown| Shown { uses, borrows, ..shown })
            }
            "Box" | "Rc" | "Arc" | "Cow" => {
                let (what, inner) = one(first());
                let around = |rust: &str| if name == "Cow" { format!("Cow<'static, {rust}>") } else { format!("{name}<{rust}>") };
                let borrows = name != "Box";
                match what {
                    "primitive" if inner.text() == Some("str") => Ok(Shown { borrows, ..plain(&around("str"), "Text")? }),
                    "slice" if name == "Cow" || name == "Box" => {
                        let shown = self.kind(inner, place)?;
                        let kind = if shown.rust == "u8" { "Bytes".into() } else { format!("List<{}>", shown.kind) };
                        self.over(shown, |rust| around(&format!("[{rust}]")), kind).map(|shown| Shown { borrows: shown.borrows || borrows, ..shown })
                    }
                    "dyn_trait" if name != "Cow" => {
                        let bounds: Vec<&Data> = list(inner.get("traits")).iter().collect();
                        if let Some(shown) = self.given(&bounds, place, false) {
                            return shown.map(|shown| Shown { pass: shown.pass.map(|pass| format!("{name}::new({pass})")), ..shown });
                        }
                        self.traits(&bounds, place).filter(|shown| shown.reads).ok_or(format!("{}, for which Lidra has no type", said(of)))
                    }
                    _ => {
                        let shown = self.kind(first(), place)?;
                        let kind = shown.kind.clone();
                        self.over(shown, around, kind).map(|shown| Shown { borrows: shown.borrows || borrows, ..shown })
                    }
                }
            }
            "Iter" | "IntoIter" if place.gives && args.len() == 1 => {
                let shown = self.kind(first(), place)?;
                let kind = format!("List<{}>", shown.kind);
                self.over(shown, str::to_string, kind).map(|shown| Shown { reads: true, borrows: true, ..shown })
            }
            _ => cannot(),
        }
    }
}
