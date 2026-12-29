//! The functions of a crate and of its types, as Lidra calls them.

use super::*;

impl<'d> Reader<'d> {
    #[allow(clippy::too_many_arguments)]
    pub(super) fn functions_of(&self, id: &str, name: &str, rust: &str, path: &str, inner: &'d Data, body: &Body, made: &mut Crate) {
        if matches!(body, Body::Items(_)) {
            return;
        }
        let shown = self.named(name, rust.into(), inner);
        for of in self.impls(id) {
            let own = generics(of);
            if own.iter().any(|param| !is_lifetime(param)) {
                continue;
            }
            let trait_ = of.get("trait").filter(|of| **of != Data::Null);
            let mut items: Vec<&Data> = list(of.get("items")).iter().filter_map(|item| self.item(self::id(Some(item)))).filter(|(_, kind, _)| *kind == "function").map(|(item, _, _)| item).collect();
            let mut way = format!("<{rust}>");
            if let Some(trait_) = trait_ {
                let its = self::id(trait_.get("id"));
                match (self.public.get(its), last(text(trait_, "path"))) {
                    (Some(public), _) if self.item(its).is_some() && inside(trait_).is_empty() => {
                        // What the trait has for every type stands with the trait.
                        let given = self.item(its).map(|(_, _, inner)| list(inner.get("items"))).unwrap_or_default();
                        let known: Vec<&str> = items.iter().map(|item| text(item, "name")).collect();
                        let more: Vec<&Data> = given.iter().filter_map(|item| self.item(self::id(Some(item)))).filter(|(item, kind, _)| *kind == "function" && !known.contains(&text(item, "name"))).map(|(item, _, _)| item).collect();
                        items.extend(more);
                        way = format!("<{rust} as {public}>");
                    }
                    (None, "FromStr") => {
                        let error = list(of.get("items")).iter().filter_map(|item| self.item(self::id(Some(item)))).find(|(_, kind, _)| *kind == "assoc_type").and_then(|(_, _, inner)| inner.get("type"));
                        let input = Input { name: "text".into(), kind: "Text".into(), take: "<&'static str as Take>::take(c)?".into(), out: false };
                        made.functions.push(Function { on: name.into(), of: true, name: "from_str".into(), theirs: "from_str".into(), inputs: vec![input], gives: Some(name.into()), holds: true, borrows: false, attaches: false, leaks: false, call: format!("<{rust} as std::str::FromStr>::from_str(a0)"), fault: Some(self.fault(error, &Place::default())), reads: false, item_fault: None, uses: shown.uses.clone(), asks: false, waits: false });
                        continue;
                    }
                    // @spec RUST-005
                    (None, "IntoIterator") if of.get("for").is_some_and(|of| one(of).0 == "resolved_path") => {
                        let item = list(of.get("items")).iter().filter_map(|item| self.item(self::id(Some(item)))).find(|(item, kind, _)| *kind == "assoc_type" && text(item, "name") == "Item").and_then(|(_, _, inner)| inner.get("type"));
                        let (item, fails, its) = self.result(item, &Place { own: Some(shown.clone()), gives: true, group: format!("{name}Item"), ..Place::default() });
                        let Some(item) = item.and_then(|item| self.kind(item, &its).ok()).filter(|item| !item.reads && !item.kind.is_empty()) else { continue };
                        let own = Input { name: "self".into(), kind: name.into(), take: format!("<{rust} as Take>::take(c)?"), out: false };
                        let function = self.on_self(&shown, "into_iter", "into_iter", &format!("List<{}>", item.kind), "a0".into());
                        made.functions.push(Function { inputs: vec![own], borrows: true, reads: true, item_fault: fails.map(|fails| self.faults(fails, &its)), uses: &function.uses | &item.uses, ..function });
                        continue;
                    }
                    // @spec RUST-015
                    (None, "Display") => {
                        made.functions.push(self.on_self(&shown, "to_text", "to_string", "Text", format!("{}.to_string()", "a0")));
                        continue;
                    }
                    (None, "Default") => {
                        made.functions.push(Function { of: true, inputs: vec![], call: format!("<{rust} as Default>::default()"), ..self.on_self(&shown, "default", "default", name, String::new()) });
                        continue;
                    }
                    _ => continue,
                }
            }
            for item in items {
                if trait_.is_none() && item.get("visibility").and_then(Data::text) != Some("public") {
                    continue;
                }
                if let Some((_, _, inner)) = self.item(self::id(item.get("id"))) {
                    self.add(item, inner, Some((&shown, own)), &format!("{way}::{}", text(item, "name")), made);
                }
            }
        }
        // @spec RUST-015
        let (_, fields) = one(inner.get("kind").unwrap_or(&Data::Null));
        if !matches!(body, Body::Held) || path.is_empty() {
            return;
        }
        for field in list(fields.get("fields")) {
            let Some((item, "struct_field", inner)) = self.item(self::id(Some(field))) else { continue };
            let theirs = text(item, "name");
            let name = own(theirs);
            if item.get("visibility").and_then(Data::text) != Some("public") || made.functions.iter().any(|known| known.on == shown.kind && known.name == name) {
                continue;
            }
            let place = Place { own: Some(shown.clone()), group: format!("{}{}", shown.kind, camel(theirs)), gives: true, ..Place::default() };
            if let Ok(of) = self.kind(inner, &place) {
                if !of.reads && !of.kind.is_empty() {
                    let function = self.on_self(&shown, &name, theirs, &of.kind, format!("&a0.{}", item.get("name").and_then(Data::text).unwrap_or_default()));
                    made.functions.push(Function { borrows: true, uses: &function.uses | &of.uses, ..function });
                }
            }
        }
    }

    /// A function that takes only the value it is called on.
    pub(super) fn on_self(&self, shown: &Shown, name: &str, theirs: &str, gives: &str, call: String) -> Function {
        let own = Input { name: "self".into(), kind: shown.kind.clone(), take: format!("<&'static {} as Take>::take(c)?", shown.rust), out: false };
        Function { on: shown.kind.clone(), of: false, name: name.into(), theirs: theirs.into(), inputs: vec![own], gives: Some(gives.into()), holds: true, borrows: shown.borrows, attaches: false, leaks: false, call, fault: None, reads: false, item_fault: None, uses: shown.uses.clone(), asks: false, waits: false }
    }

    pub(super) fn add(&self, item: &'d Data, inner: &'d Data, on: Option<(&Shown, &'d [Data])>, way: &str, made: &mut Crate) {
        let theirs = text(item, "name");
        let plain = self.function(theirs, inner, on, way, false);
        // @spec GLUE-002
        if let Ok(mut form) = self.function(theirs, inner, on, way, true) {
            if plain.is_ok() {
                form.name += "_with";
            }
            made.functions.push(form);
            if plain.is_err() {
                return;
            }
        }
        match plain {
            Ok(function) => made.functions.push(function),
            Err(why) => made.closed.push((on.map_or(String::new(), |(shown, _)| shown.kind.clone()), own(theirs), why)),
        }
    }

    // @spec RUST-003, RUST-004, RUST-006
    pub(super) fn function(&self, theirs: &str, inner: &'d Data, on: Option<(&Shown, &'d [Data])>, way: &str, stands: bool) -> Result<Function, String> {
        let header = inner.get("header").unwrap_or(&Data::Null);
        if is(header, "is_unsafe") {
            return Err("it is unsafe in Rust, and only the code around it can know when it may be called".into());
        }
        let mut place = Place { own: on.map(|(shown, _)| shown.clone()), stands, ..Place::default() };
        let name = own(theirs);
        let group = on.map_or(String::new(), |(shown, _)| shown.kind.clone()) + &camel(theirs);
        self.bounds(inner, &mut place)?;
        self.function_of(theirs, inner, on, way, (name, group, is(header, "is_async")), place)
    }

    /// Notes what the generic types of something have to be able to do.
    pub(super) fn bounds(&self, inner: &'d Data, place: &mut Place<'d>) -> Result<(), String> {
        let wheres = list(inner.get("generics").and_then(|generics| generics.get("where_predicates")));
        for param in generics(inner) {
            let (kind, of) = one(param.get("kind").unwrap_or(&Data::Null));
            if kind == "const" {
                return Err(format!("it takes {}, a number that each call would have to name", text(param, "name")));
            }
            if kind != "type" {
                continue;
            }
            let its = text(param, "name");
            let mut bounds: Vec<&Data> = list(of.get("bounds")).iter().collect();
            for rule in wheres.iter().filter_map(|rule| rule.get("bound_predicate")) {
                let (what, on) = one(rule.get("type").unwrap_or(&Data::Null));
                let more = list(rule.get("bounds"));
                if what == "generic" && on.text() == Some(its) {
                    bounds.extend(more);
                } else if what == "qualified_path" && text(on, "name") == "Item" && one(on.get("self_type").unwrap_or(&Data::Null)).1.text() == Some(its) {
                    place.items.push((its, more.iter().collect()));
                }
            }
            place.generics.push((its, bounds));
        }
        Ok(())
    }

    pub(super) fn function_of(&self, theirs: &str, inner: &'d Data, on: Option<(&Shown, &'d [Data])>, way: &str, (name, group, waits): (String, String, bool), place: Place<'d>) -> Result<Function, String> {
        let sig = inner.get("sig").unwrap_or(&Data::Null);
        let mut function = Function { on: on.map_or(String::new(), |(shown, _)| shown.kind.clone()), of: on.is_some(), name, theirs: theirs.into(), inputs: vec![], gives: None, holds: false, borrows: false, attaches: false, leaks: false, call: String::new(), fault: None, reads: false, item_fault: None, uses: BTreeSet::new(), asks: false, waits };
        let mut passed = Vec::new();
        let mut formed = false;
        let lifetimes: Vec<&str> = on.map(|(_, own)| own.iter().map(|param| text(param, "name")).collect()).unwrap_or_default();
        for (at, input) in list(sig.get("inputs")).iter().enumerate() {
            let Data::Items(input) = input else { continue };
            let (theirs, kind) = (input[0].text().unwrap_or_default(), &input[1]);
            let is_self = theirs == "self" && on.is_some();
            let name = if is_self { "self".to_string() } else { own(theirs) };
            let name = if name.is_empty() || !name.chars().all(|letter| letter.is_alphanumeric() || letter == '_') { format!("input_{}", at + 1) } else { name };
            let shown = self.kind(kind, &Place { group: format!("{group}{}", camel(&name)), ..place.clone() }).map_err(|why| match why.split_once(", a type that each call") {
                Some((_, rest)) => format!("it takes {}, a type that each call{rest}", said(kind)),
                None => format!("it takes {why}"),
            })?;
            if shown.kind.is_empty() {
                return Err(format!("it takes {}, for which Lidra has no type", said(kind)));
            }
            if is_self {
                function.of = false;
            } else if on.is_some() && !function.of && names_one(kind, &lifetimes) {
                function.attaches = true;
            }
            function.leaks |= names_one(kind, &["'static"]);
            function.uses.extend(shown.uses);
            function.asks |= shown.asks;
            formed |= shown.stands;
            passed.push(shown.pass.unwrap_or("§".into()).replace('§', &format!("a{at}")));
            let take = if shown.writes { String::new() } else { shown.take.unwrap_or(format!("<{} as Take>::take(c)?", shown.rust)) };
            function.inputs.push(Input { name, kind: shown.kind, take, out: shown.writes });
        }
        if place.stands && !formed {
            return Err("no function stands for anything in it".into());
        }
        function.call = format!("{way}({})", passed.join(", "));
        let mut output = sig.get("output").filter(|of| **of != Data::Null);
        let mut place = Place { gives: true, group, stands: false, ..place };
        let mut many = false;
        while let Some((all, item)) = output.and_then(|of| self.later(of)).filter(|_| !many) {
            if let Some(shown) = output.and_then(|of| self.kind(of, &place).ok()).filter(|_| all) {
                place.own = Some(shown);
            }
            let first = if function.waits { format!("{}.await", function.call) } else { function.call.clone() };
            function.call = if all { format!("async {{ read_all({first}).await }}") } else if function.waits { format!("async {{ {first}.await }}") } else { first };
            (function.waits, many, output) = (true, all, Some(item));
        }
        let (output, fails, place) = self.result(output, &place);
        function.fault = fails.map(|fails| self.faults(fails, &place));
        if many && function.fault.is_some() {
            function.call = format!("async {{ {}.await.into_iter().collect::<Result<Vec<_>, _>>() }}", function.call);
        }
        let shown = match output {
            Some(of) => self.kind(of, &place).map_err(|why| format!("it gives {why}"))?,
            None => Shown::default(),
        };
        if function.inputs.iter().any(|input| input.out) && (!shown.kind.is_empty() || function.inputs.iter().filter(|input| input.out).count() > 1) {
            return Err("it both writes to an input and gives a result, and a Lidra call gives one of them".into());
        }
        function.borrows = shown.borrows || function.attaches || function.leaks;
        function.reads = shown.reads;
        function.item_fault = shown.item_fault;
        function.uses.extend(shown.uses);
        if many && (shown.reads || shown.kind.is_empty()) {
            return Err("it gives one thing after another, for which Lidra has no type".into());
        }
        function.gives = Some(if many { format!("List<{}>", shown.kind) } else { shown.kind }).filter(|kind| !kind.is_empty());
        function.holds = !function.uses.is_empty();
        Ok(function)
    }

    pub(super) fn faults(&self, fails: Fails<'d>, place: &Place<'d>) -> String {
        match fails {
            Fails::System => "io_fault(&e)".into(),
            Fails::With(error) => self.fault(error, place),
        }
    }

    /// The Rust that tells what an error `e` is.
    // @spec RUST-013
    pub(super) fn fault(&self, error: Option<&'d Data>, place: &Place<'d>) -> String {
        let mut error = error.unwrap_or(&Data::Null);
        if let ("generic", name) = one(error) {
            error = place.given.iter().find(|(known, _)| Some(*known) == name.text()).map_or(error, |(_, given)| given);
        }
        let (what, path) = one(error);
        let id = id(path.get("id"));
        if what != "resolved_path" {
            return if what == "primitive" || what == "tuple" || what == "borrowed_ref" { "fault(\"Error\", format!(\"{e:?}\"))".into() } else { "fault(\"Error\", e.to_string())".into() };
        }
        let name = last(text(path, "path"));
        if name == "Box" && self.is_std(path) {
            return "fault(\"Error\", e.to_string())".into();
        }
        if name == "Error" && self.paths.get(id).is_some_and(|of| list(of.get("path")).iter().any(|part| part.text() == Some("io"))) {
            return "io_fault(&e)".into();
        }
        let words = if self.item(id).is_none() || self.has(id, "Display") { "e.to_string()" } else { "format!(\"{e:?}\")" };
        match (self.item(id), self.public.get(id)) {
            (Some((_, "enum", inner)), Some(public)) => {
                let cases: Vec<String> = list(inner.get("variants")).iter().filter_map(|case| self.item(self::id(Some(case)))).map(|(item, _, _)| format!("{public}::{0} {{ .. }} => {0:?}", text(item, "name"))).collect();
                format!("fault(match &e {{ {}, _ => {name:?} }}, {words})", cases.join(", "))
            }
            _ => format!("fault({name:?}, {words})"),
        }
    }
}
