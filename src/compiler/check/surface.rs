//! What a library offers to other languages, as an output and the packages for them see it.

use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;

/// Everything after `export` in a library's file, and the types and errors that it needs.
#[derive(Default)]
pub struct Surface {
    /// The module's name, and its goal in the words of the file.
    pub name: String,
    pub goal: String,
    pub functions: Vec<Offered>,
    pub consts: Vec<ConstId>,
    /// The types with a name, each after those it is made from where that can be.
    pub types: Vec<Type>,
    /// The other types that a function is given or gives, such as a list.
    pub others: Vec<Type>,
    pub errors: Vec<ErrorId>,
    /// The kinds of access that its functions ask for.
    pub access: Vec<Access>,
    /// What each library that it imports may reach.
    pub reaches: Vec<String>,
}

/// A kind of access that a caller can hand over, whole or with limits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Access {
    pub name: &'static str,
    /// The functions of Lidra that limit it, each with the name of its input.
    pub limits: &'static [(&'static str, &'static str)],
}

// @spec CALLED-050
const ACCESS: [Access; 7] = [
    Access { name: "Files", limits: &[("inside", "folder"), ("of_app", "name")] },
    Access { name: "Network", limits: &[("only", "address")] },
    Access { name: "Programs", limits: &[("only", "name")] },
    Access { name: "Clock", limits: &[] },
    Access { name: "Random", limits: &[] },
    Access { name: "Settings", limits: &[] },
    Access { name: "Terminal", limits: &[] },
];

pub struct Offered {
    pub id: FunctionId,
    pub name: String,
    pub params: Vec<ParamInfo>,
    pub result: Type,
    /// The errors that it can give, those of the rules of what it is given too.
    pub errors: Vec<ErrorId>,
    /// Why it has to run outside WebAssembly, and may have to wait, if it does.
    pub outside: Option<String>,
    /// Whether its calls can go so deep that a thread of the caller's may lack the room.
    pub deep: bool,
    /// Its goal and the rules that it keeps, in the words of the file.
    pub reasons: Vec<String>,
}

impl Surface {
    /// Every type of which a value crosses by itself. The library takes one of each and
    /// gives it back, to check its rules or to try the package.
    pub fn crossing(&self) -> impl Iterator<Item = &Type> {
        self.types.iter().chain(&self.others)
    }
}

impl World<'_> {
    /// The access that a type stands for, if a caller can hand it over.
    pub fn access(&self, of: &Type) -> Option<Access> {
        let Type::Made(id, _) = of else { return None };
        ACCESS.into_iter().find(|access| self.is_access(*id) && access.name == self.types[*id].name)
    }

    /// Whether a type gets a name of its own in another language.
    pub fn is_offered_by_name(&self, of: &Type) -> bool {
        let known = &self.known;
        match of {
            Type::Made(id, _) if [known.option, known.list, known.map, known.set, known.bytes, known.duration].contains(id) => false,
            Type::Made(..) => self.said(of).is_none(),
            _ => false,
        }
    }

    /// A type's name with those of the types in its `< >`.
    pub fn name_apart(&self, of: &Type) -> String {
        match of {
            Type::Made(id, inside) => inside.iter().fold(self.types[*id].name.clone(), |name, of| name + &self.name_apart(of)),
            of => self.name(of),
        }
    }

    /// The types that a value of this one holds, as they are written in it.
    pub fn parts_of(&self, of: &Type) -> Vec<Type> {
        let Type::Made(id, inside) = of else { return vec![] };
        if self.said(of).is_some() {
            return vec![];
        }
        match &self.types[*id].kind {
            TypeKind::Cases(_) if *id == self.known.option => inside.clone(),
            TypeKind::Native => inside.clone(),
            TypeKind::Named(base) => vec![base.clone()],
            TypeKind::Record(fields) => self.fill_fields(*id, inside, fields).into_iter().map(|field| field.of).collect(),
            TypeKind::Cases(cases) => (0..cases.len()).flat_map(|case| self.case_fields(*id, inside, case)).map(|field| field.of).collect(),
        }
    }
}
