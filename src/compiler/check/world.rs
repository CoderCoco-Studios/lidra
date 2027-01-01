//! Everything the files of a program declare.

use std::path::PathBuf;
use crate::compiler::ast::source::{Files, Span};
use crate::compiler::ast::tree;
use crate::compiler::check::typed::*;
use std::collections::{HashMap, HashSet};
use crate::compiler::ast::tree::SYSTEM;

/// The kinds of access in `system`.
// @spec ACCESS-001
pub const ACCESS: [&str; 9] = ["Terminal", "Screen", "Files", "Network", "Clock", "Random", "Settings", "Programs", "Agents"];

/// Every kind of access, as a sentence lists them.
pub fn all_access() -> String {
    let (last, others) = ACCESS.split_last().expect("there are nine");
    format!("{} and {last}", others.join(", "))
}

/// The types that Lidra's own library declares and the compiler knows.
#[derive(Default, Clone, Copy)]
pub struct Known {
    pub option: TypeId,
    pub list: TypeId,
    pub map: TypeId,
    pub set: TypeId,
    pub bytes: TypeId,
    pub terminal: TypeId,
    pub queue: TypeId,
    pub locked: TypeId,
    pub pool: TypeId,
    pub reference: TypeId,
    pub view: TypeId,
    pub action: TypeId,
    pub memory: TypeId,
    pub screen: TypeId,
    pub agents: TypeId,
    pub duration: TypeId,
    pub time: TypeId,
    pub date: TypeId,
    pub time_of_day: TypeId,
    pub zoned_time: TypeId,
    pub period: TypeId,
    pub year_month: TypeId,
    pub month_day: TypeId,
    pub year_week: TypeId,
    pub local_time: TypeId,
    pub json: TypeId,
    pub recording: TypeId,
    pub divide_by_zero: ErrorId,
    pub not_a_number: ErrorId,
    pub too_big: ErrorId,
}

impl Known {
    /// Whether this is a day, a week, a month or a time on a clock, the earlier ones being less.
    pub fn is_calendar(&self, id: TypeId) -> bool {
        [self.date, self.time_of_day, self.local_time, self.year_month, self.month_day, self.year_week].contains(&id)
    }
}

pub struct World<'a> {
    pub files: &'a Files,
    pub trees: &'a [tree::File],
    pub known: Known,
    pub types: Vec<TypeInfo<'a>>,
    pub errors: Vec<ErrorInfo<'a>>,
    pub functions: Vec<FunctionInfo<'a>>,
    pub consts: Vec<ConstInfo<'a>>,
    pub generics: Vec<GenericInfo>,
    /// What each name means, in each file.
    pub names: Vec<HashMap<String, Meaning>>,
    /// The cases each file can see, by name.
    pub cases: Vec<HashMap<String, Vec<(TypeId, usize)>>>,
    /// The functions called on a value of a type, by the type's name and theirs.
    pub methods: HashMap<(String, String), Vec<FunctionId>>,
    pub mocks: Vec<MockInfo<'a>>,
    /// The functions that some test puts others in place of.
    pub swapped: HashSet<FunctionId>,
    /// The app's state and its actions.
    pub app: Option<App>,
    /// What the app's state starts as.
    pub start: Vec<Value>,
    /// Every action, in the order of the cases of `Action`: the app's, then each view's.
    pub actions: Vec<FunctionId>,
    /// The names of Lidra's own library that a program can use.
    pub shown: HashSet<String>,
    /// The files packed into the program, each once.
    pub packed: Vec<PathBuf>,
    /// Whether only a browser shows all that the program draws.
    pub needs_browser: bool,
}

#[derive(Clone, Copy)]
pub struct App {
    pub file: usize,
    pub state: TypeId,
    pub action: TypeId,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Meaning {
    Type(TypeId),
    Error(ErrorId),
    Function(FunctionId),
    Const(ConstId),
    /// A file packed into the program.
    Packed(usize),
}

pub struct GenericInfo {
    pub name: String,
    pub promise: Promise,
    /// The records that it includes, whatever it is.
    pub parts: Vec<TypeId>,
    /// Whether it stands for errors.
    pub errors: bool,
}

#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
pub enum Promise {
    None,
    /// Whatever can go to another language's library: data, and what stays in one.
    Sent,
    Data,
    Equal,
    Ordered,
}

pub struct TypeInfo<'a> {
    pub name: String,
    pub file: usize,
    pub span: Span,
    pub generics: Vec<GenericId>,
    pub kind: TypeKind,
    pub why: Option<&'a tree::Words>,
    /// The records that it includes itself.
    pub parts: Vec<TypeId>,
    pub rules: Vec<RuleInfo<'a>>,
}

#[derive(Clone)]
pub enum TypeKind {
    Record(Vec<Field>),
    Cases(Vec<CaseInfo>),
    Named(Type),
    Native,
}

#[derive(Clone, Debug)]
pub struct Field {
    pub name: String,
    pub of: Type,
}

#[derive(Clone)]
pub struct CaseInfo {
    pub name: String,
    pub fields: Vec<Field>,
}

pub struct RuleInfo<'a> {
    pub name: String,
    pub tree: &'a tree::Rule,
    pub error: ErrorId,
    pub code: Code,
    /// For a rule of a part: the part, the rule's place there, and the place of the
    /// part's first field here.
    pub from: Option<(TypeId, usize, usize)>,
}

pub struct ErrorInfo<'a> {
    /// With its type before a dot, for the error of a rule.
    pub name: String,
    pub file: usize,
    pub span: Span,
    pub fields: Vec<Field>,
    pub words: &'a tree::Words,
    pub code: Code,
}

pub struct FunctionInfo<'a> {
    pub name: String,
    pub file: usize,
    pub tree: &'a tree::Function,
    pub generics: Vec<GenericId>,
    pub params: Vec<ParamInfo>,
    pub result: Type,
    pub fails: Fails,
    /// The names of the functions it calls, itself or through function values.
    pub calls: Vec<FunctionId>,
    /// Where it calls each function of Lidra's own library.
    pub meets: Vec<(Span, FunctionId)>,
    /// For a view's action: the view.
    pub view: Option<FunctionId>,
    pub code: Code,
    /// A view's states and actions.
    pub memory: Option<ViewMemory>,
    /// For an action of a mock: the mock. It is given what the mock holds before all else.
    pub mock: Option<usize>,
}

/// A mock of a service or library: a record that every copy shares the states of.
pub struct MockInfo<'a> {
    pub tree: &'a tree::Mock,
    pub file: usize,
    pub of: TypeId,
    /// A record of its states.
    pub state: TypeId,
    pub start: Vec<Value>,
    pub actions: Vec<FunctionId>,
    /// For a mock of a library: each function that it does the work of, and by which
    /// action. One without an action gives what stays in the library.
    pub does: Vec<(FunctionId, Option<FunctionId>)>,
}

impl MockInfo<'_> {
    /// The library's type whose function an action is, and `_`, or nothing.
    pub fn owner_of(&self, action: FunctionId) -> String {
        let at = self.actions.iter().position(|id| *id == action);
        at.and_then(|at| self.tree.actions[at].owner.as_ref()).map_or(String::new(), |owner| format!("{}_", owner.text))
    }
}

#[derive(Clone)]
pub struct ViewMemory {
    /// A record of the view's states.
    pub state: TypeId,
    pub start: Vec<Value>,
    /// Its case of `Memory`.
    pub case: usize,
    pub actions: Vec<FunctionId>,
}

#[derive(Clone)]
pub struct ParamInfo {
    pub name: String,
    pub of: Type,
    pub start: Option<Value>,
    /// Whether this is an `Option` that a plain value may be given for, as an option of
    /// a library's function is.
    pub loose: bool,
    /// The only texts it takes, or none if it takes any.
    pub choices: Vec<String>,
}

pub struct ConstInfo<'a> {
    pub name: String,
    pub file: usize,
    pub span: Span,
    pub tree: &'a tree::Const,
    pub of: Type,
    pub code: Code,
    /// The functions it is worked out with.
    pub calls: Vec<FunctionId>,
    pub state: ConstState,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ConstState {
    Waiting,
    Checking,
    Done,
}

impl World<'_> {
    pub fn option(&self, inside: Type) -> Type {
        Type::Made(self.known.option, vec![inside])
    }

    pub fn set(&self, inside: Type) -> Type {
        Type::Made(self.known.set, vec![inside])
    }

    pub fn list(&self, inside: Type) -> Type {
        Type::Made(self.known.list, vec![inside])
    }

    /// What is inside, if this is the type given.
    pub fn inside<'t>(&self, of: &'t Type, wanted: TypeId) -> Option<&'t [Type]> {
        match of {
            Type::Made(id, inside) if *id == wanted => Some(inside),
            _ => None,
        }
    }

    /// Whether a name of Lidra's library means the same in every file: the types that
    /// hold others, and the errors that access gives back.
    // @spec STR-073, VAL-002
    pub fn is_fixed(&self, meaning: Meaning) -> bool {
        let name = match meaning {
            Meaning::Type(id) => &self.types[id].name,
            Meaning::Error(id) => &self.errors[id].name,
            _ => return false,
        };
        matches!(
            name.as_str(),
            "Option" | "List" | "Map" | "Set" | "Bytes" | "NoSuchFile" | "FileError" | "TooSlow" | "ProgramError" | "NetworkError"
        )
    }

    /// The function of Lidra's library that gives the next line, for lines that are
    /// read as a loop asks for them: `next_lines` for `Lines`.
    // @spec FLOW-034
    pub fn steps_of(&self, of: &Type) -> Option<FunctionId> {
        let Type::Made(id, _) = of else { return None };
        let info = &self.types[*id];
        match self.names[0].get(&format!("next_{}", info.name.to_lowercase())) {
            Some(Meaning::Function(step)) if info.file == 0 => Some(*step),
            _ => None,
        }
    }

    /// Whether this is something outside the program that `main` is given.
    pub fn is_access(&self, id: TypeId) -> bool {
        let info = &self.types[id];
        info.file == 0 && ACCESS.contains(&info.name.as_str())
    }

    /// The kind of access that a type is, without `system.`.
    pub fn access_kind(&self, of: &Type) -> Option<&str> {
        match of {
            Type::Made(id, _) if self.is_access(*id) => Some(&self.types[*id].name),
            _ => None,
        }
    }

    /// Whether `main` asks for this kind of access.
    pub fn main_asks_for(&self, kind: &str) -> bool {
        self.main().is_some_and(|main| main.params.iter().any(|param| self.access_kind(&param.of) == Some(kind)))
    }

    /// Whether a file is the program's own, and no part of Lidra or of a library's typings.
    pub fn is_own(&self, file: usize) -> bool {
        file > 0 && self.trees[file].library.is_none()
    }

    /// What a name means in Lidra's own library, for code outside it. Its functions
    /// are its own business.
    // @spec STR-072
    pub fn library(&self, name: &str) -> Option<Meaning> {
        self.names[0].get(name).copied().filter(|_| self.shown.contains(name))
    }

    /// What an action of a view leaves: the view's memory, and what to do next.
    pub fn acted(&self) -> Type {
        if let Some(Meaning::Type(id)) = self.names[0].get("Acted") { Type::Made(*id, vec![]) } else { Type::Wrong }
    }

    pub fn main(&self) -> Option<&FunctionInfo<'_>> {
        self.functions.iter().find(|function| function.name == "main" && function.file > 0 && function.tree.role == tree::Role::Function)
    }

    /// The functions of a library as this file imports them, where it gives some of the
    /// library's errors names of its own.
    pub fn renamed(&self, importer: usize, typings: usize) -> Option<usize> {
        self.trees.iter().position(|tree| tree.renamed.as_ref().is_some_and(|renamed| renamed.importer == importer && renamed.typings == typings))
    }

    /// The mock that a type is, if it is one.
    pub fn mock_of(&self, id: TypeId) -> Option<usize> {
        self.mocks.iter().position(|mock| mock.of == id)
    }

    /// Whether values of a type stay in a library, and the program only holds them.
    pub fn is_held(&self, id: TypeId) -> bool {
        let info = &self.types[id];
        let holds = |field: &Field| matches!(&field.of, Type::Made(inner, _) if self.types[*inner].file == 0 && ["Held", "CHeld"].contains(&self.types[*inner].name.as_str()));
        let theirs = if info.file > 0 { self.trees[info.file].library.is_some() } else { self.is_any(id) };
        theirs && matches!(&info.kind, TypeKind::Record(fields) if fields.iter().any(holds))
    }

    /// Whether this is the type of a library's value that nobody knows yet.
    pub fn is_any(&self, id: TypeId) -> bool {
        self.types[id].file == 0 && self.types[id].name == "Any"
    }

    pub fn is_app(&self, id: TypeId) -> bool {
        self.app.is_some_and(|app| app.state == id)
    }

    /// The type as code writes it.
    /// The functions that some code can reach, starting from `main`.
    pub fn reached(&self) -> Vec<FunctionId> {
        // A screen calls an app's actions and views by itself.
        let starts = self.functions.iter().enumerate().filter(|(_, function)| function.file > 0 && (function.name == "main" || function.tree.role != tree::Role::Function));
        self.reached_from(starts.map(|(id, _)| id).collect())
    }

    /// Every function that these call, and they themselves.
    pub fn reached_from(&self, starts: Vec<FunctionId>) -> Vec<FunctionId> {
        let mut reached = starts;
        let mut known: std::collections::HashSet<FunctionId> = reached.iter().copied().collect();
        let mut at = 0;
        while at < reached.len() {
            reached.extend(self.functions[reached[at]].calls.iter().filter(|next| known.insert(**next)));
            at += 1;
        }
        reached
    }

    /// Whether the program holds what is packed at this place. What draws a view that
    /// nothing shows is left out.
    // @spec BRING-004
    pub fn holds_packed(&self, at: usize) -> bool {
        let draws = |function: &FunctionInfo| function.tree.brought.as_ref().is_some_and(|brought| brought.made.as_ref() == Some(&self.packed[at]));
        let mut views = self.functions.iter().enumerate().filter(|(_, function)| draws(function)).peekable();
        views.peek().is_none() || views.any(|(id, _)| self.functions.iter().any(|function| function.calls.contains(&id)))
    }

    pub fn name(&self, of: &Type) -> String {
        match of {
            Type::Nothing | Type::Never => "nothing".into(),
            Type::Wrong => "something unknown".into(),
            Type::Bool => "Bool".into(),
            Type::Num(num) => num.name().into(),
            Type::Text => "Text".into(),
            Type::Made(id, _) if self.is_access(*id) => format!("{SYSTEM}.{}", self.types[*id].name),
            Type::Made(id, inside) if inside.is_empty() => self.types[*id].name.clone(),
            Type::Made(id, inside) => {
                let inside: Vec<String> = inside.iter().map(|of| self.name(of)).collect();
                format!("{}<{}>", self.types[*id].name, inside.join(", "))
            }
            Type::Function(function) => {
                let params: Vec<String> = function
                    .params
                    .iter()
                    .map(|(name, of)| {
                        let (shared, of) = if let Type::Lent(inner) = of { ("shared ", &**inner) } else { ("", of) };
                        if name.is_empty() { format!("{shared}{}", self.name(of)) } else { format!("{shared}{name}: {}", self.name(of)) }
                    })
                    .collect();
                let result = if function.result == Type::Nothing { String::new() } else { format!(" -> {}", self.name(&function.result)) };
                let fails = self.fail_names(&function.fails);
                let fails = if fails.is_empty() { String::new() } else { format!(" fails {}", fails.join(", ")) };
                format!("fn({}){result}{fails}", params.join(", "))
            }
            Type::Generic(id) => self.generics[*id].name.clone(),
            Type::Open(_) => "_".into(),
            Type::Error(id) => self.errors[*id].name.clone(),
            Type::AnyError => "Error".into(),
            Type::Range(_) => "range".into(),
            Type::Lent(inner) => format!("shared {}", self.name(inner)),
        }
    }

    pub fn fail_names(&self, fails: &Fails) -> Vec<String> {
        fails
            .iter()
            .filter_map(|fail| match fail {
                Fail::Known(id) => Some(self.errors[*id].name.clone()),
                Fail::Generic(id) => Some(self.generics[*id].name.clone()),
                Fail::Open(_) => None,
            })
            .collect()
    }

    /// The type after `a` or `an`, as a sentence needs it.
    pub fn a(&self, of: &Type) -> String {
        match of {
            Type::Nothing | Type::Never => "nothing".into(),
            Type::Wrong => "something unknown".into(),
            Type::Function(_) => "a function".into(),
            Type::Made(id, _) if self.is_app(*id) => "the app".into(),
            _ => a(&self.name(of)),
        }
    }

    pub fn why(&self, words: &tree::Words) -> String {
        reason(self.files, words)
    }

    /// A rule or choice with its reason.
    /// The goal that stands on what has this name, as a problem shows it.
    // @spec STR-087
    pub fn goal_of(&self, file: usize, name: &tree::Name) -> Vec<String> {
        let goal = self.trees[file].reasons_on(name).and_then(|reasons| reasons.goal.as_ref());
        goal.map(|goal| format!("its goal: {}", self.why(goal))).into_iter().collect()
    }

    pub fn promise(&self, promise: &tree::Promise) -> String {
        format!("{} {}: {}", promise.kind, promise.name.text, self.why(&promise.why))
    }

    /// The fields of a record, with what is inside it filled in.
    pub fn fields(&self, id: TypeId, inside: &[Type]) -> Option<Vec<Field>> {
        let TypeKind::Record(fields) = &self.types[id].kind else { return None };
        Some(self.fill_fields(id, inside, fields))
    }

    /// Whether a type is this record, or includes it.
    // @spec REUSE-011
    pub fn includes(&self, id: TypeId, part: TypeId) -> bool {
        id == part || self.types[id].parts.iter().any(|inner| self.includes(*inner, part))
    }

    /// Whether what a type stands for surely has a part.
    pub fn has_part(&self, of: &Type, part: TypeId) -> bool {
        match of {
            Type::Made(id, _) => self.includes(*id, part),
            Type::Generic(id) => self.generics[*id].parts.iter().any(|has| self.includes(*has, part)),
            _ => false,
        }
    }

    /// The fields that are known of a name in `< >`: those of its parts.
    // @spec REUSE-010
    pub fn part_fields(&self, id: GenericId) -> Vec<Field> {
        self.generics[id].parts.iter().flat_map(|part| self.fields(*part, &[]).unwrap_or_default()).collect()
    }

    /// Where a rule is written, and which of the fields it reads: how many stand
    /// before them, and how many they are if not all.
    // @spec REUSE-005
    pub fn rule_of(&self, id: TypeId, at: usize) -> (TypeId, usize, usize, Option<usize>) {
        let Some((part, rule, first)) = self.types[id].rules[at].from else { return (id, at, 0, None) };
        let (home, rule, before, count) = self.rule_of(part, rule);
        (home, rule, first + before, count.or_else(|| self.fields(part, &[]).map(|fields| fields.len())))
    }

    pub fn fill_fields(&self, id: TypeId, inside: &[Type], fields: &[Field]) -> Vec<Field> {
        let fill = Fill::of(&self.types[id].generics, inside);
        fields.iter().map(|field| Field { name: field.name.clone(), of: fill.of_type(&field.of) }).collect()
    }

    pub fn case_fields(&self, id: TypeId, inside: &[Type], case: usize) -> Vec<Field> {
        let TypeKind::Cases(cases) = &self.types[id].kind else { return Vec::new() };
        self.fill_fields(id, inside, &cases[case].fields)
    }

    pub fn cases(&self, id: TypeId) -> &[CaseInfo] {
        if let TypeKind::Cases(cases) = &self.types[id].kind { cases } else { &[] }
    }

    /// Why a type does not keep a promise, or nothing if it does.
    // @spec DATA-035, DATA-050
    pub fn broken(&self, of: &Type, promise: Promise) -> Option<String> {
        if promise == Promise::Ordered {
            return self.unordered(of);
        }
        self.broken_inside(of, promise, &mut Vec::new())
    }

    fn unordered(&self, of: &Type) -> Option<String> {
        let what = match of {
            Type::Num(num) if !num.is_float() => return None,
            Type::Text | Type::Wrong | Type::Never | Type::Open(_) => return None,
            Type::Generic(id) if self.generics[*id].promise >= Promise::Ordered => return None,
            Type::Made(id, _) => match &self.types[*id].kind {
                TypeKind::Named(base) => return self.unordered(base).map(|_| format!("{} is made from {}", self.a(of), self.a(base))),
                TypeKind::Record(_) if self.known.is_calendar(*id) => return None,
                TypeKind::Record(_) => "a record",
                TypeKind::Cases(_) => "a type with cases",
                TypeKind::Native => "not a number or a text",
            },
            Type::Num(_) => "a number whose values do not all have an order",
            _ => "not a number or a text",
        };
        Some(format!("{} is {what}", self.a(of)))
    }

    fn broken_inside(&self, of: &Type, promise: Promise, seen: &mut Vec<Type>) -> Option<String> {
        if seen.contains(of) {
            return None;
        }
        let known = &self.known;
        match of {
            Type::Num(num) if num.is_float() && promise == Promise::Equal => Some(format!("{} has none", self.a(of))),
            Type::Bool | Type::Num(_) | Type::Text | Type::Never | Type::Wrong | Type::Open(_) | Type::Error(_) => None,
            Type::AnyError => None,
            Type::Generic(id) if self.generics[*id].promise >= promise => None,
            Type::Generic(_) => Some(format!("{} may be anything", self.name(of))),
            Type::Nothing => Some("nothing is not a value".into()),
            Type::Function(_) => Some("a function is not data".into()),
            Type::Range(_) => Some("a range is not data".into()),
            Type::Lent(_) => Some("what is lent is not data".into()),
            Type::Made(id, _) if *id == self.known.view => Some("a View is not data".into()),
            // @spec IMP-024
            Type::Made(id, _) if self.is_held(*id) && promise == Promise::Sent => None,
            Type::Made(id, _) if self.is_held(*id) => Some(format!("{} stays in its library", self.a(of))),
            Type::Made(id, inside) => {
                seen.push(of.clone());
                let holder = |name: &str| if self.is_app(*id) { format!("the app's {name}") } else { format!("{}'s {name}", self.a(of)) };
                let part = |seen: &mut Vec<Type>, field: &Field| {
                    self.broken_inside(&field.of, promise, seen).map(|_| match &field.of {
                        Type::Function(_) => format!("{} is a function", holder(&field.name)),
                        other => format!("{} is {}", holder(&field.name), self.a(other)),
                    })
                };
                let found = match &self.types[*id].kind {
                    TypeKind::Record(_) | TypeKind::Native if [known.list, known.map, known.set, known.pool].contains(id) => {
                        inside.iter().find_map(|inner| self.broken_inside(inner, promise, seen))
                    }
                    TypeKind::Native if *id == known.bytes => None,
                    TypeKind::Native => Some(format!("{} is not data", self.a(of))),
                    TypeKind::Named(base) => self.broken_inside(base, promise, seen),
                    TypeKind::Record(fields) => self.fill_fields(*id, inside, fields).iter().find_map(|field| part(seen, field)),
                    TypeKind::Cases(cases) => cases
                        .iter()
                        .find_map(|case| self.fill_fields(*id, inside, &case.fields).iter().find_map(|field| part(seen, field))),
                };
                seen.pop();
                found
            }
        }
    }
}

pub fn a(what: &str) -> String {
    let an = what.starts_with(['A', 'E', 'I', 'O', 'a', 'e', 'i', 'o']) || what.starts_with("Un") || what.starts_with("Up");
    format!("{} {what}", if an { "an" } else { "a" })
}

/// Words as messages show them: braces and all, on one line.
pub fn reason(files: &Files, words: &tree::Words) -> String {
    words
        .parts
        .iter()
        .map(|part| match part {
            tree::Part::Plain(text) => text.replace('\n', " "),
            tree::Part::Insert(expr) => format!("{{{}}}", files.written(expr.span)),
        })
        .collect()
}

/// What some names in `< >` stand for.
#[derive(Default, Clone)]
pub struct Fill {
    pub types: HashMap<GenericId, Type>,
    pub fails: HashMap<GenericId, Fails>,
}

impl Fill {
    pub fn of(generics: &[GenericId], inside: &[Type]) -> Fill {
        Fill { types: generics.iter().copied().zip(inside.iter().cloned()).collect(), fails: HashMap::new() }
    }

    pub fn of_type(&self, of: &Type) -> Type {
        if self.types.is_empty() && self.fails.is_empty() {
            return of.clone();
        }
        match of {
            Type::Generic(id) => self.types.get(id).cloned().unwrap_or_else(|| of.clone()),
            Type::Made(id, inside) => Type::Made(*id, inside.iter().map(|inner| self.of_type(inner)).collect()),
            Type::Function(function) => Type::Function(
                FunctionType {
                    params: function.params.iter().map(|(name, of)| (name.clone(), self.of_type(of))).collect(),
                    result: self.of_type(&function.result),
                    fails: self.of_fails(&function.fails),
                }
                .into(),
            ),
            Type::Lent(inner) => Type::Lent(self.of_type(inner).into()),
            _ => of.clone(),
        }
    }

    pub fn of_fails(&self, fails: &Fails) -> Fails {
        let mut filled = Fails::new();
        for fail in fails {
            match fail {
                Fail::Generic(id) if self.fails.contains_key(id) => filled.extend(&self.fails[id]),
                other => {
                    filled.insert(*other);
                }
            }
        }
        filled
    }
}
