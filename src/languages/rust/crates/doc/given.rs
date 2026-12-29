//! Functions of the program that a library is given, and how their failures cross.

use super::*;

impl<'d> Reader<'d> {
    /// A function of the program, where a type only has to be one, or where a trait of the
    /// crate has a form for functions.
    // @spec RUST-017, GLUE-001, GLUE-002
    pub(super) fn asked(&self, bounds: &[&'d Data], place: &Place<'d>) -> Option<Way> {
        let traits: Vec<&Data> = bounds.iter().filter_map(|bound| bound.get("trait_bound")).collect();
        if let Some(way) = self.given(&traits, place, false) {
            return Some(way);
        }
        if !place.stands {
            return None;
        }
        traits.iter().find_map(|of| {
            let (_, "trait", inner) = self.item(id(of.get("trait")?.get("id")))? else { return None };
            list(inner.get("implementations")).iter().filter_map(|of| self.item(id(Some(of)))).find_map(|(_, _, of)| {
                let ("generic", name) = one(of.get("for")?) else { return None };
                let mut its = Place { group: place.group.clone(), ..Place::default() };
                self.bounds(of, &mut its).ok()?;
                let bounds = its.generics.iter().find(|(own, _)| Some(*own) == name.text())?.1.clone();
                let traits: Vec<&Data> = bounds.iter().filter_map(|bound| bound.get("trait_bound")).collect();
                self.given(&traits, &its, true)
            })
        })
    }

    /// A function of the program for one of Rust's, if that is what is asked for. The
    /// types are written out where Rust does not know them from the call.
    // @spec GLUE-001, GLUE-006, GLUE-008
    pub(super) fn given(&self, traits: &[&'d Data], place: &Place<'d>, stands: bool) -> Option<Way> {
        let of = traits.iter().filter_map(|of| of.get("trait")).find(|of| matches!(last(text(of, "path")), "Fn" | "FnMut" | "FnOnce"))?;
        let args = of.get("args")?.get("parenthesized")?;
        Some(self.function_given(list(args.get("inputs")), args.get("output").filter(|of| **of != Data::Null), place, stands))
    }

    pub(super) fn function_given(&self, inputs: &'d [Data], output: Option<&'d Data>, place: &Place<'d>, stands: bool) -> Way {
        let mut made = Shown { asks: true, stands, take: Some("c.lent()".into()), ..Shown::default() };
        let (mut names, mut kinds, mut code, mut give, mut lends) = (Vec::new(), Vec::new(), String::new(), String::new(), false);
        for (at, input) in inputs.iter().enumerate() {
            let place = Place { gives: true, lends: true, group: format!("{}{}", place.group, camel(PLACES.get(at).unwrap_or(&""))), ..place.clone() };
            let shown = self.kind(input, &place).map_err(|why| format!("a function that takes {why}"))?;
            if shown.asks {
                return Err("a function that takes a function".into());
            }
            if shown.reads || shown.writes || shown.streams || shown.kind.is_empty() || at >= PLACES.len() {
                return Err(format!("a function that takes {}, for which Lidra has no type", said(input)));
            }
            names.push(if stands { format!("x{at}: {}", shown.rust.replace("'static", "'_")) } else { format!("x{at}") });
            code += &format!("let x{at}: {} = unsafe {{ still(x{at}) }}; ", shown.rust);
            give += &match shown.rust.strip_prefix("&'static mut ") {
                Some(rust) => format!("c.hold(Box::new(x{at}), {:?}, <Threads<{rust}>>::FREE)?; ", shown.kind),
                None => format!("Give::give(x{at}, c)?; "),
            };
            lends |= shown.borrows;
            kinds.push(if inputs.len() > 1 { format!("{}: {}", PLACES[at], shown.kind) } else { shown.kind });
            made.uses.extend(shown.uses);
        }
        let (output, fails, its) = self.result(output, &place.clone());
        let mut take = "Ok(())".to_string();
        let (mut gives, mut points) = (String::new(), false);
        if let Some(output) = output {
            let shown = self.kind(output, &Place { gives: false, lends: false, group: format!("{}Given", place.group), ..its.clone() }).map_err(|why| format!("a function that gives {why}"))?;
            if shown.asks || shown.writes || shown.streams {
                return Err(format!("a function that gives {}, for which Lidra has no type", said(output)));
            }
            if !shown.kind.is_empty() {
                // Where many types would do, one that is the library's to keep.
                let own = shown.pass.is_some().then(|| shown.rust.strip_prefix("&'static ")).flatten().and_then(|rust| if rust == "str" { Some("String".to_string()) } else { Some(format!("Vec<{}>", rust.strip_prefix('[')?.strip_suffix(']')?)) });
                points = shown.borrows && own.is_none();
                let taken = shown.take.unwrap_or(format!("<{} as Take>::take(c)?", own.unwrap_or(shown.rust)));
                take = format!("Ok({})", shown.pass.unwrap_or("§".into()).replace('§', &taken));
                gives = format!(" -> {}", shown.kind);
                made.uses.extend(shown.uses);
            }
        }
        let (room, ends) = match &fails {
            None => (false, "match r { Ok(r) => r, Err(e) => e.stop() }".to_string()),
            Some(error) => match self.from_stopped(*error, &its) {
                Some(how) => (true, format!("r{how}")),
                None => (false, "match r { Ok(r) => Ok(r), Err(e) => e.stop() }".into()),
            },
        };
        made.kind = format!("fn({}){gives}", kinds.join(", "));
        made.pass = Some(format!("move |{}| {{ {code}let r = §.run({room}, {lends}, {points}, |c| {{ {give}Ok(()) }}, |c| {take}); {ends} }}", names.join(", ")));
        Ok(made)
    }

    /// How a failure of the program becomes the error that the library wants, if it can.
    // @spec GLUE-006
    pub(super) fn from_stopped(&self, error: Fails<'d>, place: &Place<'d>) -> Option<String> {
        let Fails::With(error) = error else { return Some(".map_err(std::io::Error::other)".into()) };
        let mut error = error?;
        if let ("generic", name) = one(error) {
            match place.given.iter().find(|(known, _)| Some(*known) == name.text()) {
                Some((_, given)) => error = given,
                // Any type will do.
                None => return Some(String::new()),
            }
        }
        let ("resolved_path", path) = one(error) else { return None };
        let id = id(path.get("id"));
        let of = self.paths.get(id).map(|of| list(of.get("path")).iter().filter_map(Data::text).collect::<Vec<_>>()).unwrap_or_default();
        let name = last(text(path, "path"));
        match (of.first().copied(), name) {
            _ if self.item(id).is_some() => {}
            (_, "Error") if of.contains(&"io") => return Some(".map_err(std::io::Error::other)".into()),
            (Some("anyhow"), "Error") | (Some("eyre"), "Report") => return Some(".map_err(Into::into)".into()),
            _ if self.is_std(path) && (name == "String" || name == "Box" && inside(path).first().is_some_and(|of| one(of).0 == "dyn_trait")) => return Some(".map_err(Into::into)".into()),
            _ => return None,
        }
        let own = self.public.get(id)?;
        let from = self.impls(id).into_iter().filter_map(|of| of.get("trait")).filter(|of| last(text(of, "path")) == "From").filter_map(|of| inside(of).first().copied());
        let ways = from.filter_map(|from| match one(from) {
            ("borrowed_ref", to) if to.get("type").is_some_and(|to| one(to).1.text() == Some("str")) => Some((1, "e.to_string().as_str()")),
            ("resolved_path", path) => match last(text(path, "path")) {
                "Box" => match said(from).as_str() {
                    "Box<dyn Error>" => Some((2, "<Box<dyn std::error::Error>>::from(e)")),
                    "Box<dyn Error + Send>" => Some((2, "Box::new(e) as Box<dyn std::error::Error + Send>")),
                    said if said.starts_with("Box<dyn Error + ") => Some((2, "<Box<dyn std::error::Error + Send + Sync>>::from(e)")),
                    _ => None,
                },
                "String" => Some((0, "e.to_string()")),
                "Error" if self.paths.get(self::id(path.get("id"))).is_some_and(|of| list(of.get("path")).iter().any(|part| part.text() == Some("io"))) => Some((3, "std::io::Error::other(e)")),
                _ => None,
            },
            _ => None,
        });
        ways.max_by_key(|(good, _)| *good).map(|(_, how)| format!(".map_err(|e| <{own}>::from({how}))"))
    }
}
