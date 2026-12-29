//! Values that the runtime works on where they stand, without knowing their type: it is
//! given their address, how many bytes they take, and the functions here.

use super::*;

/// What a function here takes: the address of a value that nothing changes.
fn takes(names: &[&str]) -> Vec<(Of, String)> {
    names.iter().map(|name| (Of::Any, name.to_string())).collect()
}

impl Shapes<'_> {
    /// The value at an address of anything.
    pub(super) fn there(&mut self, of: &Type, at: &str) -> Code {
        name(at).cast(self.of(of).at()).there()
    }

    /// The name of one of these functions, or nothing for a type that has no count.
    pub(super) fn counted(&mut self, what: &str, of: &Type) -> Code {
        if self.is_plain(of) { Code::None } else { name(format!("{what}_{}", self.name(of))) }
    }

    /// What the runtime has to know to hold values of a type.
    pub(super) fn facts(&mut self, of: &Type) -> Code {
        name(format!("facts_{}", self.name(of))).place()
    }

    pub(super) fn map_facts(&mut self, key: &Type, value: &Type) -> Code {
        name(format!("map_facts_{}", self.names(&[key.clone(), value.clone()]))).place()
    }

    pub(super) fn on_place(&mut self, what: &str, types: &[Type]) -> Option<Item> {
        if let ("map_facts", [key, value]) = (what, types) {
            return Some(self.facts_of_map(key, value));
        }
        let [of] = types else { return None };
        let of = &self.plain(of);
        let own = self.name(of);
        // Works on one value, or gives something about it.
        let mut on_one = |does: &str, gives: Option<Of>| {
            let value = call!(format!("{does}_{own}"), self.there(of, "it"));
            let body = if gives.is_some() { give(value) } else { Line::Do(value) };
            Some(Item::Function(Function::new(gives, takes(&["it"]), vec![body])))
        };
        match what {
            "keep_at" => on_one("keep", None),
            "drop_at" => on_one("drop", None),
            "share_at" => on_one("share", None),
            "hash_at" => on_one("hash", Some(Of::UInt)),
            "same_at" | "order_at" => {
                let does = what.trim_end_matches("_at");
                let value = call!(format!("{does}_{own}"), self.there(of, "a"), self.there(of, "b"));
                let gives = if does == "same" { Of::Bool } else { Of::Small };
                Some(Item::Function(Function::new(Some(gives), takes(&["a", "b"]), vec![give(value)])))
            }
            // A number of any size, as the largest of its kind.
            "whole_at" | "real_at" => {
                let to = if what == "whole_at" { Of::Int } else { Of::Float };
                let value = self.there(of, "it").cast(to.clone());
                Some(Item::Function(Function::new(Some(to), takes(&["it"]), vec![give(value)])))
            }
            "facts" => {
                let number = matches!(of, Type::Num(num) if *num != Num::Decimal);
                Some(Item::Fixed("facts", vec![Code::Size(self.of(of)), self.counted("keep_at", of), self.counted("drop_at", of), number.into()]))
            }
            _ => None,
        }
    }

    fn facts_of_map(&mut self, key: &Type, value: &Type) -> Item {
        let entry = self.entry(key, value);
        let own = self.name(key);
        let map = self.names(&[key.clone(), value.clone()]);
        let parts = vec![
            self.facts(key),
            self.facts(value),
            Code::Size(Of::Whole(entry.clone())),
            Code::Before(entry.clone(), "key"),
            Code::Before(entry, "value"),
            name(format!("same_at_{own}")),
            name(format!("hash_at_{own}")),
            name(format!("map_end_{map}")),
        ];
        Item::Fixed("map_facts", parts)
    }
}
