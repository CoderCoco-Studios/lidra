//! The names of a program's types and functions, how each type is laid out, and what
//! has been made of the program so far, by name.

use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use crate::compiler::steps::code::*;
use crate::compiler::steps::parts::Json;
use std::collections::HashMap;

/// How a type stands in memory.
pub enum Layout {
    Nothing,
    Bool,
    Number(Num),
    /// The address of a text, or of bytes.
    Text,
    Function,
    Error,
    Range,
    /// The address of a place that holds one.
    Lent(Type),
    Option(Type),
    List(Type),
    /// What the keys are, and what they lead to.
    Map(Type, Type),
    Record { plain: bool, fields: Vec<Field> },
    /// Only which case it is.
    Tag,
    Cases(Vec<Vec<Field>>),
    /// The runtime itself says what stands behind the address.
    Native { name: String, inside: Vec<Type> },
}

/// What the program is made of, by name.
#[derive(Default)]
pub struct Items {
    all: HashMap<String, Item>,
    /// The names of what is new or not as it was, for those who keep what they made of it.
    pub changed: Vec<String>,
}

impl Items {
    pub fn insert(&mut self, name: String, item: Item) {
        self.changed.push(name.clone());
        self.all.insert(name, item);
    }

    pub fn get(&self, name: &str) -> Option<&Item> {
        self.all.get(name)
    }

    pub fn contains_key(&self, name: &str) -> bool {
        self.all.contains_key(name)
    }

    /// Notes where a function comes from, which changes nothing that it does.
    pub fn comes_from(&mut self, name: &str, origin: Origin) {
        if let Some(Item::Function(function)) = self.all.get_mut(name) {
            function.origin = Some(origin);
        }
    }
}

pub struct Shapes<'w> {
    pub world: &'w World<'w>,
    /// Every name that stands for a type, or for several in a row.
    pub named: HashMap<String, Vec<Type>>,
    /// Every name of a function that makes up a value, with its type.
    pub(super) anys: HashMap<String, Type>,
    /// The functions that make data for a test, with the fields that each is given.
    pub(super) mocks: HashMap<String, (Type, Vec<bool>)>,
    /// The same for each function that writes a value as JSON or reads it.
    pub jsons: HashMap<String, (Json, Type)>,
    /// The names of the functions that say a date or time, and read one.
    pub said_names: HashMap<FunctionId, String>,
    pub items: Items,
    /// Each file's name for use in others.
    modules: Vec<String>,
}

impl<'w> Shapes<'w> {
    pub fn new(world: &'w World<'w>) -> Shapes<'w> {
        let modules = world.trees.iter().map(|tree| match (&tree.library, &tree.module) {
            (Some(library), _) => format!("{}_{}", library.language, crate::shared::names::file_name(&library.name).replace(|letter: char| !letter.is_ascii_alphanumeric(), "_")),
            (_, None) if tree.home.is_some() => format!("{}__tests", tree.tests_of.as_ref().map_or("", |name| &name.text)),
            (_, module) => {
                let of = if tree.package > 0 { format!("p{}_", tree.package) } else { String::new() };
                module.as_ref().map_or(String::new(), |module| of + &module.name.text)
            }
        });
        let modules = modules.collect();
        let mut shapes = Shapes { world, named: HashMap::new(), anys: HashMap::new(), mocks: HashMap::new(), jsons: HashMap::new(), said_names: HashMap::new(), items: Items::default(), modules };
        for of in [Type::Bool, Type::Text, Type::Nothing, Type::Num(Num::Int), Type::Num(Num::Decimal), Type::AnyError] {
            shapes.name(&of);
        }
        shapes.names(&[Type::Text, Type::Text]);
        shapes
    }

    /// How many names have a meaning so far, which only grows.
    pub fn known(&self) -> usize {
        self.named.len() + self.anys.len() + self.mocks.len() + self.jsons.len()
    }

    /// The start of the name of something a file declares.
    pub fn module(&self, file: usize) -> &str {
        if file == 0 { "" } else { &self.modules[file] }
    }

    /// The name of a type, which follows `T_`, `drop_` and so on.
    pub fn name(&mut self, of: &Type) -> String {
        let name = match of {
            Type::Nothing | Type::Never | Type::Wrong => "Unit".to_string(),
            Type::Bool => "Bool".into(),
            Type::Num(num) => num.name().into(),
            Type::Text => "Text".into(),
            Type::Function(_) => "Function".into(),
            Type::Error(_) | Type::AnyError => "Error".into(),
            Type::Range(_) => "Range".into(),
            Type::Lent(inner) => format!("Lent_{}", self.name(inner)),
            Type::Generic(_) | Type::Open(_) => unreachable!("{of:?} should have been filled in"),
            Type::Made(id, _) if *id == self.world.known.bytes => "Bytes".into(),
            Type::Made(id, inside) => {
                if let TypeKind::Named(base) = &self.world.types[*id].kind {
                    return self.name(base);
                }
                let known = &self.world.known;
                // A set is a map whose keys lead to nothing.
                let mut inside = inside.clone();
                if *id == known.set {
                    inside.push(Type::Nothing);
                }
                let info = &self.world.types[*id];
                let own = if *id == known.set { "Map".to_string() } else if info.file == 0 { info.name.clone() } else { format!("{}_{}", self.module(info.file), info.name) };
                if inside.is_empty() { own } else { format!("{own}_{}", self.names(&inside)) }
            }
        };
        self.named.entry(name.clone()).or_insert_with(|| vec![of.clone()]);
        name
    }

    /// The names of several types, one after the other.
    pub fn names(&mut self, of: &[Type]) -> String {
        let name = of.iter().map(|of| self.name(of)).collect::<Vec<_>>().join("_");
        if of.len() > 1 {
            self.named.entry(name.clone()).or_insert_with(|| of.to_vec());
        }
        name
    }

    /// The type itself, or what a named type is made from.
    pub fn plain(&self, of: &Type) -> Type {
        match of {
            Type::Made(id, _) => match &self.world.types[*id].kind {
                TypeKind::Named(base) => self.plain(base),
                _ => of.clone(),
            },
            _ => of.clone(),
        }
    }

    /// Whether a type is a small value on its own, with no count anywhere in it.
    // @spec MEM-014
    pub fn is_plain(&self, of: &Type) -> bool {
        self.size(of, &mut Vec::new()).is_some()
    }

    /// The bytes of a plain type, or nothing for one that counts.
    fn size(&self, of: &Type, seen: &mut Vec<Type>) -> Option<usize> {
        let of = self.plain(of);
        match &of {
            Type::Nothing | Type::Never | Type::Wrong => Some(0),
            Type::Bool => Some(1),
            Type::Num(Num::Decimal) => Some(32),
            Type::Num(_) => Some(8),
            Type::Range(_) => Some(24),
            Type::Made(id, inside) => {
                if seen.contains(&of) {
                    return None;
                }
                seen.push(of.clone());
                let size = if *id == self.world.known.option {
                    self.size(&inside[0], seen).map(|size| size + 8)
                } else {
                    match &self.world.types[*id].kind {
                        TypeKind::Record(fields) => {
                            let fields = self.world.fill_fields(*id, inside, fields);
                            let sizes: Option<Vec<usize>> = fields.iter().map(|field| self.size(&field.of, seen)).collect();
                            sizes.map(|sizes| sizes.into_iter().sum()).filter(|size| *size <= 32 && !self.world.is_app(*id))
                        }
                        // The runtime holds a program's actions and what its views remember,
                        // whatever those are.
                        TypeKind::Cases(cases) => Some(4).filter(|_| ![self.world.known.action, self.world.known.memory].contains(id) && cases.iter().all(|case| case.fields.is_empty())),
                        TypeKind::Native | TypeKind::Named(_) => None,
                    }
                };
                seen.pop();
                size
            }
            _ => None,
        }
    }

    /// Whether the runtime itself says what a type looks like.
    fn is_access(&self, id: TypeId) -> bool {
        let known = &self.world.known;
        matches!(self.world.types[id].kind, TypeKind::Native) && ![known.list, known.map, known.set, known.bytes].contains(&id)
    }

    /// How a type stands in memory. A named type has the layout of what it is made from.
    pub fn layout(&self, of: &Type) -> Layout {
        let known = &self.world.known;
        match &self.plain(of) {
            Type::Lent(inner) => Layout::Lent((**inner).clone()),
            Type::Bool => Layout::Bool,
            Type::Num(num) => Layout::Number(*num),
            Type::Text => Layout::Text,
            Type::Function(_) => Layout::Function,
            Type::Error(_) | Type::AnyError => Layout::Error,
            Type::Range(_) => Layout::Range,
            Type::Made(id, _) if *id == known.bytes => Layout::Text,
            Type::Made(id, inside) if *id == known.option => Layout::Option(inside[0].clone()),
            Type::Made(id, inside) if *id == known.list => Layout::List(inside[0].clone()),
            Type::Made(id, inside) if *id == known.map || *id == known.set => Layout::Map(inside[0].clone(), inside.get(1).cloned().unwrap_or(Type::Nothing)),
            Type::Made(id, inside) if self.is_access(*id) => Layout::Native { name: self.world.types[*id].name.clone(), inside: inside.clone() },
            of @ Type::Made(id, _) => {
                let plain = self.is_plain(of);
                let mut parts = self.parts(of);
                match &self.world.types[*id].kind {
                    TypeKind::Record(_) => Layout::Record { plain, fields: parts.swap_remove(0) },
                    _ if plain => Layout::Tag,
                    _ => Layout::Cases(parts),
                }
            }
            _ => Layout::Nothing,
        }
    }

    /// A function of Lidra's runtime, made for these types.
    pub fn native(&mut self, name: &str, of: &[Type]) -> String {
        if of.is_empty() {
            return name.to_string();
        }
        let of = if name.starts_with("map_") && of.len() == 1 { [of, &[Type::Nothing]].concat() } else { of.to_vec() };
        format!("{name}_{}", self.names(&of))
    }

    /// The type itself, as the code of a function names it.
    pub fn of(&mut self, of: &Type) -> Of {
        Of::Type(self.name(of))
    }

    /// The name of an entry of a map in memory.
    pub fn entry(&mut self, key: &Type, value: &Type) -> String {
        format!("entry_{}_{}", self.name(key), self.name(value))
    }

    /// Names every type that Lidra's own library has or uses.
    pub fn library_names(&mut self) {
        fn is_open(of: &Type) -> bool {
            match of {
                Type::Generic(_) | Type::Open(_) => true,
                Type::Lent(inner) => is_open(inner),
                Type::Made(_, inside) => inside.iter().any(is_open),
                _ => false,
            }
        }
        let world = self.world;
        let types = (0..world.types.len()).filter(|id| world.types[*id].file == 0 && world.types[*id].generics.is_empty()).map(|id| Type::Made(id, vec![]));
        let used = world.functions.iter().filter(|function| function.file == 0).flat_map(|function| function.params.iter().map(|param| &param.of).chain([&function.result]));
        let all: Vec<Type> = types.chain(used.filter(|of| !is_open(of)).cloned()).collect();
        for of in all {
            for of in [world.option(of.clone()), world.list(of.clone()), of] {
                self.name(&of);
            }
        }
        self.runtime_names("Agents");
    }

    /// Names what the runtime needs to know for a type that it has itself.
    pub fn runtime_names(&mut self, own: &str) {
        let list = self.world.list(Type::Text);
        self.name(&list);
        self.name(&Type::Made(self.world.known.map, vec![Type::Text, Type::Text]));
        if let Some(Meaning::Type(ran)) = self.world.names[0].get("Ran").copied() {
            let ran = Type::Made(ran, vec![]);
            self.names(&[Type::Text, ran.clone()]);
            self.name(&Type::Made(self.world.known.map, vec![Type::Text, ran]));
        }
        if let Some(Meaning::Type(asked)) = self.world.names[0].get("Request").copied() {
            let list = self.world.list(Type::Made(asked, vec![]));
            self.name(&list);
        }
        for text in [Type::Text, Type::INT] {
            self.name(&self.world.option(text));
        }
        for file in ["Reader", "Writer", "Editor", "Zone", "Ran", "Running", "Answer", "Connection", "Mocked"].iter().filter_map(|name| self.world.names[0].get(*name)) {
            if let Meaning::Type(id) = file {
                self.name(&self.world.option(Type::Made(*id, vec![])));
            }
        }
        if own == "Agents" {
            // What an agent sends is read as what a person types.
            self.name(&Type::Made(self.world.known.terminal, vec![]));
        }
    }

    /// Names what the runtime needs to know about a pool of these.
    pub fn pool_parts(&mut self, of: &Type) {
        let option = self.world.option(of.clone());
        self.name(&self.world.list(option));
        for id in [self.world.known.pool, self.world.known.reference] {
            self.name(&Type::Made(id, vec![of.clone()]));
        }
    }

    /// The name of a case that holds something, or of the one value of a case that does not.
    pub fn case(&mut self, of: &Type, case: usize) -> String {
        let name = self.name(of);
        let Type::Made(id, _) = self.plain(of) else { return name };
        format!("{name}__{}", self.world.cases(id)[case].name)
    }

    /// The name of an error.
    pub fn error(&self, id: ErrorId) -> String {
        let info = &self.world.errors[id];
        format!("E_{}_{}", self.module(info.file), info.name.replace('.', "__"))
    }

    /// The fields of a record, or of each case that holds something.
    pub fn parts(&self, of: &Type) -> Vec<Vec<Field>> {
        let Type::Made(id, inside) = of else { return vec![] };
        match &self.world.types[*id].kind {
            TypeKind::Record(fields) => vec![self.world.fill_fields(*id, inside, fields)],
            TypeKind::Cases(cases) => (0..cases.len()).map(|case| self.world.case_fields(*id, inside, case)).collect(),
            _ => vec![],
        }
    }
}
