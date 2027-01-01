//! A checked program: every name found, every type known.

use crate::compiler::ast::source::Span;
use std::collections::BTreeSet;
use std::rc::Rc;

pub type TypeId = usize;
pub type ErrorId = usize;
pub type FunctionId = usize;
pub type ConstId = usize;
/// A name in `< >`, unique across the program.
pub type GenericId = usize;
/// A name made inside one function.
pub type LocalId = usize;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Num {
    Int,
    Int8,
    Int16,
    Int32,
    UInt8,
    UInt16,
    UInt32,
    UInt64,
    Decimal,
    Float,
    Float32,
}

impl Num {
    pub const ALL: [Num; 11] =
        [Num::Int, Num::Int8, Num::Int16, Num::Int32, Num::UInt8, Num::UInt16, Num::UInt32, Num::UInt64, Num::Decimal, Num::Float, Num::Float32];

    pub fn name(self) -> &'static str {
        match self {
            Num::Int => "Int",
            Num::Int8 => "Int8",
            Num::Int16 => "Int16",
            Num::Int32 => "Int32",
            Num::UInt8 => "UInt8",
            Num::UInt16 => "UInt16",
            Num::UInt32 => "UInt32",
            Num::UInt64 => "UInt64",
            Num::Decimal => "Decimal",
            Num::Float => "Float",
            Num::Float32 => "Float32",
        }
    }

    /// The smallest and largest values of a whole-number type.
    pub fn limits(self) -> Option<(i128, i128)> {
        Some(match self {
            Num::Int => (i64::MIN.into(), i64::MAX.into()),
            Num::Int8 => (i8::MIN.into(), i8::MAX.into()),
            Num::Int16 => (i16::MIN.into(), i16::MAX.into()),
            Num::Int32 => (i32::MIN.into(), i32::MAX.into()),
            Num::UInt8 => (0, u8::MAX.into()),
            Num::UInt16 => (0, u16::MAX.into()),
            Num::UInt32 => (0, u32::MAX.into()),
            Num::UInt64 => (0, u64::MAX.into()),
            _ => return None,
        })
    }

    pub fn is_whole(self) -> bool {
        self.limits().is_some()
    }

    pub fn is_float(self) -> bool {
        matches!(self, Num::Float | Num::Float32)
    }

    /// Whether sums on this give an `Int`.
    pub fn is_small(self) -> bool {
        self.is_whole() && !matches!(self, Num::Int | Num::UInt64)
    }

    /// Whether every value of this can become a value of the other by itself.
    // @spec TYPE-003
    pub fn widens_to(self, other: Num) -> bool {
        self == other || self.is_small() && other == Num::Int || self.is_whole() && other == Num::Decimal || self == Num::Float32 && other == Num::Float
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord, Default)]
pub enum Type {
    /// No value.
    #[default]
    Nothing,
    /// The code always leaves, so it fits anywhere.
    Never,
    /// Already reported as a problem, so it fits anywhere.
    Wrong,
    Bool,
    Num(Num),
    Text,
    /// A record, a type with cases, a named type, or one made in C.
    Made(TypeId, Vec<Type>),
    Function(Rc<FunctionType>),
    Generic(GenericId),
    /// Not worked out yet.
    Open(usize),
    /// One error's value.
    Error(ErrorId),
    AnyError,
    Range(Num),
    /// What a function is lent: a place that holds this.
    Lent(Box<Type>),
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct FunctionType {
    /// Each with its name, empty where the type gives none.
    pub params: Vec<(String, Type)>,
    pub result: Type,
    pub fails: Fails,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Fail {
    Known(ErrorId),
    /// The errors that a name in `< >` stands for.
    Generic(GenericId),
    Open(usize),
}

pub type Fails = BTreeSet<Fail>;

impl Type {
    pub const INT: Type = Type::Num(Num::Int);
    pub const DECIMAL: Type = Type::Num(Num::Decimal);

    /// Whether this is something that code can use.
    pub fn is_value(&self) -> bool {
        !matches!(self, Type::Nothing | Type::Never | Type::Wrong)
    }

    pub fn num(&self) -> Option<Num> {
        if let Type::Num(num) = self { Some(*num) } else { None }
    }
}

#[derive(Debug, Clone)]
pub struct Value {
    pub kind: Kind,
    pub of: Type,
    pub span: Span,
}

#[derive(Debug, Clone)]
pub enum Kind {
    /// A number as written, which `of` says how to hold.
    Number(String),
    Bool(bool),
    Text(Vec<TextPart>),
    Local(LocalId),
    Const(ConstId),
    /// A function given by its name.
    Named(FunctionId, Vec<Type>),
    List(Vec<Value>),
    Map(Vec<(Value, Value)>),
    /// `safe` when the values given are known not to make it fail.
    Call { function: FunctionId, generics: Vec<Type>, args: Vec<Value>, safe: bool },
    CallValue { function: Box<Value>, args: Vec<Value> },
    /// A record, one of its rules' errors if any may be broken.
    Record { fields: Vec<Value>, rules: Rules },
    Case { case: usize, fields: Vec<Value> },
    /// A named type's value from a plain one, and back.
    Wrap(Box<Value>, Rules),
    Unwrap(Box<Value>),
    Error { error: ErrorId, fields: Vec<Value> },
    Field(Box<Value>, usize),
    ErrorField(Box<Value>, usize),
    Message(Box<Value>),
    /// A name or a part of one, lent to the function that is called.
    Lend { name: LocalId, path: Vec<Step> },
    /// An item of a list, or the value of a key in a map.
    Item(Box<Value>, Box<Value>),
    Negative(Box<Value>),
    /// `safe` when a divisor is known not to be zero.
    Sum { op: char, left: Box<Value>, right: Box<Value>, safe: bool },
    Compare { op: &'static str, left: Box<Value>, right: Box<Value> },
    Not(Box<Value>),
    Both(Box<Value>, Box<Value>),
    Either(Box<Value>, Box<Value>),
    Is(Box<Value>, Box<Pattern>),
    Else(Box<Value>, Box<Value>),
    /// A number in another number type that holds it exactly.
    Widen(Box<Value>),
    /// A number made to fit: `UInt8(n)` when it can fail, or `.clamp()`.
    Narrow { value: Box<Value>, clamp: bool },
    Range { from: Box<Value>, end: Box<Value>, whole: bool },
    Copy { of: Box<Value>, fields: Vec<(usize, Value)>, rules: Rules },
    /// Passes every error in it up.
    Try(Box<Value>),
    Fail(Box<Value>),
    Bug(Vec<TextPart>),
    /// Ends the program with one of these codes, and says these words.
    Exit { code: Box<Value>, words: Option<Box<Value>>, codes: u128 },
    If { test: Box<Value>, then: Body, other: Option<Body> },
    Match(Box<Match>),
    Function(Rc<Closure>),
    With { opens: Vec<(LocalId, Value)>, body: Body },
    /// Each line's name, if it has one, and its work as a function value.
    Together(Vec<(Option<LocalId>, Value)>),
    Return(Option<Box<Value>>),
    Break,
    Continue,
    /// A value as a test would show it.
    Shown(Box<Value>),
    /// The loop that reads lines, runs what `read` makes of them, and prints what `show` gives.
    /// It may begin with a state of its own, and keep each new one with `save`.
    Run { terminal: Box<Value>, read: Box<Value>, show: Box<Value>, start: Option<Box<Value>>, save: Option<Box<Value>> },
    /// The whole program, started by a test with the access given for each that `main`
    /// asks for.
    Start(Vec<Option<Value>>),
    /// Data made up for a test, with the fields that are given.
    MadeUp(Vec<Option<Value>>),
    /// The state that an action leaves, given one before it.
    After { state: Box<Value>, action: Box<Value> },
    Wrong,
}

/// Which rules run when something is made.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Rules {
    None,
    /// The making can fail.
    Run,
    /// Every value is known while building, so they ran then.
    Known,
}

#[derive(Debug, Clone)]
pub enum TextPart {
    Plain(String),
    Insert(Value),
}

#[derive(Debug, Clone, Default)]
pub struct Body {
    pub lines: Vec<Line>,
}

#[derive(Debug, Clone)]
pub struct Line {
    pub span: Span,
    pub kind: LineKind,
}

#[derive(Debug, Clone)]
pub enum LineKind {
    /// Gives a name its value. No name drops the value.
    Set(Option<LocalId>, Value),
    /// Gives a part of a name a new value.
    Change { name: LocalId, path: Vec<Step>, value: Value },
    For { names: Vec<Option<LocalId>>, over: Value, body: Body },
    While { test: Value, body: Body },
    Value(Value),
    /// In a test: a `Bool` that must be true.
    Check(Value),
    /// In a test: these functions are done by others from here on.
    Swap(Vec<(FunctionId, Value)>),
    /// In a test: a step starts here, and what happens in it.
    Step(String),
}

#[derive(Debug, Clone)]
pub enum Step {
    /// A field, of a record of this type.
    Field(Type, usize),
    /// A position in a list or a key in a map, of this type.
    Item(Type, Value),
}

#[derive(Debug, Clone)]
pub struct Match {
    pub on: Value,
    pub branches: Vec<Branch>,
}

#[derive(Debug, Clone)]
pub struct Branch {
    pub span: Span,
    /// Whether the pattern is for an error.
    pub error: bool,
    pub pattern: Pattern,
    pub test: Option<Value>,
    pub body: Body,
}

#[derive(Debug, Clone)]
pub enum Pattern {
    Any,
    Name(LocalId),
    Number(String, Num),
    Bool(bool),
    /// Fixed parts and what is named between them, `None` for `_`.
    Text(Vec<TextPattern>),
    Range { from: String, end: String, whole: bool, of: Num },
    /// A case of the type matched, with patterns for some of its fields.
    Case { case: usize, fields: Vec<(usize, Pattern)> },
    Error { error: ErrorId, fields: Vec<(usize, Pattern)> },
    /// Any error that a name in `< >` stands for.
    Errors,
    List { items: Vec<Pattern>, rest: Option<Option<LocalId>> },
    Either(Vec<Pattern>),
    As(Box<Pattern>, LocalId),
}

#[derive(Debug, Clone)]
pub enum TextPattern {
    Plain(String),
    Name(Option<LocalId>),
}

#[derive(Debug, Clone)]
pub struct Local {
    pub name: String,
    pub of: Type,
    /// Whether whoever calls lent this, and gets back what it holds at the end.
    pub lent: bool,
}

/// A function made on the spot. Its names are apart from those around it.
#[derive(Debug, Clone)]
pub struct Closure {
    /// Names from around it, and what they are called inside.
    pub takes: Vec<(LocalId, LocalId)>,
    pub params: Vec<LocalId>,
    pub result: Type,
    pub locals: Vec<Local>,
    pub body: Body,
}

/// The code of a function, action, const, rule or test.
#[derive(Debug, Clone, Default)]
pub struct Code {
    pub params: Vec<LocalId>,
    pub locals: Vec<Local>,
    pub body: Body,
}

#[derive(Debug)]
pub struct Test {
    pub span: Span,
    pub file: usize,
    /// The file and name of the rule or choice it proves.
    pub proves: Option<(usize, String)>,
    /// Why it does not run, if it does not.
    pub skipped: Option<String>,
    pub kind: TestKind,
    pub code: Code,
    /// The functions it calls.
    pub calls: Vec<FunctionId>,
    /// The words of the steps in it, in order.
    pub steps: Vec<String>,
}

/// What a test asks. A `Bool` it asks for is the last line of its code.
#[derive(Debug)]
pub enum TestKind {
    Holds,
    /// The last line gives back this error, with these values if any are given.
    Fails { error: ErrorId, fields: Option<Vec<Value>> },
    /// The last line ends the program with this code.
    Exits { code: i64 },
    /// The code's one parameter is the app's state after these actions.
    After { actions: Vec<Value>, written: Span },
    Typing { lines: Value, answers: Value },
    Doing { steps: Value, lines: Value },
    /// Lines that an agent sends, how the test writes each, and the words of each answer.
    Asking { calls: Value, written: Value, answers: Value },
    /// The names to try values for, with a range or list to take them from.
    ForAny(Vec<(LocalId, Option<Value>)>),
    /// How long the code takes, which gives a value of this type.
    Speed { words: String, gives: Type },
}

impl Value {
    pub fn new(kind: Kind, of: Type, span: Span) -> Value {
        Value { kind, of, span }
    }

    pub fn wrong(span: Span) -> Value {
        Value { kind: Kind::Wrong, of: Type::Wrong, span }
    }
}

/// Something that a value is worked out from.
pub enum Part<'v> {
    Value(&'v mut Value),
    Body(&'v mut Body),
}

impl Kind {
    /// Visits what this is worked out from, in the order it is written. A function
    /// value's body is not a part, since it does not run here.
    pub fn each_mut(&mut self, visit: &mut dyn FnMut(Part)) {
        use Part::{Body, Value};
        match self {
            Kind::Number(_) | Kind::Bool(_) | Kind::Local(_) | Kind::Const(_) | Kind::Named(..) | Kind::Function(_) | Kind::Break | Kind::Continue | Kind::Wrong => {}
            Kind::Text(parts) | Kind::Bug(parts) => {
                for part in parts {
                    if let TextPart::Insert(value) = part {
                        visit(Value(value));
                    }
                }
            }
            Kind::Exit { code, words, .. } => {
                visit(Value(code));
                if let Some(words) = words {
                    visit(Value(words));
                }
            }
            Kind::List(values) | Kind::Call { args: values, .. } | Kind::Record { fields: values, .. } | Kind::Case { fields: values, .. } | Kind::Error { fields: values, .. } => {
                values.iter_mut().for_each(|value| visit(Value(value)));
            }
            Kind::Map(pairs) => {
                for (key, value) in pairs {
                    visit(Value(key));
                    visit(Value(value));
                }
            }
            Kind::CallValue { function, args } => {
                visit(Value(function));
                args.iter_mut().for_each(|value| visit(Value(value)));
            }
            Kind::Wrap(value, _)
            | Kind::Unwrap(value)
            | Kind::Field(value, _)
            | Kind::ErrorField(value, _)
            | Kind::Message(value)
            | Kind::Negative(value)
            | Kind::Not(value)
            | Kind::Shown(value)
            | Kind::Is(value, _)
            | Kind::Widen(value)
            | Kind::Narrow { value, .. }
            | Kind::Try(value)
            | Kind::Fail(value) => visit(Value(value)),
            Kind::Item(a, b) | Kind::Both(a, b) | Kind::Either(a, b) | Kind::Else(a, b) | Kind::After { state: a, action: b } => {
                visit(Value(a));
                visit(Value(b));
            }
            Kind::Sum { left: a, right: b, .. } | Kind::Compare { left: a, right: b, .. } | Kind::Range { from: a, end: b, .. } => {
                visit(Value(a));
                visit(Value(b));
            }
            Kind::Lend { path, .. } => {
                for step in path {
                    if let Step::Item(_, key) = step {
                        visit(Value(key));
                    }
                }
            }
            Kind::Copy { of, fields, .. } => {
                visit(Value(of));
                fields.iter_mut().for_each(|(_, value)| visit(Value(value)));
            }
            Kind::If { test, then, other } => {
                visit(Value(test));
                visit(Body(then));
                other.iter_mut().for_each(|other| visit(Body(other)));
            }
            Kind::Match(found) => {
                visit(Value(&mut found.on));
                for branch in &mut found.branches {
                    branch.test.iter_mut().for_each(|test| visit(Value(test)));
                    visit(Body(&mut branch.body));
                }
            }
            Kind::With { opens, body } => {
                opens.iter_mut().for_each(|(_, value)| visit(Value(value)));
                visit(Body(body));
            }
            Kind::Together(lines) => lines.iter_mut().for_each(|(_, work)| visit(Value(work))),
            Kind::Return(value) => value.iter_mut().for_each(|value| visit(Value(value))),
            Kind::Start(given) | Kind::MadeUp(given) => given.iter_mut().flatten().for_each(|value| visit(Value(value))),
            Kind::Run { terminal, read, show, start, save } => [terminal, read, show].into_iter().chain(start).chain(save).for_each(|value| visit(Value(value))),
        }
    }
}
