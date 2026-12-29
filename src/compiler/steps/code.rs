//! The code of one function, as a tree that knows neither C nor LLVM: values, places,
//! calls, and the lines around them. Every output writes it in a form of its own.

use std::collections::HashSet;

/// What a value looks like to the machine.
#[derive(Clone, Debug, PartialEq)]
pub enum Of {
    /// One of the program's types, by its name.
    Type(String),
    /// What stands in memory behind an address, by its name: a case, an error, a function value.
    Whole(String),
    /// A type that the runtime has, by the name it has there.
    Native(&'static str),
    Bool,
    /// A letter, or any other byte.
    Byte,
    /// A whole number of 32 bits.
    Small,
    /// One that is never below 0.
    Count,
    /// A whole number of 64 bits.
    Int,
    /// One that is never below 0.
    UInt,
    /// A whole number of 128 bits.
    Wide,
    Float,
    /// The address of one of these.
    At(Box<Of>),
    /// The address of one that nothing changes.
    Fixed(Box<Of>),
    /// So many of these in a row.
    Row(Box<Of>, usize),
    /// Any function's address.
    Function,
    /// The address of anything.
    Any,
}

impl Of {
    pub fn at(self) -> Of {
        Of::At(self.into())
    }
}

/// One of the program's types, by its name.
pub fn of(name: impl Into<String>) -> Of {
    Of::Type(name.into())
}

/// The address of something that has a name in memory.
pub fn whole(name: impl Into<String>) -> Of {
    Of::Whole(name.into()).at()
}

pub fn native(name: &'static str) -> Of {
    Of::Native(name).at()
}

/// What is done with two numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum By {
    Add,
    Subtract,
    Multiply,
    Divide,
    Same,
    Differs,
    Less,
    AtMost,
    More,
    AtLeast,
    /// The second is looked at only if the first does not settle it.
    And,
    Or,
    /// Bit by bit.
    Mix,
    Left,
    Right,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Code {
    /// Something in the function, the program or the runtime, by its name.
    Name(String),
    /// A variable of a function's steps.
    Var(usize),
    /// What a step uses, by its place among that, and where its value goes. `filled` puts
    /// variables in place of both.
    Arg(usize),
    To,
    Bool(bool),
    /// A whole number, and what it is where that is not plain from its use.
    Number(i128, Option<Of>),
    /// A number with a point, as it is written.
    Float { digits: String, single: bool },
    Decimal { digits: u128, power: i32, minus: bool },
    /// The address of letters that are part of the program.
    Letters(Vec<u8>),
    /// The address of a place in the source, by its number.
    Site(usize),
    /// No address.
    None,
    /// A value of a type with every part empty.
    Empty(Of),
    /// A value of a type, from its parts in order.
    Made(Of, Vec<Code>),
    /// A part of a value.
    Part(Box<Code>, String),
    /// A part of what an address leads to.
    Through(Box<Code>, String),
    Item(Box<Code>, Box<Code>),
    /// What an address leads to.
    There(Box<Code>),
    /// The address of a place.
    Place(Box<Code>),
    /// The same address, number or bits as another type.
    As(Of, Box<Code>),
    Call(String, Vec<Code>),
    /// A call of a function by its address, with what it gives and takes.
    CallAt { at: Box<Code>, gives: Option<Of>, takes: Vec<Of>, given: Vec<Code> },
    Sum(By, Box<Code>, Box<Code>),
    Not(Box<Code>),
    Minus(Box<Code>),
    /// One of two values.
    Choice(Box<Code>, Box<Code>, Box<Code>),
    /// A place's number, which is one more afterwards.
    Next(Box<Code>),
    /// Puts a value in a place, and is that value.
    Into(Box<Code>, Box<Code>),
    /// How many bytes one of these takes.
    Size(Of),
    /// How many bytes stand before a part of what has a name in memory.
    Before(String, &'static str),
    /// What another thread may be changing.
    Shared(Box<Code>),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    /// A new variable, which starts empty of any meaning without a value.
    Let { name: Code, of: Of, value: Option<Code> },
    /// Texts in rows that never change.
    Table { name: String, rows: Vec<Vec<String>> },
    /// Numbers that never change.
    Numbers { name: String, all: Vec<i64> },
    Set(Code, Code),
    Do(Code),
    If(Code, Vec<Line>, Vec<Line>),
    /// Each arm leaves the whole when it ends.
    Switch { on: Code, arms: Vec<(usize, Vec<Line>)>, other: Option<Vec<Line>> },
    /// Counts a new variable from a number for as long as something holds.
    Count { name: String, from: Code, during: Code, body: Vec<Line> },
    While(Code, Vec<Line>),
    /// Starts the next turn of the innermost `Count` or `While`.
    Again,
    /// Lines whose variables are their own.
    Scope(Vec<Line>),
    Mark(String),
    Go(String),
    Return(Option<Code>),
    /// Nothing comes here.
    Never,
    /// A turn of a loop, or a call: a task may be stopped here.
    Turn,
    /// Notes that a test came here: which row of marks, and its place there.
    Seen(String, usize),
    /// Another task may go first here in a test.
    Chance { site: Code, words: String },
    /// Fills a place with nothing.
    Clear(Code),
    /// Has a value made that nothing else uses.
    Used(Code),
    /// The next lines come from here in the program's files.
    From(Place),
    /// Nothing uses a variable from here on, and its value may be gone.
    Gone(usize),
}

/// A line of one of the program's files.
#[derive(Clone, Copy, PartialEq)]
pub struct Place {
    pub file: usize,
    pub line: usize,
}

/// Tells no line, so that steps which only moved are the same steps.
impl std::fmt::Debug for Place {
    fn fmt(&self, to: &mut std::fmt::Formatter) -> std::fmt::Result {
        to.write_str("Place")
    }
}

/// What a person who wrote a function knows it by, for a debugger.
#[derive(Clone, Debug, PartialEq)]
pub struct Origin {
    pub name: String,
    pub place: Place,
    pub values: Vec<NamedValue>,
}

/// A value with a name in the source.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedValue {
    pub var: usize,
    pub name: String,
    /// The program's name for its type.
    pub of: String,
    /// Whether the function takes it.
    pub given: bool,
}

/// A function: what it gives, what it takes, and its lines.
#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    pub gives: Option<Of>,
    pub takes: Vec<(Of, String)>,
    pub body: Vec<Line>,
    /// Whether it is small enough to be put where it is called.
    pub small: bool,
    /// Where it comes from, if a person wrote it.
    pub origin: Option<Origin>,
}

impl Function {
    pub fn new(gives: Option<Of>, takes: Vec<(Of, String)>, body: Vec<Line>) -> Function {
        Function { gives, takes, body, small: false, origin: None }
    }
}

/// What a value in memory starts with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Base {
    Nothing,
    Error,
    Closure,
}

/// Something of the program with a name of its own.
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Function(Function),
    /// A function between the program and a C library, which both know by this name. Where it
    /// is not `here`, the library has it, and it has no lines.
    Outside { does: Function, here: bool },
    /// What a value in memory holds.
    Whole { base: Base, fields: Vec<(Of, String)> },
    /// Bytes that are part of the program, as a text.
    Text(Vec<u8>),
    /// A place for one value, which is empty at first.
    Cell(Of),
    /// A const: its place, and the function that works it out.
    Const { of: Of, by: String },
    /// A row of marks for the places that tests come to.
    Marks(usize),
    /// A function value that holds nothing, by the function it runs.
    Closure(String),
    /// What there is to know about an error: its name, and its functions.
    ErrorKind { name: String, words: String, show: String, share: String },
    /// The one value of an error that holds nothing, by its kind.
    Error { whole: String, kind: String },
    /// A value of a type that the runtime has, which never changes, from its parts in order.
    Fixed(&'static str, Vec<Code>),
    /// Such values in a row, each from its parts.
    Rows(&'static str, Vec<Vec<Code>>),
    /// Small numbers that never change.
    Bytes(Vec<u8>),
    Flag(bool),
    /// A place that starts with this value.
    Known(Of, Code),
    /// A value in memory that was worked out while building, from what it starts with on.
    Standing(Vec<(Of, Code)>),
}

// ---- Writing code ----

impl From<&str> for Code {
    fn from(name: &str) -> Code {
        Code::Name(name.into())
    }
}

impl From<String> for Code {
    fn from(name: String) -> Code {
        Code::Name(name)
    }
}

impl From<&String> for Code {
    fn from(name: &String) -> Code {
        Code::Name(name.clone())
    }
}

impl From<&Code> for Code {
    fn from(code: &Code) -> Code {
        code.clone()
    }
}

impl From<bool> for Code {
    fn from(it: bool) -> Code {
        Code::Bool(it)
    }
}

impl From<i32> for Code {
    fn from(number: i32) -> Code {
        Code::Number(number.into(), None)
    }
}

impl From<char> for Code {
    fn from(letter: char) -> Code {
        Code::Number(letter as i128, None)
    }
}

impl From<i64> for Code {
    fn from(number: i64) -> Code {
        Code::Number(number.into(), None)
    }
}

impl From<usize> for Code {
    fn from(number: usize) -> Code {
        Code::Number(number as i128, None)
    }
}

/// A call of a function by its name.
macro_rules! call {
    ($name:expr $(, $given:expr)* $(,)?) => {
        $crate::compiler::steps::code::Code::Call(($name).to_string(), vec![$($crate::compiler::steps::code::Code::from($given)),*])
    };
}
pub(crate) use call;

pub fn name(name: impl Into<String>) -> Code {
    Code::Name(name.into())
}

pub fn letters(text: impl AsRef<[u8]>) -> Code {
    Code::Letters(text.as_ref().to_vec())
}

pub fn made(of: Of, parts: Vec<Code>) -> Code {
    Code::Made(of, parts)
}

impl Code {
    pub fn part(self, name: impl Into<String>) -> Code {
        Code::Part(self.into(), name.into())
    }

    pub fn through(self, name: impl Into<String>) -> Code {
        Code::Through(self.into(), name.into())
    }

    /// A part of a value, which stands behind an address or not.
    pub fn field(self, plain: bool, name: impl Into<String>) -> Code {
        if plain { self.part(name) } else { self.through(name) }
    }

    /// Which case a value is.
    pub fn tag(self, plain: bool) -> Code {
        if plain { self } else { self.through("tag") }
    }

    pub fn item(self, at: impl Into<Code>) -> Code {
        Code::Item(self.into(), Box::new(at.into()))
    }

    pub fn there(self) -> Code {
        Code::There(self.into())
    }

    pub fn place(self) -> Code {
        Code::Place(self.into())
    }

    pub fn cast(self, of: Of) -> Code {
        Code::As(of, self.into())
    }

    pub fn by(self, by: By, other: impl Into<Code>) -> Code {
        Code::Sum(by, self.into(), Box::new(other.into()))
    }

    pub fn is(self, other: impl Into<Code>) -> Code {
        self.by(By::Same, other)
    }

    pub fn less(self, other: impl Into<Code>) -> Code {
        self.by(By::Less, other)
    }

    pub fn more(self, other: impl Into<Code>) -> Code {
        self.by(By::More, other)
    }

    pub fn and(self, other: impl Into<Code>) -> Code {
        self.by(By::And, other)
    }

    pub fn or(self, other: impl Into<Code>) -> Code {
        self.by(By::Or, other)
    }

    pub fn plus(self, other: impl Into<Code>) -> Code {
        self.by(By::Add, other)
    }

    pub fn minus(self, other: impl Into<Code>) -> Code {
        self.by(By::Subtract, other)
    }

    pub fn not(self) -> Code {
        Code::Not(self.into())
    }

    pub fn choose(self, yes: impl Into<Code>, no: impl Into<Code>) -> Code {
        Code::Choice(self.into(), Box::new(yes.into()), Box::new(no.into()))
    }

    pub fn next(self) -> Code {
        Code::Next(self.into())
    }

    /// Puts this in a place, and is what was put there.
    pub fn into_place(self, place: impl Into<Code>) -> Code {
        Code::Into(Box::new(place.into()), self.into())
    }

    /// Changes every part of this, the inner ones first.
    fn each_mut(&mut self, change: &mut impl FnMut(&mut Code)) {
        match self {
            Code::Part(on, _) | Code::Through(on, _) | Code::There(on) | Code::Place(on) | Code::As(_, on) | Code::Not(on) | Code::Minus(on) | Code::Next(on) | Code::Shared(on) => on.each_mut(change),
            Code::Made(_, parts) | Code::Call(_, parts) => parts.iter_mut().for_each(|part| part.each_mut(change)),
            Code::CallAt { at, given, .. } => {
                at.each_mut(change);
                given.iter_mut().for_each(|part| part.each_mut(change));
            }
            Code::Item(a, b) | Code::Sum(_, a, b) | Code::Into(a, b) => {
                a.each_mut(change);
                b.each_mut(change);
            }
            Code::Choice(a, b, c) => [a, b, c].into_iter().for_each(|part| part.each_mut(change)),
            Code::Name(_) | Code::Var(_) | Code::Arg(_) | Code::To | Code::Bool(_) | Code::Number(..) | Code::Float { .. } | Code::Decimal { .. } | Code::Letters(_) | Code::Site(_) | Code::None | Code::Empty(_) | Code::Size(_) | Code::Before(..) => {}
        }
        change(self);
    }

    /// Has the one value that this uses at another place among those of a step.
    pub fn using(mut self, at: usize) -> Code {
        self.each_mut(&mut |code| {
            if *code == Code::Arg(0) {
                *code = Code::Arg(at);
            }
        });
        self
    }

    /// Puts variables in place of what a step uses and gives.
    pub fn filled(mut self, args: &[usize], to: Option<usize>) -> Code {
        self.each_mut(&mut |code| fill(code, args, to));
        self
    }
}

fn fill(code: &mut Code, args: &[usize], to: Option<usize>) {
    match (&code, to) {
        (Code::Arg(at), _) => *code = Code::Var(args[*at]),
        (Code::To, Some(to)) => *code = Code::Var(to),
        _ => {}
    }
}

/// Changes every value in some lines.
fn each_in(lines: &mut [Line], change: &mut impl FnMut(&mut Code)) {
    for line in lines {
        match line {
            Line::Let { name, value, .. } => {
                name.each_mut(change);
                value.iter_mut().for_each(|value| value.each_mut(change));
            }
            Line::Set(to, value) => {
                to.each_mut(change);
                value.each_mut(change);
            }
            Line::Do(code) | Line::Return(Some(code)) | Line::Clear(code) | Line::Used(code) => code.each_mut(change),
            Line::If(test, then, other) => {
                test.each_mut(change);
                each_in(then, change);
                each_in(other, change);
            }
            Line::Switch { on, arms, other } => {
                on.each_mut(change);
                arms.iter_mut().for_each(|(_, arm)| each_in(arm, change));
                other.iter_mut().for_each(|other| each_in(other, change));
            }
            Line::Count { from, during, body, .. } => {
                from.each_mut(change);
                during.each_mut(change);
                each_in(body, change);
            }
            Line::While(test, body) => {
                test.each_mut(change);
                each_in(body, change);
            }
            Line::Scope(body) => each_in(body, change),
            Line::Table { .. } | Line::Numbers { .. } | Line::Again | Line::Mark(_) | Line::Go(_) | Line::Return(None) | Line::Never | Line::Turn | Line::From(_) | Line::Gone(_) | Line::Seen(..) | Line::Chance { .. } => {}
        }
    }
}

/// Puts variables in place of what a step uses and gives.
pub fn filled(mut lines: Vec<Line>, args: &[usize], to: Option<usize>) -> Vec<Line> {
    each_in(&mut lines, &mut |code| fill(code, args, to));
    lines
}

/// The variables that some lines use.
pub fn vars(lines: &mut [Line]) -> HashSet<usize> {
    let mut found = HashSet::new();
    each_in(lines, &mut |code| {
        if let Code::Var(var) = code {
            found.insert(*var);
        }
    });
    found
}

/// Whether some lines go to a mark.
pub fn goes_to(lines: &[Line], mark: &str) -> bool {
    lines.iter().any(|line| match line {
        Line::Go(to) => to == mark,
        Line::If(_, then, other) => goes_to(then, mark) || goes_to(other, mark),
        Line::Switch { arms, other, .. } => arms.iter().any(|(_, arm)| goes_to(arm, mark)) || other.as_ref().is_some_and(|other| goes_to(other, mark)),
        Line::Count { body, .. } | Line::While(_, body) | Line::Scope(body) => goes_to(body, mark),
        _ => false,
    })
}

pub fn set(to: impl Into<Code>, value: impl Into<Code>) -> Line {
    Line::Set(to.into(), value.into())
}

pub fn let_(name: impl Into<Code>, of: Of, value: impl Into<Code>) -> Line {
    Line::Let { name: name.into(), of, value: Some(value.into()) }
}

/// A variable that gets its value later.
pub fn later(name: impl Into<Code>, of: Of) -> Line {
    Line::Let { name: name.into(), of, value: None }
}

/// A variable with every part empty.
pub fn empty(name: impl Into<Code>, of: Of) -> Line {
    Line::Let { name: name.into(), of: of.clone(), value: Some(Code::Empty(of)) }
}

pub fn give(value: impl Into<Code>) -> Line {
    Line::Return(Some(value.into()))
}

pub fn when(test: impl Into<Code>, then: Vec<Line>) -> Line {
    Line::If(test.into(), then, vec![])
}

/// Goes through the numbers from 0 to one below `end`.
pub fn count(name: &str, end: impl Into<Code>, body: Vec<Line>) -> Line {
    Line::Count { name: name.into(), from: Code::from(0), during: Code::from(name).less(end), body }
}

/// Puts a line before each place where some lines give back a value that `which` picks.
pub fn before_returns(lines: Vec<Line>, line: &Line, which: &impl Fn(&Code) -> bool) -> Vec<Line> {
    let inside = |lines| before_returns(lines, line, which);
    lines
        .into_iter()
        .flat_map(|one| match one {
            Line::Return(Some(code)) if which(&code) => vec![line.clone(), Line::Return(Some(code))],
            Line::If(test, then, other) => vec![Line::If(test, inside(then), inside(other))],
            Line::Switch { on, arms, other } => vec![Line::Switch { on, arms: arms.into_iter().map(|(at, arm)| (at, inside(arm))).collect(), other: other.map(inside) }],
            Line::Count { name, from, during, body } => vec![Line::Count { name, from, during, body: inside(body) }],
            Line::While(test, body) => vec![Line::While(test, inside(body))],
            Line::Scope(body) => vec![Line::Scope(inside(body))],
            other => vec![other],
        })
        .collect()
}
