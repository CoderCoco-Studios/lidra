//! What a function gives, now or later, and what stands for a trait.

use super::*;

impl<'d> Reader<'d> {
    /// What a function gives when it goes well, and how it fails, if it can. The names
    /// that an alias of the crate gives are in the place then.
    // @spec RUST-013
    pub(super) fn result(&self, mut output: Option<&'d Data>, place: &Place<'d>) -> (Option<&'d Data>, Option<Fails<'d>>, Place<'d>) {
        let mut place = place.clone();
        for _ in 0..4 {
            let Some(("resolved_path", path)) = output.map(one) else { break };
            let its = id(path.get("id"));
            if let Some((_, "type_alias", alias)) = self.item(its) {
                if last(text(path, "path")).ends_with("Result") {
                    let names = generics(alias).iter().filter(|param| !is_lifetime(param)).map(|param| text(param, "name"));
                    // A type that the alias leaves open has one of its own.
                    let own = generics(alias).iter().filter(|param| !is_lifetime(param)).map(|param| param.get("kind").and_then(|kind| kind.get("type")).and_then(|of| of.get("default")).unwrap_or(&Data::Null));
                    let given = inside(path);
                    place.given = names.zip(own).enumerate().map(|(at, (name, own))| (name, given.get(at).copied().unwrap_or(own))).collect();
                    output = alias.get("type");
                    continue;
                }
                break;
            }
            if last(text(path, "path")) != "Result" || !self.is_std(path) {
                break;
            }
            let args = inside(path);
            let system = self.paths.get(its).is_some_and(|of| list(of.get("path")).iter().any(|part| part.text() == Some("io")));
            return (args.first().copied(), Some(if system && args.len() < 2 { Fails::System } else { Fails::With(args.get(1).copied()) }), place);
        }
        (output, None, place)
    }

    /// What something that is waited for gives in the end, or one after another.
    // @spec RUST-016, GLUE-014
    pub(super) fn later(&self, of: &'d Data) -> Option<(bool, &'d Data)> {
        let (what, inner) = one(of);
        let named = |of: &'d Data| {
            let many = match last(text(of, "path")) {
                "Future" => false,
                "Stream" => true,
                _ => return None,
            };
            let rules = of.get("args")?.get("angle_bracketed")?.get("constraints");
            let rule = list(rules).iter().find(|rule| text(rule, "name") == if many { "Item" } else { "Output" })?;
            Some((many, rule.get("binding")?.get("equality")?.get("type")?))
        };
        match what {
            "impl_trait" => list(Some(inner)).iter().filter_map(|bound| bound.get("trait_bound")?.get("trait")).find_map(named),
            "dyn_trait" => list(inner.get("traits")).iter().filter_map(|bound| bound.get("trait")).find_map(named),
            "resolved_path" => {
                let first = inside(inner).first().copied();
                match last(text(inner, "path")) {
                    "Pin" | "Box" if self.is_std(inner) => self.later(first?),
                    "BoxFuture" | "LocalBoxFuture" => Some((false, first?)),
                    "BoxStream" | "LocalBoxStream" => Some((true, first?)),
                    _ => {
                        let id = id(inner.get("id"));
                        let many = self.trait_of(id, "Future").is_none();
                        let of = self.trait_of(id, if many { "Stream" } else { "Future" })?;
                        let gives = if many { "Item" } else { "Output" };
                        let item = list(of.get("items")).iter().filter_map(|item| self.item(self::id(Some(item)))).find(|(item, kind, _)| *kind == "assoc_type" && text(item, "name") == gives)?;
                        Some((many, item.2.get("type")?))
                    }
                }
            }
            _ => None,
        }
    }

    /// What stands for a type that only has to be able to do something.
    pub(super) fn bound(&self, bounds: &[&'d Data], place: &Place<'d>) -> Option<Shown> {
        let traits: Vec<&Data> = bounds.iter().filter_map(|bound| bound.get("trait_bound")).collect();
        let shown = self.traits(&traits, place)?;
        if shown.reads && !place.gives {
            // An iterator, or what makes one, whose items the message has.
            return Some(Shown { rust: format!("Vec<{}>", shown.rust), pass: Some(if is_iterator(&traits) { "§.into_iter()".into() } else { "§".into() }), reads: false, ..shown });
        }
        Some(shown)
    }

    pub(super) fn traits(&self, traits: &[&'d Data], place: &Place<'d>) -> Option<Shown> {
        let find = |names: &[&str]| traits.iter().filter_map(|of| of.get("trait")).find(|of| names.contains(&last(text(of, "path"))));
        let plain = |rust: &str, kind: &str| Some(Shown { rust: rust.into(), kind: kind.into(), borrows: rust.starts_with('&'), pass: Some("§".into()), ..Shown::default() });
        if let Some(of) = find(&["AsRef", "Into", "Borrow", "TryInto"]) {
            let to = inside(of).first().copied()?;
            let (what, inner) = one(to);
            return match (what, inner) {
                ("primitive", name) if name.text() == Some("str") => plain("&'static str", "Text"),
                ("resolved_path", path) if ["Path", "OsStr", "String", "PathBuf", "OsString"].contains(&last(text(path, "path"))) && self.is_std(path) => plain("&'static str", "Text"),
                ("slice", inside) => {
                    let shown = self.kind(inside, place).ok()?;
                    let kind = if shown.rust == "u8" { "Bytes".into() } else { format!("List<{}>", shown.kind) };
                    self.over(shown, |rust| format!("&'static [{rust}]"), kind).ok().map(|shown| Shown { borrows: true, pass: Some("§".into()), ..shown })
                }
                _ => self.kind(to, place).ok().map(|shown| Shown { pass: Some("§".into()), ..shown }),
            };
        }
        if let Some(of) = find(&["Iterator", "IntoIterator", "ExactSizeIterator", "DoubleEndedIterator"]) {
            let constraints = of.get("args").and_then(|args| args.get("angle_bracketed")).and_then(|args| args.get("constraints"));
            let item = list(constraints).iter().find(|one| text(one, "name") == "Item").and_then(|one| one.get("binding")).and_then(|binding| binding.get("equality")).and_then(|to| to.get("type"));
            let shown = match item {
                Some(item) if place.gives => {
                    let (item, fails, its) = self.result(Some(item), place);
                    Shown { item_fault: fails.map(|fails| self.faults(fails, &its)), ..self.kind(item?, &its).ok()? }
                }
                Some(item) => self.kind(item, place).ok()?,
                // Its items may be bound elsewhere.
                None => place.items.iter().find_map(|(_, bounds)| self.bound(bounds, place))?,
            };
            if shown.reads || shown.kind.is_empty() || shown.writes || shown.streams {
                return None;
            }
            let kind = if shown.rust == "u8" { "Bytes".into() } else { format!("List<{}>", shown.kind) };
            return Some(Shown { kind, reads: true, borrows: true, pass: None, ..shown });
        }
        // @spec IMP-045
        if !place.gives && find(&["Write"]).is_some_and(|of| text(of, "path").contains("Write") && !text(of, "path").contains("fmt")) {
            return Some(Shown { kind: "Bytes".into(), writes: true, pass: Some("&mut w".into()), ..Shown::default() });
        }
        if !place.gives && find(&["Read", "BufRead"]).is_some() {
            return Some(Shown { rust: "&'static [u8]".into(), kind: "Bytes".into(), streams: true, borrows: true, pass: Some("std::io::Cursor::new(§)".into()), ..Shown::default() });
        }
        if !place.gives && find(&["Display", "ToString"]).is_some() {
            return plain("&'static str", "Text");
        }
        if place.gives { None } else { traits.iter().find_map(|of| self.implementer(of.get("trait")?, place)) }
    }

    /// What Lidra gives where a trait of the crate itself is asked for: a text if one will
    /// do, or else the one type that has the trait.
    pub(super) fn implementer(&self, of: &'d Data, place: &Place<'d>) -> Option<Shown> {
        let (_, "trait", inner) = self.item(id(of.get("id")))? else { return None };
        let all = list(inner.get("implementations")).iter().filter_map(|of| self.item(id(Some(of))));
        let types: Vec<&Data> = all.filter(|(_, _, of)| generics(of).iter().all(is_lifetime)).filter_map(|(_, _, of)| of.get("for")).collect();
        let mut fit: Vec<Shown> = types.iter().filter_map(|of| self.kind(of, place).ok()).filter(|shown| !shown.kind.is_empty() && !shown.reads && !shown.writes && !shown.streams && shown.take.is_none()).collect();
        let at = fit.iter().position(|shown| shown.kind == "Text").or(fit.iter().position(|shown| shown.kind == "Bytes")).or((types.len() == 1 && fit.len() == 1).then_some(0))?;
        Some(Shown { pass: Some("§".into()), ..fit.swap_remove(at) })
    }
}
