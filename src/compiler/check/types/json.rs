//! What JSON can hold of a type, and how dates and times are said in it.

use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;

impl World<'_> {
    /// Why JSON cannot hold a type, or nothing if it can.
    // @spec JSON-002, JSON-005
    pub fn json_trouble(&self, of: &Type, promise: Promise) -> Option<String> {
        if let Some(why) = self.broken(of, if promise == Promise::Sent { promise } else { Promise::Data }) {
            return Some(format!("JSON holds only data, and {why}"));
        }
        self.json_inside(of, &mut Vec::new())
    }

    fn json_inside(&self, of: &Type, seen: &mut Vec<Type>) -> Option<String> {
        if seen.contains(of) {
            return None;
        }
        seen.push(of.clone());
        let fields = |seen: &mut Vec<Type>, fields: Vec<Field>| {
            fields.into_iter().find_map(|field| match &field.of {
                Type::Error(_) | Type::AnyError => Some(format!("JSON holds only data, and {}'s {} is an error", self.a(of), field.name)),
                inner => self.json_inside(inner, seen),
            })
        };
        match of {
            Type::Error(_) | Type::AnyError => Some("JSON holds only data, and an error is not data".into()),
            Type::Made(id, inside) => match &self.types[*id].kind {
                TypeKind::Cases(_) if *id == self.known.option => {
                    if self.may_be_null(&inside[0]) {
                        let would = if let Type::Generic(_) = inside[0] { "might" } else { "would" };
                        return Some(format!("JSON writes None as null, so {} {would} not read back as it was", self.a(of)));
                    }
                    self.json_inside(&inside[0], seen)
                }
                TypeKind::Native => inside.iter().find_map(|inner| self.json_inside(inner, seen)),
                TypeKind::Named(base) => self.json_inside(base, seen),
                TypeKind::Record(_) => fields(seen, self.fields(*id, inside).unwrap_or_default()),
                TypeKind::Cases(cases) => (0..cases.len()).find_map(|case| fields(seen, self.case_fields(*id, inside, case))),
            },
            _ => None,
        }
    }

    /// Whether a value of this type may be written as `null`.
    fn may_be_null(&self, of: &Type) -> bool {
        match of {
            Type::Generic(_) => true,
            Type::Made(id, _) if *id == self.known.option || *id == self.known.json => true,
            Type::Made(id, _) => matches!(&self.types[*id].kind, TypeKind::Named(base) if self.may_be_null(base)),
            _ => false,
        }
    }

    /// The functions of Lidra's library that say a type as text and read it: a date
    /// or a time.
    pub fn said(&self, of: &Type) -> Option<Said> {
        let known = &self.known;
        let Type::Made(id, _) = of else { return None };
        let (scan, say, what, mark) = match *id {
            id if id == known.date => ("scan_date", "say_date", "a date such as 2027-01-05", "$date"),
            id if id == known.time_of_day => ("scan_time", "say_time", "a time such as 09:30:00", "$clock"),
            id if id == known.local_time => ("scan_local", "say_local", "a time such as 2027-01-05T09:30:00", "$time"),
            id if id == known.time => ("scan_moment", "say_moment", "a time such as 2027-01-05T09:30:00Z", "$time"),
            id if id == known.year_month => ("scan_year_month", "say_year_month", "a month such as 2027-01", ""),
            id if id == known.month_day => ("scan_month_day", "say_month_day", "a day such as 01-05", ""),
            id if id == known.year_week => ("scan_year_week", "say_year_week", "a week such as 2027-W01", ""),
            _ => return None,
        };
        let (Some(Meaning::Function(scan)), Some(Meaning::Function(say))) = (self.names[0].get(scan), self.names[0].get(say)) else { return None };
        Some(Said { say: *say, scan: *scan, what, mark })
    }
}

pub struct Said {
    pub say: FunctionId,
    pub scan: FunctionId,
    pub what: &'static str,
    /// What it is marked as for an engine with a type of its own for it.
    pub mark: &'static str,
}
