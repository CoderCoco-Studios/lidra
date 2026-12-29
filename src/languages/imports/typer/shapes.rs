//! Adds the shapes of the functions that a program calls to a library's typings.

use super::*;

/// Adds the inputs that a call names and a shape lacks.
pub(super) fn add_inputs(page: &mut Page, offer: &Offer, calls: &[Call]) {
    for shape in &mut page.shapes {
        let of_it = calls.iter().filter(|call| call.name == shape.name && call.on != shape.on.is_empty());
        for name in of_it.flat_map(|call| &call.named) {
            if shape.params.iter().any(|param| param.name == *name) {
                continue;
            }
            let offered = offer.shapes.iter().filter(|other| other.on == shape.on && other.name == shape.name).flat_map(|other| &other.inputs).find(|input| input.name == *name);
            let Some(input) = offered.filter(|input| !input.kinds.is_empty() && matches!(input.how, How::Option | How::Either | How::Open)) else { continue };
            let kind = shown(&input.kinds);
            let kind = if input.how == How::Open { maybe(&kind) } else { kind };
            let at = if input.how == How::Open { shape.params.iter().position(|param| param.how == How::Option).unwrap_or(shape.params.len()) } else { shape.params.len() };
            shape.params.insert(at, LineParam { name: input.name.clone(), theirs: their_name(input), how: if input.how == How::Either { How::Option } else { input.how }, kind, whole: String::new() });
        }
    }
}

pub(super) fn maybe(kind: &str) -> String {
    match kind {
        _ if kind.starts_with("Option<") => kind.to_string(),
        _ if kind.starts_with('"') => "Option<Text>".into(),
        _ => format!("Option<{kind}>"),
    }
}

/// An input that the library writes to, as its line has it.
pub(super) fn filled(input: &Input) -> String {
    if input.how == How::Out { format!("out {}: {}", input.name, shown(&input.kinds)) } else { String::new() }
}

/// The library's name for an option, where it cannot be worked out from Lidra's.
pub(super) fn their_name(input: &Input) -> String {
    if matches!(input.how, How::Option | How::Either | How::Named) { input.theirs.clone() } else { String::new() }
}

/// The kind that covers the most, for a reader or where nothing says more.
pub(super) fn shown(kinds: &[String]) -> String {
    kinds.iter().find(|kind| *kind == "Float").or(kinds.first()).cloned().unwrap_or_default()
}

/// Adds the shape of one function in the way that gives the program the fewest problems.
pub(super) fn pick(page: &mut Page, offer: &Offer, calls: &[Call], on: &str, name: &str, wanted: &[String], troubles: &mut dyn FnMut(&str) -> usize) -> usize {
    let of_it: Vec<&Call> = calls.iter().filter(|call| call.name == name && call.on != on.is_empty()).collect();
    let mut best: Option<(usize, Page)> = None;
    let mut seen: Vec<Line> = Vec::new();
    for offered in offer.shapes.iter().filter(|shape| shape.on == on && shape.name == name) {
        let has = |name: &String| offered.inputs.iter().any(|input| input.name == *name);
        if !of_it.iter().all(|call| call.named.iter().all(has)) {
            continue;
        }
        let named = |input: &Input| of_it.iter().filter(|call| call.named.contains(&input.name)).count();
        // Those that every call gives without a name are needed, and the rest are options.
        let needed = offered.inputs.iter().filter(|input| input.how == How::Needed).count();
        let mut more = of_it.iter().map(|call| call.placed).min().unwrap_or(0).saturating_sub(needed);
        let last = offered.inputs.iter().rposition(|input| input.how == How::Open && named(input) > 0);
        let mut params = Vec::new();
        let mut kinds: Vec<Vec<String>> = Vec::new();
        for (at, input) in offered.inputs.iter().enumerate() {
            let count = named(input);
            let mut how = input.how;
            if how == How::Some {
                how = if more > 0 || count > 0 || of_it.is_empty() { How::Each } else { How::Some };
            }
            if how == How::Either {
                how = if more > 0 && count == 0 { How::Needed } else { How::Option };
                more -= usize::from(how == How::Needed);
            }
            let used = match how {
                How::Needed | How::Named | How::Each | How::Out => true,
                How::Some => false,
                How::Open => last.is_some_and(|last| at <= last),
                How::Option | How::Either => count > 0,
            };
            if !used {
                continue;
            }
            let always = count == of_it.len();
            let mut all: Vec<String> = if input.kinds.is_empty() { vec!["Any".into()] } else { input.kinds.clone() };
            if input.how == How::Open && !always {
                all = all.iter().map(|kind| maybe(kind)).collect();
            } else if input.how == How::Open && of_it.len() == 1 {
                all.extend(input.kinds.iter().filter(|kind| !kind.starts_with('"')).map(|kind| maybe(kind)));
            }
            // @spec TYPING-010
            if offered.guessed {
                all.push("Any".into());
            }
            all.dedup();
            kinds.push(all.clone());
            params.push(LineParam { name: input.name.clone(), theirs: if input.how == How::Either && how == How::Needed { String::new() } else { their_name(input) }, how: if matches!(how, How::Open | How::Named) { How::Needed } else { how }, kind: all[0].clone(), whole: filled(input) });
        }
        let line = Line { on: on.into(), of: offered.of, name: name.into(), theirs: their_function(offered), generics: offered.generics.clone(), params, gives: offered.gives.clone().unwrap_or_default(), after: String::new(), mark: if offered.guessed { "guess".into() } else { String::new() } };
        if seen.contains(&line) {
            continue;
        }
        seen.push(line.clone());
        let mut with = |line: &Line| {
            let mut page = page.clone();
            // The functions of a type stand together.
            let at = if on.is_empty() { page.shapes.len() } else { page.shapes.iter().rposition(|shape| shape.on == on || shape.name == on).map_or(page.shapes.len(), |at| at + 1) };
            page.shapes.insert(at, line.clone());
            page.add_types(offer, wanted);
            (troubles(&page.text()), page)
        };
        let (mut least, mut found) = with(&line);
        let mut line = line;
        for (at, kinds) in kinds.iter().enumerate() {
            for kind in kinds.iter().skip(1) {
                if least == 0 {
                    break;
                }
                let mut other = line.clone();
                other.params[at].kind = kind.clone();
                let (count, page) = with(&other);
                if count < least {
                    (least, found, line) = (count, page, other);
                }
            }
        }
        if best.as_ref().is_none_or(|(known, _)| least < *known) {
            best = Some((least, found));
        }
        if least == 0 {
            break;
        }
    }
    // No way to call it has the names that the calls give, which the checker then says.
    if best.is_none() {
        if let Some(offered) = offer.shapes.iter().find(|shape| shape.on == on && shape.name == name) {
            page.shapes.push(whole(offered));
            page.add_types(offer, wanted);
        }
        return troubles(&page.text());
    }
    let (count, found) = best.unwrap_or_default();
    *page = found;
    count
}

/// The library's name for a function, where it cannot be worked out from Lidra's.
pub(super) fn their_function(offered: &Offered) -> String {
    if reader::camel(&offered.name) == offered.theirs || offered.name == offered.theirs { String::new() } else { offered.theirs.clone() }
}

/// A function with all that it takes.
pub(super) fn whole(offered: &Offered) -> Line {
    let mut params = Vec::new();
    for input in offered.inputs.iter().filter(|input| !input.kinds.is_empty() || !matches!(input.how, How::Option | How::Either)) {
        let kind = if input.kinds.is_empty() { "Any".into() } else { shown(&input.kinds) };
        let (how, kind) = if input.how == How::Open { (How::Needed, maybe(&kind)) } else { (match input.how { How::Named => How::Needed, How::Either => How::Option, How::Some => How::Each, how => how }, kind) };
        params.push(LineParam { name: input.name.clone(), theirs: their_name(input), how, kind, whole: filled(input) });
    }
    Line { on: offered.on.clone(), of: offered.of, name: offered.name.clone(), theirs: their_function(offered), generics: offered.generics.clone(), params, gives: offered.gives.clone().unwrap_or_default(), after: String::new(), mark: if offered.guessed { "guess".into() } else { String::new() } }
}

/// The ways to call the functions of a typings file that the file does not have, each
/// with a name of its own.
// @spec IMP-044
pub fn forms(files: &Files, typings: &Typings, home: &Home, library: &Library, file: &str) -> Result<Vec<Form>, String> {
    let page = Page::of(files, typings);
    let (names, called) = page.functions();
    let Some(offer) = offer_or_guess(home, library, &names, &called)? else { return Ok(vec![]) };
    let same = |line: &Line, other: &Line| line.gives == other.gives && line.params.iter().filter(|param| param.how != How::Option).map(|param| &param.kind).eq(other.params.iter().filter(|param| param.how != How::Option).map(|param| &param.kind));
    let mut found: Vec<Form> = Vec::new();
    for shape in &offer.shapes {
        let Some(ours) = page.shapes.iter().find(|line| line.on == shape.on && line.name == shape.name) else { continue };
        // An input that takes one of several kinds gives a form for each.
        let mut lines = vec![whole(shape)];
        let mut more = Vec::new();
        for (at, input) in lines[0].params.iter().filter_map(|param| shape.inputs.iter().find(|input| input.name == param.name)).enumerate() {
            for kind in input.kinds.iter().filter(|kind| **kind != lines[0].params[at].kind && !kind.starts_with('"')) {
                let mut other = lines[0].clone();
                other.params[at].kind = kind.clone();
                more.push(other);
            }
        }
        lines.extend(more);
        for mut line in lines {
            let theirs = if shape.theirs.is_empty() { shape.name.clone() } else { shape.theirs.clone() };
            if page.shapes.iter().any(|known| known.on == shape.on && (known.name == shape.name || known.theirs == theirs) && same(known, &line)) {
                continue;
            }
            // It is named for an input that the other has not, or else for what it takes.
            let new = line.params.iter().find(|param| param.how != How::Option && !ours.params.iter().any(|known| known.name == param.name)).map(|param| format!("with_{}", param.name));
            let words = |kind: &str| words_in(kind).map(|word| crate::languages::c::clang::snake(word, 0)).collect::<Vec<_>>().join("_");
            let other = line.params.iter().zip(&ours.params).find(|(param, known)| param.kind != known.kind).or(line.params.first().zip(line.params.first())).map(|(param, _)| format!("of_{}", words(&param.kind)));
            let name = format!("{}_{}", shape.name, new.or(other).unwrap_or("alone".into()));
            if found.iter().any(|form| form.name == name && form.of.0 == shape.on) {
                continue;
            }
            line.theirs = theirs;
            line.name = name.clone();
            found.push(Form { of: (shape.on.clone(), shape.name.clone()), name, line: squeezed(&line.text()), file: file.into(), inputs: line.params.iter().map(|param| param.name.clone()).collect(), needed: line.params.iter().filter(|param| param.how != How::Option).count() });
        }
    }
    Ok(found)
}
