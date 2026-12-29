//! Says where a typings file and a library's own types disagree, and what a library lacks.

use super::*;

/// Says where a typings file and the library's own types disagree: the shape's place,
/// and what the types say, or nothing where an `own` line says just that.
// @spec IMP-007, IMP-014
pub fn differs(files: &Files, typings: &Typings, home: &Home, library: &Library) -> Result<Vec<(Span, Option<String>)>, String> {
    let page = Page::of(files, typings);
    let (names, called) = page.functions();
    if names.is_empty() {
        return Ok(vec![]);
    }
    let Some(offer) = offer(home, library, &names, &called)? else { return Ok(vec![]) };
    if reader::is_native(&library.language) {
        return Ok(differs_at_all(&page, typings, &offer));
    }
    let own: Vec<String> = typings.types.iter().filter_map(|item| if let ItemKind::Type(def) = &item.kind { Some(def.name.text.clone()) } else { None }).chain(typings.held.iter().map(|held| held.name.text.clone())).chain(typings.imports.iter().flat_map(|import| import.names.iter().map(|(name, _)| name.text.clone()))).collect();
    let same = |ours: &str, theirs: &str, open: &[String]| {
        let own = |name: &str| own.iter().any(|own| own == name) || offer.types.iter().any(|(known, _)| known == name);
        theirs.starts_with('"') && matches!(ours, "Text" | "Option<Text>") || agree(&parts(ours), &parts(theirs), open, &own)
    };
    let mut found = Vec::new();
    for (line, shape) in page.shapes.iter().zip(&typings.shapes) {
        if !matches!(shape.mark, Mark::Types | Mark::Own) {
            continue;
        }
        let ways: Vec<&Offered> = offer.shapes.iter().filter(|other| other.on == line.on && other.name == line.name).collect();
        let fits = ways.iter().any(|way| {
            let is_option = |input: &Input| input.how == How::Option || input.how == How::Either && !line.params.iter().any(|param| param.name == input.name && param.how != How::Option);
            let placed = way.inputs.iter().filter(|input| !is_option(input));
            let ours: Vec<&LineParam> = line.params.iter().filter(|param| param.how != How::Option).collect();
            let takes = |param: &LineParam, input: &Input| input.kinds.is_empty() || input.kinds.iter().any(|kind| same(&param.kind, kind, &way.generics));
            let enough = placed.clone().count() >= ours.len() && placed.clone().skip(ours.len()).all(|input| !matches!(input.how, How::Needed | How::Named));
            let options = line.params.iter().filter(|param| param.how == How::Option).all(|param| way.inputs.iter().any(|input| input.name == param.name && takes(param, input)));
            enough && ours.iter().zip(placed).all(|(param, input)| takes(param, input)) && options && match (&way.gives, line.gives.as_str()) {
                (None, "") => true,
                (Some(gives), ours) => same(ours, gives, &way.generics),
                _ => false,
            }
        });
        match (fits, &shape.mark) {
            (true, Mark::Own) => found.push((shape.span, None)),
            (false, Mark::Types) => {
                let says = ways.first().map(|way| {
                    let mut says = whole(way);
                    says.params.retain(|param| param.how == How::Needed || param.how == How::Each || line.params.iter().any(|ours| ours.name == param.name));
                    for param in &mut says.params {
                        let input = way.inputs.iter().find(|input| input.name == param.name);
                        if let Some(ours) = line.params.iter().find(|ours| ours.name == param.name && input.is_some_and(|input| input.kinds.contains(&ours.kind))) {
                            param.kind = ours.kind.clone();
                        }
                    }
                    says.text()
                });
                found.push((shape.span, Some(says.unwrap_or_else(|| format!("it has nothing called {}", line.name)))));
            }
            _ => {}
        }
    }
    Ok(found)
}

/// The same for a library that takes bytes as they are: its lines say just what its types
/// say, since another would have it read the wrong ones.
pub(super) fn differs_at_all(page: &Page, typings: &Typings, offer: &Offer) -> Vec<(Span, Option<String>)> {
    let mut found = Vec::new();
    for (line, shape) in page.shapes.iter().zip(&typings.shapes) {
        let Some(way) = offer.shapes.iter().find(|way| way.on == line.on && way.name == line.name) else {
            found.push((shape.span, Some(format!("it has nothing called {}", line.name))));
            continue;
        };
        let theirs = whole(way);
        // A line of one's own may say that a Go function can give nothing.
        // @spec GO-004
        let gives = line.gives == theirs.gives || shape.mark == Mark::Own && typings.library.as_ref().is_some_and(|(library, _)| library.language == "go") && line.gives == format!("Option<{}>", theirs.gives);
        let same = line.of == theirs.of && line.theirs == theirs.theirs && gives && line.generics == theirs.generics && line.params.len() == theirs.params.len() && line.params.iter().zip(&theirs.params).all(|(ours, theirs)| ours.kind == theirs.kind && (ours.how == How::Each) == (theirs.how == How::Each) && ours.whole.is_empty() == theirs.whole.is_empty());
        match (same, &shape.mark) {
            (true, Mark::Own) if line.gives == theirs.gives => found.push((shape.span, None)),
            (false, _) => found.push((shape.span, Some(theirs.text()))),
            _ => {}
        }
    }
    let own = typings.types.iter().zip(&page.records).map(|(item, text)| (item.span, squeezed(text))).chain(typings.held.iter().zip(&page.held).map(|(held, text)| (held.name.span, squeezed(text))));
    for (span, text) in own {
        let name = text.split(' ').nth(1).unwrap_or_default();
        let theirs = offer.types.iter().find(|(known, _)| known == name).map(|(name, body)| offer.text(name, body));
        if theirs.as_ref().is_none_or(|theirs| squeezed(theirs) != text) {
            found.push((span, Some(theirs.unwrap_or_else(|| format!("it has nothing called {name}")))));
        }
    }
    found
}

/// A type in the parts that its commas and brackets make, each with those inside it.
pub(super) struct Part {
    name: String,
    inside: Vec<Part>,
}

pub(super) fn parts(kind: &str) -> Part {
    let kind = kind.trim();
    let cut = |text: &str| {
        let (mut depth, mut from, mut found) = (0, 0, Vec::new());
        for (at, letter) in text.char_indices() {
            match letter {
                '<' | '(' => depth += 1,
                ')' => depth -= 1,
                '>' if !text[..at].ends_with('-') => depth -= 1,
                ',' if depth == 0 => found.push(&text[std::mem::replace(&mut from, at + 1)..at]),
                _ => {}
            }
        }
        found.push(&text[from..]);
        found.into_iter().filter(|part| !part.trim().is_empty()).map(|part| parts(part.split_once(": ").filter(|(name, _)| !name.contains(['(', '<'])).map_or(part, |(_, kind)| kind))).collect::<Vec<_>>()
    };
    if let Some(rest) = kind.strip_prefix("fn(") {
        let mut depth = 1;
        let end = rest.char_indices().find(|(_, letter)| { depth += match letter { '(' => 1, ')' => -1, _ => 0 }; depth == 0 }).map_or(rest.len(), |(at, _)| at);
        let mut inside = cut(&rest[..end]);
        let gives = rest[end..].trim_start_matches(')').trim().strip_prefix("->");
        inside.push(gives.map_or(Part { name: String::new(), inside: vec![] }, parts));
        return Part { name: "fn".into(), inside };
    }
    match kind.split_once('<') {
        Some((name, rest)) => Part { name: name.into(), inside: cut(rest.strip_suffix('>').unwrap_or(rest)) },
        None => Part { name: kind.into(), inside: vec![] },
    }
}

/// Whether a type in a typings file can stand for one that the library's types say.
pub(super) fn agree(ours: &Part, theirs: &Part, open: &[String], own: &dyn Fn(&str) -> bool) -> bool {
    if ours.name == "Option" && theirs.name != "Option" && ours.inside.len() == 1 {
        return agree(&ours.inside[0], theirs, open, own);
    }
    if theirs.name == "Option" && ours.name != "Option" && theirs.inside.len() == 1 {
        return agree(ours, &theirs.inside[0], open, own);
    }
    if matches!(theirs.name.as_str(), "Any" | "Json") || open.contains(&theirs.name) {
        return true;
    }
    let same = ours.name == theirs.name || ours.name == "Int" && theirs.name == "Float" || ours.name == "LocalTime" && theirs.name == "Time" || own(&ours.name) && own(&theirs.name);
    // A function may leave out the last of what it is given.
    let enough = ours.inside.len() == theirs.inside.len() || ours.name == "fn" && ours.inside.len() < theirs.inside.len();
    let last = ours.name != "fn" || ours.inside.last().zip(theirs.inside.last()).is_some_and(|(ours, theirs)| theirs.name.is_empty() || agree(ours, theirs, open, own));
    let count = if ours.name == "fn" { ours.inside.len().saturating_sub(1) } else { ours.inside.len() };
    same && enough && last && ours.inside.iter().zip(&theirs.inside).take(count).all(|(ours, theirs)| agree(ours, theirs, open, own))
}

/// What a library offers, for `lidra guide`.
// @spec IMP-008
pub fn guide(home: &Home, library: &Library, name: Option<&str>) -> Result<String, String> {
    let names: Vec<String> = name.iter().map(|name| name.to_string()).collect();
    let is_java = library.language == "java";
    let called = if is_java && name.is_some() { BTreeSet::from([ALL.to_string()]) } else { BTreeSet::new() };
    let Some(offer) = offer_or_guess(home, library, &names, &called)? else { return Err(format!("{} has no types to read.", library.name)) };
    // @spec JAVA-006
    if let Some((name, classes)) = offer.several.first().filter(|_| is_java) {
        return Err(format!("{}.\n  try: lidra guide java {} {}", in_modules(library, name, classes).0, library.name, classes[0]));
    }
    if is_java && !offer.modules.is_empty() {
        return Ok(format!("{} has these classes:\n  {}\n  try: lidra guide java {} {}\n", library.name, offer.modules.join("\n  "), library.name, offer.modules[0]));
    }
    if let Some((name, modules)) = offer.several.first() {
        return Err(format!("In {}, {}.\n  try: lidra guide python {}/{} {name}", library.name, in_modules(library, name, modules).0, library.name, modules[0]));
    }
    if let Some(first) = offer.modules.first() {
        return Ok(format!("{} has its functions in modules:\n  {}\n  try: lidra guide python {}/{first}\n", library.name, offer.modules.join("\n  "), library.name));
    }
    if let Some((name, has)) = offer.lacks.first() {
        return Err(offer.closed.iter().find(|(on, known, _)| on.is_empty() && known == name).map_or_else(|| lacks(library, name, has), |(_, _, why)| closed(library, name, why)));
    }
    let mut page = Page { shapes: offer.shapes.iter().filter(|shape| is_java || names.is_empty() || shape.on.is_empty()).map(whole).collect(), ..Page::default() };
    page.shapes.dedup();
    if names.is_empty() {
        page.add_types(&offer, &[]);
        let types = page.types();
        page.shapes.retain(|shape| shape.on.is_empty() || types.contains(&shape.on));
        page.head = Page::new(library, offer.by.as_deref(), offer.module.as_deref()).head;
        return Ok(page.text());
    }
    let lines: Vec<String> = page.shapes.iter().map(Line::text).collect();
    Ok(lines.join("\n") + "\n")
}

/// Says that a library lacks a name, and which it has that is close.
pub fn lacks(library: &Library, name: &str, has: &[String]) -> String {
    // A type that Lidra has a name for already stands under a longer one.
    let longer = has.iter().map(String::as_str).find(|known| known.ends_with(name) && name.starts_with(|first: char| first.is_ascii_uppercase()));
    let close = longer.or_else(|| crate::compiler::ast::problem::closest(name, has.iter().map(String::as_str))).map_or(String::new(), |close| format!(". Did you mean {close}?"));
    format!("{} has nothing called {name}{close}", library.name)
}

/// Says that a library has something that Lidra cannot call.
// @spec RUST-008
pub fn closed(library: &Library, name: &str, why: &str) -> String {
    closed_on(library, "", name, why)
}

pub(super) fn closed_on(library: &Library, on: &str, name: &str, why: &str) -> String {
    let name = if on.is_empty() { name.to_string() } else { format!("{on}.{name}") };
    format!("{}'s {name} cannot be called directly: {why}", library.name)
}
