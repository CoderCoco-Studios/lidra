//! The forms that dates and times are written in: docs/intent/time.

use crate::compiler::check::checker::Checker;
use crate::compiler::ast::problem::Problem;
use crate::compiler::check::typed::{Kind, LineKind, TextPart, Type, Value};

/// What a part needs of the type: a day, a clock or a zone.
#[derive(Clone, Copy, PartialEq)]
enum Of {
    Day,
    Clock,
    Zone,
}

/// Each part's name, what has it, and whether it is written in digits, whose number may
/// differ for some.
const PARTS: [(&str, Of, bool, bool); 24] = [
    ("year", Of::Day, true, false),
    ("short_year", Of::Day, true, false),
    ("month", Of::Day, true, true),
    ("padded_month", Of::Day, true, false),
    ("month_name", Of::Day, false, false),
    ("short_month", Of::Day, false, false),
    ("day", Of::Day, true, true),
    ("padded_day", Of::Day, true, false),
    ("nth_day", Of::Day, true, false),
    ("weekday", Of::Day, false, false),
    ("short_weekday", Of::Day, false, false),
    ("week", Of::Day, true, true),
    ("week_year", Of::Day, true, false),
    ("quarter", Of::Day, true, false),
    ("day_of_year", Of::Day, true, true),
    ("hour", Of::Clock, true, true),
    ("padded_hour", Of::Clock, true, false),
    ("hour_12", Of::Clock, true, true),
    ("am_pm", Of::Clock, false, false),
    ("minute", Of::Clock, true, false),
    ("second", Of::Clock, true, false),
    ("millisecond", Of::Clock, true, false),
    ("offset", Of::Zone, false, false),
    ("zone", Of::Zone, false, false),
];

/// The parts of a form in order, with `None` for letters that stand for themselves, or the
/// word that is no part. An empty word is a quote that is not closed.
fn parts_of(form: &str) -> Result<Vec<Option<usize>>, String> {
    let (mut parts, mut rest) = (Vec::new(), form);
    while let Some(first) = rest.chars().next() {
        if first == '\'' {
            let Some(end) = rest[1..].find('\'') else { return Err(String::new()) };
            // Two quotes with nothing between only keep parts apart.
            if end > 0 {
                parts.push(None);
            }
            rest = &rest[end + 2..];
        } else if first.is_ascii_alphabetic() {
            let word = &rest[..rest.find(|letter: char| !letter.is_ascii_alphanumeric() && letter != '_').unwrap_or(rest.len())];
            parts.push(Some(PARTS.iter().position(|part| part.0 == word).ok_or(word)?));
            rest = &rest[word.len()..];
        } else {
            parts.push(None);
            rest = &rest[first.len_utf8()..];
        }
    }
    Ok(parts)
}

impl Checker<'_> {
    /// Checks the form that a date or time is written in or read from.
    // @spec TIME-052, TIME-053
    pub fn form(&mut self, given: &Value, of: &Type, reads: bool) {
        if given.of == Type::Wrong {
            return;
        }
        let Some(form) = self.fixed_text(given) else {
            return self.report(given.span, "a form is a fixed text, so that it can be checked. Write it here, or in a const at the top of a file");
        };
        let parts = match parts_of(&form) {
            Ok(parts) => parts,
            Err(word) if word.is_empty() => return self.report(given.span, "this form opens a ' and never closes it"),
            Err(word) => {
                let known = PARTS.iter().map(|part| part.0);
                let more = if word.chars().any(|letter| letter.is_uppercase()) {
                    "Its parts are words, as in \"year-padded_month-padded_day\""
                } else {
                    "Letters that are no part go in single quotes"
                };
                let problem = Problem::new(given.span, format!("a form has no part called {word}. {more}"));
                self.problems.push(problem.suggest(&word, known));
                return;
            }
        };
        let used: Vec<usize> = parts.iter().flatten().copied().collect();
        if used.is_empty() {
            return self.report(given.span, "this form has no part, such as year");
        }
        let known = self.world.known;
        let is = |id| matches!(of, Type::Made(made, _) if *made == id);
        let has = |what: Of| is(known.zoned_time) || what != Of::Zone && is(known.local_time) || what == Of::Day && is(known.date) || what == Of::Clock && is(known.time_of_day);
        let a = self.world.a(of);
        if let Some(part) = used.iter().map(|part| PARTS[*part]).find(|part| !has(part.1)) {
            let more = if part.1 == Of::Zone { ". A ZonedTime has, which time.in_zone(zone) gives" } else { "" };
            return self.report(given.span, format!("{a} has no {}{more}", part.0));
        }
        if !reads {
            return;
        }
        let there = |names: &[&str]| used.iter().any(|part| names.contains(&PARTS[*part].0));
        if there(&["zone"]) {
            return self.report(given.span, "zone can be written but not read, since a clock knows its rules. Read a LocalTime, and use local.at(zone)");
        }
        let missing = |wanted: &[&[&'static str]]| wanted.iter().find(|names| !there(names)).map(|names| names[0]);
        let year: &[&str] = &["year", "short_year"];
        let day = [missing(&[year, &["month", "padded_month", "month_name", "short_month"], &["day", "padded_day", "nth_day"]]), missing(&[year, &["day_of_year"]]), missing(&[&["week_year"], &["week"], &["weekday", "short_weekday"]])];
        let hour = [missing(&[&["hour", "padded_hour"]]), missing(&[&["hour_12"], &["am_pm"]])];
        let needs_day = has(Of::Day) && day.iter().all(Option::is_some);
        let needs_hour = has(Of::Clock) && hour.iter().all(Option::is_some);
        let lacks = if needs_day {
            // What is missing of the way that the form began.
            if there(&["week_year", "week"]) && !there(year) { day[2] } else { day[0] }
        } else if needs_hour {
            if there(&["hour_12"]) { hour[1] } else { hour[0] }
        } else if is(known.zoned_time) && !there(&["offset"]) {
            Some("offset")
        } else {
            None
        };
        if let Some(lacks) = lacks {
            return self.report(given.span, format!("{a} cannot be read from this form, which has no {lacks}"));
        }
        let next = parts.windows(2).find_map(|two| match two {
            [Some(first), Some(next)] if PARTS[*first].3 && PARTS[*next].2 => Some((PARTS[*first].0, PARTS[*next].0)),
            _ => None,
        });
        if let Some((first, next)) = next {
            let more = if ["month", "day", "hour"].contains(&first) { format!(". Use padded_{first}") } else { ". Put something between them".into() };
            self.report(given.span, format!("{first} is one or two digits and stands right before {next}, so nothing says where it ends{more}"));
        }
    }

    /// The text of a value that is written in the code, or in a const outside every function.
    fn fixed_text(&self, value: &Value) -> Option<String> {
        match &value.kind {
            Kind::Text(parts) => parts.iter().map(|part| if let TextPart::Plain(text) = part { Some(text.as_str()) } else { None }).collect(),
            Kind::Const(id) => match &self.world.consts[*id].code.body.lines.last()?.kind {
                LineKind::Value(value) => self.fixed_text(value),
                _ => None,
            },
            _ => None,
        }
    }
}
