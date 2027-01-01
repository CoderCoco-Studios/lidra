//! What a Lidra file says, as a tree.

use crate::compiler::ast::source::Span;

/// Where access comes from, and the call that ends the program.
pub const SYSTEM: &str = "system";

#[derive(Clone, Debug, PartialEq)]
pub struct Name {
    pub text: String,
    pub span: Span,
}

#[derive(Default, Debug, Clone)]
pub struct File {
    pub module: Option<Module>,
    /// For a file that is read only because a module of the program is `in` it: its first line.
    pub around: Option<Module>,
    pub imports: Vec<Import>,
    pub items: Vec<Item>,
    pub reasons: Vec<Reasons>,
    /// For the typings of a library in another language: the library.
    pub library: Option<Library>,
    /// For the functions of a library as one file imports them, with names of its own
    /// for some errors: what these are for.
    pub renamed: Option<Renamed>,
    /// For a library: the types that belong to another package, with its name, and what
    /// stands aside while that package or another library here has them.
    pub foreign: Vec<(String, String)>,
    pub aside: Vec<Item>,
    /// For a library: the ways to call its functions that the program does not use yet.
    pub forms: Vec<Form>,
    /// For a tests file: the name of the module or app whose tests these are, and the
    /// number of its file.
    pub tests_of: Option<Name>,
    pub home: Option<usize>,
    /// The Lidra package it is in, by its place among them, or 0 for the program itself.
    pub package: usize,
}

/// Another way to call a function of a library.
#[derive(Debug, Clone)]
pub struct Form {
    /// The function's type and its name.
    pub of: (String, String),
    /// A name that this form can have, and its line in the typings with that name.
    pub name: String,
    pub line: String,
    /// The file for that line.
    pub file: String,
    /// The names of its inputs, and how many of them a call must give.
    pub inputs: Vec<String>,
    pub needed: usize,
}

#[derive(Debug, Clone)]
pub struct Renamed {
    /// The file with the library's typings, and the one that imports it.
    pub typings: usize,
    pub importer: usize,
    pub errors: Vec<Name>,
}

/// A library in another language.
#[derive(Clone, PartialEq, Debug)]
pub struct Library {
    pub language: String,
    pub name: String,
}

/// A rule or a choice.
#[derive(Debug, Clone)]
pub struct Promise {
    pub kind: &'static str,
    pub name: Name,
    pub why: Words,
}

/// The reasons that stand on one thing: a function, a type or a value.
#[derive(Debug, Clone)]
pub struct Reasons {
    /// The word it starts with, such as `fn`.
    pub word: &'static str,
    pub name: Name,
    /// The name of the function that it is inside of.
    pub within: Option<Span>,
    pub goal: Option<Words>,
    pub promises: Vec<Promise>,
}

impl Module {
    pub fn word(&self) -> &'static str {
        if self.app { "app" } else { "module" }
    }
}

impl File {
    /// The reasons that stand on what has its name here.
    pub fn reasons_on(&self, name: &Name) -> Option<&Reasons> {
        self.reasons.iter().find(|reasons| reasons.name.span == name.span)
    }

    /// The file's `module` or `app` line, also where the file is not one of the program's.
    pub fn head(&self) -> Option<&Module> {
        self.module.as_ref().or(self.around.as_ref())
    }

    /// Whether the file holds only its first line and the reasons under it.
    pub fn is_bare(&self) -> bool {
        self.module.as_ref().is_some_and(|module| !module.app) && self.imports.is_empty() && self.items.is_empty()
    }

    /// Every rule and choice of the file: those of the file itself, then those that stand on something.
    pub fn promises(&self) -> impl Iterator<Item = &Promise> {
        self.head()
            .into_iter()
            .flat_map(|module| &module.promises)
            .chain(self.reasons.iter().flat_map(|reasons| &reasons.promises))
    }
}

/// The `module` or `app` line, with what stands under it.
#[derive(Debug, Clone)]
pub struct Module {
    pub span: Span,
    pub app: bool,
    pub name: Name,
    /// The module that follows `in`.
    pub above: Option<Name>,
    /// Its goal, which only one that is `in` another can lack.
    pub why: Option<Words>,
    pub promises: Vec<Promise>,
    /// What follows `on`: the layers an app runs on.
    pub layers: Vec<Name>,
    pub states: Vec<State>,
}

#[derive(Debug, Clone)]
pub struct State {
    pub name: Name,
    pub kind: TypeRef,
    pub start: Expr,
}

#[derive(Debug, Clone)]
pub struct Import {
    pub span: Span,
    pub names: Vec<(Name, Option<Name>)>,
    pub from: From,
}

#[derive(Debug, Clone)]
pub enum From {
    Module(Name),
    /// The tests file of a module or app.
    Tests(Name),
    /// A file packed into the program.
    Packed(Words),
    /// A library in another language.
    Library { library: Library, language: Span, named: Span, says: Vec<Says> },
    /// A package written in Lidra, one of its modules if not its first. Its
    /// file is known once that is read.
    Package { name: String, module: Option<String>, language: Span, named: Span, says: Vec<Says>, file: Option<usize> },
}

/// A line under an import of a library or package.
#[derive(Debug, Clone)]
pub struct Says {
    pub span: Span,
    pub kind: SaysKind,
}

#[derive(Debug, Clone)]
pub enum SaysKind {
    /// What the library may reach, by the names of the kinds of access.
    Access(Vec<Name>),
    AccessNone,
    AccessEverything(Words),
    Unsafe(Words),
    /// A device that the views of a Lidra package may use.
    Device(Device),
    /// The library may do several calls at once.
    Together,
    /// One of its errors, and the program's for it.
    Error { theirs: String, ours: Name },
    Rule(Promise),
    /// Tests may call the library itself, for this reason.
    TestReal(Words),
}

impl SaysKind {
    /// Where the line stands among the others.
    // @spec IMP-009
    pub fn place(&self) -> usize {
        match self {
            SaysKind::Error { .. } => 1,
            SaysKind::Rule(_) => 2,
            SaysKind::TestReal(_) => 3,
            _ => 0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Item {
    pub span: Span,
    /// Whether a blank line stands before it.
    pub apart: bool,
    pub export: Option<Span>,
    pub kind: ItemKind,
}

#[derive(Debug, Clone)]
pub enum ItemKind {
    Function(Function),
    Type(TypeDef),
    Error(ErrorDef),
    Const(Const),
    Test(Test),
    Mock(Mock),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    Function,
    Action,
    View,
}

/// An exit code after `exits`, or a range of them.
// @spec ACCESS-008
#[derive(Debug, Clone)]
pub struct Exits {
    pub span: Span,
    pub first: i64,
    pub last: i64,
}

#[derive(Debug, Clone)]
pub struct Function {
    pub role: Role,
    /// Whether only tests can call it.
    pub test: bool,
    pub recursive: Option<Span>,
    /// In Lidra's own library: the type this is called on, and whether it is
    /// used without parentheses.
    pub on: Option<(TypeRef, bool)>,
    /// In Lidra's own library: the type whose name comes before a dot where this is
    /// called, as in `Bytes.from_hex(text)`, and whether it is used without
    /// parentheses.
    pub of: Option<(String, bool)>,
    pub name: Name,
    pub generics: Vec<Generic>,
    pub params: Vec<Param>,
    pub result: Option<TypeRef>,
    pub fails: Vec<Name>,
    /// The codes it can end the program with.
    pub exits: Vec<Exits>,
    pub keeps: Vec<Name>,
    pub ends: Option<Words>,
    /// Why no test runs it, if none can.
    pub untested: Option<Words>,
    pub states: Vec<State>,
    pub actions: Vec<Function>,
    pub body: Block,
    /// In Lidra's own library: the C function that does this, and how.
    pub native: Option<String>,
    /// For an `import view`: the file that draws it.
    pub brought: Option<Brought>,
}

/// What follows `from` in an `import view`.
#[derive(Debug, Clone)]
pub struct Brought {
    /// The whole import.
    pub span: Span,
    pub file: Words,
    pub devices: Vec<Device>,
    /// The file with all that it imports, once that is made.
    pub made: Option<std::path::PathBuf>,
}

/// A device that a view may ask for, by the browser's name for it, and why.
#[derive(Debug, Clone)]
pub struct Device {
    pub name: Words,
    pub why: Words,
}

#[derive(Debug, Clone)]
pub struct Generic {
    pub name: Name,
    /// What it promises, and the parts it has.
    pub promises: Vec<Name>,
}

#[derive(Debug, Clone)]
pub struct Param {
    /// Whether a call lends it a place, which the function may give a new value.
    pub shared: bool,
    pub name: Name,
    pub kind: Option<TypeRef>,
    /// The value to use when none is given.
    pub start: Option<Expr>,
    /// The only texts it takes, where an input of a library takes just a few.
    pub choices: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct TypeRef {
    pub span: Span,
    pub kind: TypeRefKind,
}

#[derive(Debug, Clone)]
pub enum TypeRefKind {
    Named { name: String, inside: Vec<TypeRef> },
    Function(FunctionRef),
    /// What a function in a type is lent.
    Shared(Box<TypeRef>),
}

#[derive(Debug, Clone)]
pub struct FunctionRef {
    pub params: Vec<(Option<Name>, TypeRef)>,
    pub result: Option<Box<TypeRef>>,
    pub fails: Vec<Name>,
}

#[derive(Debug, Clone)]
pub struct TypeDef {
    pub name: Name,
    pub generics: Vec<Generic>,
    pub keeps: Vec<Name>,
    pub kind: TypeDefKind,
    /// The records it includes, each with how many of its own fields stand before it.
    pub includes: Vec<(usize, Name)>,
    pub rules: Vec<Rule>,
}

#[derive(Debug, Clone)]
pub enum TypeDefKind {
    Record(Vec<Param>),
    Cases(Vec<Case>),
    Named { base: TypeRef, why: Option<Words> },
    /// In Lidra's own library: a type made in C.
    Native,
}

#[derive(Debug, Clone)]
pub struct Case {
    pub name: Name,
    pub fields: Vec<Param>,
}

#[derive(Debug, Clone)]
pub struct Rule {
    pub name: Name,
    pub why: Words,
    pub body: Block,
}

#[derive(Debug, Clone)]
pub struct ErrorDef {
    pub name: Name,
    pub fields: Vec<Param>,
    pub words: Words,
}

#[derive(Debug, Clone)]
pub struct Const {
    pub name: Name,
    pub kind: Option<TypeRef>,
    pub value: Expr,
}

/// A mock of something outside the program, for tests.
#[derive(Debug, Clone)]
pub struct Mock {
    pub name: Name,
    pub of: Mocks,
    pub states: Vec<State>,
    pub actions: Vec<MockAction>,
}

/// What a mock stands in for.
#[derive(Debug, Clone)]
pub enum Mocks {
    /// A service at an address, and the recording it is like.
    Service { at: Words, like: Option<Words> },
    Library { library: Library, span: Span },
}

#[derive(Debug, Clone)]
pub struct MockAction {
    /// The library's type whose function this is.
    pub owner: Option<Name>,
    pub function: Function,
}

#[derive(Debug, Clone)]
pub struct Test {
    pub proves: Option<Name>,
    /// Why it does not run, if it does not.
    pub skipped: Option<Words>,
    pub claim: Claim,
}

#[derive(Debug, Clone)]
pub enum Claim {
    Holds(Expr),
    Fails { call: Expr, error: Expr },
    /// The call ends the program with this code.
    Exits { call: Expr, code: Exits },
    After { actions: Vec<Expr>, span: Span, holds: Expr },
    Typing { lines: Expr, answers: Expr },
    Doing { steps: Expr, lines: Expr },
    Asking { calls: Vec<Expr>, answers: Expr },
    Block(Block),
    ForAny { names: Vec<Any>, body: Block },
    /// Not a claim but a question: how long this takes.
    Speed { words: Words, body: Block },
}

#[derive(Debug, Clone)]
pub struct Any {
    pub name: Name,
    pub kind: Option<TypeRef>,
    pub from: Option<Expr>,
}

#[derive(Debug, Clone)]
pub struct Block {
    pub span: Span,
    pub lines: Vec<Line>,
}

#[derive(Debug, Clone)]
pub struct Line {
    pub span: Span,
    pub apart: bool,
    pub kind: LineKind,
}

#[derive(Debug, Clone)]
pub enum LineKind {
    /// `const` or `var`.
    Name { var: bool, name: Name, kind: Option<TypeRef>, value: Expr },
    /// `=`, or one of `+=`, `-=`, `*=` and `/=` by its first letter.
    Change { to: Expr, sign: Option<char>, value: Expr },
    For { names: Vec<Name>, tried: Option<Span>, over: Expr, keyed: Option<Expr>, body: Block },
    While { test: Expr, body: Block },
    /// A view with its children, or with `keyed`.
    View { view: Expr, keyed: Option<Expr>, children: Option<Block> },
    /// A named part of a test.
    Step { words: Words, body: Block },
    Expr(Expr),
    /// `swap price with ... "why"`, or `swap js "nodemailer" with post`.
    Swap { what: Swapped, with: Expr, why: Option<Words> },
}

/// What a test puts something else in place of.
#[derive(Debug, Clone)]
pub enum Swapped {
    Function(Name),
    Library { library: Library, span: Span },
}

/// A text in quotes.
#[derive(Debug, Clone)]
pub struct Words {
    pub span: Span,
    pub parts: Vec<Part>,
}

#[derive(Debug, Clone)]
pub enum Part {
    Plain(String),
    Insert(Expr),
}

impl Words {
    /// The words, if nothing is inserted.
    pub fn plain(&self) -> Option<String> {
        let parts = self.parts.iter().map(|part| if let Part::Plain(text) = part { Some(text.as_str()) } else { None });
        parts.collect()
    }

    pub fn is_empty(&self) -> bool {
        self.plain().is_some_and(|text| text.trim().is_empty())
    }
}

#[derive(Debug, Clone)]
pub struct Expr {
    pub span: Span,
    pub kind: ExprKind,
}

impl Expr {
    /// The name that this is, or that it lends.
    pub fn named(&self) -> Option<&String> {
        match &self.kind {
            ExprKind::Name(name) => Some(name),
            ExprKind::Shared(value) => value.named().filter(|_| matches!(value.kind, ExprKind::Name(_))),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Arg {
    pub name: Option<Name>,
    pub value: Expr,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Op {
    Times,
    Over,
    Plus,
    Minus,
    To,
    Until,
    Equal,
    Differs,
    Less,
    AtMost,
    More,
    AtLeast,
    And,
    Or,
}

impl Op {
    pub fn sign(self) -> &'static str {
        match self {
            Op::Times => "*",
            Op::Over => "/",
            Op::Plus => "+",
            Op::Minus => "-",
            Op::To => "to",
            Op::Until => "until",
            Op::Equal => "==",
            Op::Differs => "!=",
            Op::Less => "<",
            Op::AtMost => "<=",
            Op::More => ">",
            Op::AtLeast => ">=",
            Op::And => "and",
            Op::Or => "or",
        }
    }
}

#[derive(Debug, Clone)]
pub enum ExprKind {
    /// Digits as written, without `_`.
    Number(String),
    Bool(bool),
    Text(Words),
    Name(String),
    List(Vec<Expr>),
    Map(Vec<(Expr, Expr)>),
    Call { on: Box<Expr>, args: Vec<Arg> },
    Field { on: Box<Expr>, name: Name },
    Item { on: Box<Expr>, at: Box<Expr> },
    Negative(Box<Expr>),
    Not(Box<Expr>),
    Two { op: Op, left: Box<Expr>, right: Box<Expr> },
    Is { value: Box<Expr>, pattern: Box<Pattern> },
    Else { value: Box<Expr>, other: Box<Expr> },
    Parens(Box<Expr>),
    Try(Box<Expr>),
    Fail(Box<Expr>),
    Bug(Words),
    If { test: Box<Expr>, then: Block, other: Option<Block> },
    Match { on: Box<Expr>, branches: Vec<Branch> },
    Function { params: Vec<Param>, body: Block },
    With { opens: Vec<(Name, Expr)>, body: Block },
    Together(Block),
    /// What a call lends, after `shared`.
    Shared(Box<Expr>),
    Return(Option<Box<Expr>>),
    Break,
    Continue,
}

#[derive(Debug, Clone)]
pub struct Branch {
    pub span: Span,
    pub pattern: Pattern,
    pub test: Option<Expr>,
    pub body: Block,
    /// Whether the body stands in braces.
    pub braces: bool,
}

#[derive(Debug, Clone)]
pub struct Pattern {
    pub span: Span,
    pub kind: PatternKind,
}

#[derive(Debug, Clone)]
pub enum PatternKind {
    Any,
    Name(String),
    Number(String),
    Bool(bool),
    /// Fixed parts, and names between them. `_` names nothing.
    Text { words: Words },
    Range { from: String, end: String, whole: bool },
    /// A case or an error, whose name may have its type before a dot.
    Case { name: String, fields: Vec<(Option<Name>, Pattern)> },
    /// Patterns for the first items, and a name or `_` for the others.
    List { items: Vec<Pattern>, rest: Option<Name> },
    Either(Vec<Pattern>),
    As { inner: Box<Pattern>, name: Name },
}

/// A file, and every file that it imports, directly or through others.
pub fn reached(trees: &[File], file: usize) -> Vec<usize> {
    let mut reached = vec![file];
    let mut at = 0;
    while at < reached.len() {
        let tree = &trees[reached[at]];
        at += 1;
        for import in &tree.imports {
            let next = match &import.from {
                From::Module(name) => trees.iter().position(|other| other.package == tree.package && other.module.as_ref().is_some_and(|module| module.name.text == name.text)),
                From::Package { file, .. } => *file,
                _ => None,
            };
            if let Some(next) = next.filter(|next| !reached.contains(next)) {
                reached.push(next);
            }
        }
    }
    reached
}

/// The imports of libraries in other languages that a file has, itself or through the files
/// that it imports.
pub fn brought(trees: &[File], file: usize) -> Vec<&Import> {
    reached(trees, file).into_iter().flat_map(|file| &trees[file].imports).filter(|import| matches!(import.from, From::Library { .. })).collect()
}
