//! Finds everything wrong with the code of a program that could be read, and
//! works out the type of every value.

use crate::compiler::ast::problem::Problem;
use crate::compiler::ast::source::{Files, Span};
use crate::compiler::ast::tree::{self, ExprKind, Name, Role, SYSTEM};
use crate::compiler::check::typed::*;
use crate::compiler::check::screens::views::HIDDEN;
use crate::compiler::check::world::*;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::rc::Rc;

mod functions;
mod known;
mod names;
mod reasons;

pub struct Checker<'a> {
    pub world: World<'a>,
    pub problems: Vec<Problem>,
    /// The file being checked.
    pub file: usize,
    /// The names in `< >` that can be used here.
    pub scope: Rc<HashMap<String, GenericId>>,
    pub scopes: HashMap<FunctionId, Rc<HashMap<String, GenericId>>>,
    /// Imported names: the file, the name there, and whether something uses it.
    pub imported: Vec<(usize, Name, bool)>,
    /// Keys and items that must be comparable.
    pub key_types: Vec<(Span, TypeId, Type)>,
    pub place: Place,
    /// What each open type turned out to be.
    pub open: Vec<Option<Type>>,
    pub open_fails: Vec<Option<Fails>>,
    /// Types that must be known by the end of the line, and what to say if not.
    pub unsettled: Vec<(Span, Type, String)>,
    /// Promises that a type must keep, once it is known.
    pub asked: Vec<(Span, String, Type, Promise)>,
    /// The parts that a type must turn out to have, and what asks for them.
    pub asked_parts: Vec<(Span, String, Type, Vec<TypeId>)>,
    /// Errors whose words are those of another: a rule's, which a part brought along.
    pub copied: Vec<(ErrorId, ErrorId)>,
    pub tests: Vec<Test>,
    /// Values with rules that are known while building, so the build runs the rules.
    pub known: Vec<Value>,
    /// The ones of these whose types are still being worked out.
    pub waiting: Vec<Value>,
    /// Looks written in the code that the build tries for words nobody could read.
    pub looks: Vec<Value>,
    /// Whether some screen is given a theme.
    pub themed: bool,
    /// The elements and traits used that not every layer has.
    pub drawn: Vec<(String, Span)>,
    /// The labels of shortcuts with keys that some terminals cannot send.
    pub unsent: Vec<(String, Span)>,
    /// Where each `bug` is, and its words as written.
    pub bugs: Vec<(Span, String)>,
    /// Where each `Locked` is made, and why.
    pub shares: Vec<(Span, String)>,
    /// Where a library is asked to sort by a function of the program, and what is called.
    pub sorts: Vec<(Span, String)>,
    /// How many lines of the view being checked show something so far.
    pub showings: usize,
    /// The block after the view that is about to be used.
    pub children: Option<Value>,
    pub swaps: Vec<crate::compiler::check::tests::mocks::Swap>,
    pub library_swaps: Vec<crate::compiler::check::tests::mocks::LibrarySwap<'a>>,
    /// What tests have in place of something real.
    pub stands: Vec<crate::compiler::check::tests::stands::StandIn>,
    /// The mocks that are like a recording that is not there.
    pub unrecorded: Vec<Problem>,
    /// What `lidra speed` times.
    pub speeds: Vec<Test>,
    /// The tools that `main` offers to agents.
    pub offered: Vec<crate::compiler::check::offers::Offered>,
    /// The function being checked, if it is one.
    pub doing: Option<FunctionId>,
    /// What the test being checked proves.
    pub proves: Option<(usize, String)>,
}

/// The code being checked, and what is known there.
#[derive(Default)]
pub struct Place {
    pub kind: PlaceKind,
    pub name: String,
    pub locals: Vec<Local>,
    pub about: Vec<About>,
    /// The names that can be used here.
    pub scope: Vec<LocalId>,
    pub not_zero: HashSet<LocalId>,
    /// The errors after `fails`.
    pub listed: Fails,
    /// The errors that this code gives back.
    pub given: Fails,
    /// The codes after `exits`, those of them that stand in a range, and those that this
    /// code can end the program with.
    pub exit_codes: u128,
    pub exit_ranges: u128,
    pub exited: u128,
    pub cover: Cover,
    /// The errors that reached the innermost `match`.
    pub caught: Fails,
    /// Whether some call here is unknown, so there may be more errors.
    pub unsure: bool,
    pub result: Type,
    /// How many loops are around this code.
    pub loops: usize,
    /// The place around a function value.
    pub outer: Option<Box<Place>>,
    /// The names a function value takes from around it, and what they are inside.
    pub takes: Vec<(LocalId, LocalId)>,
    pub calls: BTreeSet<FunctionId>,
    /// Where it calls each function of Lidra's own library.
    pub meets: Vec<(Span, FunctionId)>,
    /// Whether `is` may make names here.
    pub names_made: bool,
    /// The names being given a value.
    pub defining: Vec<String>,
    /// Whether this is a line of a `together`, and the names the other lines make.
    pub task: bool,
    pub siblings: Vec<String>,
    /// What holds the state that is named here, and its type.
    pub state: Option<(LocalId, TypeId)>,
    /// The view whose lines or action this is.
    pub view: Option<FunctionId>,
    /// Whether each line here is shown.
    pub showing: bool,
    /// Lines that go before the one being checked.
    pub before: Vec<Line>,
    /// How many lines of this test are checks.
    pub checks: usize,
}

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum PlaceKind {
    Function,
    /// A function value.
    Value,
    Action,
    /// An action of a mock.
    Mock,
    View,
    Main,
    /// The words of an error.
    Words,
    /// A starting value of a state, or a value to use when none is given.
    Start,
    Rule,
    Const,
    #[default]
    Test,
}

impl PlaceKind {
    /// Whether code here can change states.
    pub fn acts(self) -> bool {
        matches!(self, PlaceKind::Action | PlaceKind::Mock)
    }
}

/// What deals with an error where it turns up.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Cover {
    #[default]
    None,
    /// A `try`, which has or has not covered something yet.
    Try(bool),
    Match,
}

/// What the checker knows about a name.
#[derive(Clone)]
pub struct About {
    pub span: Span,
    pub kind: LocalKind,
    pub used: bool,
    pub changed: bool,
    /// The errors it can be, where `as` made it in a `match`.
    pub errors: Option<Fails>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LocalKind {
    Param,
    /// A parameter that the call lends a place.
    Lent,
    Const,
    Var,
    /// Made by a pattern or a loop.
    Name,
    /// The whole state, which code names only by its parts.
    State,
}

pub struct Checked<'a> {
    pub world: World<'a>,
    pub tests: Vec<Test>,
    pub known: Vec<Value>,
    /// Calls that end when a look cannot be read, or a mock is not like its recording.
    pub looks: Vec<Value>,
    pub unsent: Vec<(String, Span)>,
    /// The elements and traits used that not every layer has.
    pub drawn: Vec<(String, Span)>,
    /// Where each `bug` is, and its words as written.
    pub bugs: Vec<(Span, String)>,
    /// Where each `Locked` is made, and why.
    pub shares: Vec<(Span, String)>,
    /// Where a library is asked to sort by a function of the program, and what is called.
    pub sorts: Vec<(Span, String)>,
    /// What tests have in place of something real.
    pub stands: Vec<crate::compiler::check::tests::stands::StandIn>,
    /// What is wrong only until something is recorded.
    pub unrecorded: Vec<Problem>,
    /// What `lidra speed` times.
    pub speeds: Vec<Test>,
}

pub fn check<'a>(files: &'a Files, trees: &'a [tree::File]) -> (Checked<'a>, Vec<Problem>) {
    let world = World {
        files,
        trees,
        known: Known::default(),
        types: vec![],
        errors: vec![],
        functions: vec![],
        consts: vec![],
        generics: vec![],
        names: vec![],
        cases: vec![],
        methods: HashMap::new(),
        app: None,
        start: vec![],
        actions: vec![],
        packed: vec![],
        needs_browser: false,
        shown: HashSet::new(),
        mocks: vec![],
        swapped: HashSet::new(),
    };
    let mut checker = Checker {
        world,
        problems: vec![],
        file: 0,
        scope: Rc::default(),
        scopes: HashMap::new(),
        imported: vec![],
        key_types: vec![],
        place: Place::default(),
        open: vec![],
        open_fails: vec![],
        unsettled: vec![],
        asked: vec![],
        asked_parts: vec![],
        copied: vec![],
        tests: vec![],
        known: vec![],
        waiting: vec![],
        looks: vec![],
        themed: false,
        drawn: vec![],
        unsent: vec![],
        bugs: vec![],
        shares: vec![],
        sorts: vec![],
        showings: 0,
        children: None,
        swaps: vec![],
        library_swaps: vec![],
        stands: vec![],
        unrecorded: vec![],
        speeds: vec![],
        offered: vec![],
        doing: None,
        proves: None,
    };
    checker.intent();
    checker.declare();
    checker.data();
    checker.states();
    checker.view_heads();
    checker.mock_heads();
    checker.starts();
    (0..checker.world.consts.len()).for_each(|id| {
        checker.constant(id);
    });
    checker.error_words();
    checker.type_rules();
    (0..checker.world.functions.len()).for_each(|id| checker.function(id));
    checker.circles();
    checker.all_tests();
    checker.fair_swaps();
    checker.fair_libraries();
    for (file, name, used) in std::mem::take(&mut checker.imported) {
        // What only a type of a library's typings uses is used all the same.
        if !used && checker.world.trees[file].library.is_none() && checker.world.trees[file].package == 0 {
            checker.file = file;
            checker.report(name.span, format!("nothing in this file uses {}", name.text));
        }
    }
    for problem in crate::compiler::check::screens::layers::listed(checker.world.trees, &checker.drawn) {
        checker.problems.push(problem);
    }
    checker.tests_that_lean();
    let mut looks = checker.looks_to_read();
    looks.extend(checker.likenesses());
    let Checker { mut world, stands, unrecorded, speeds, problems, tests, known, mut drawn, mut unsent, mut bugs, mut shares, mut sorts, .. } = checker;
    drawn.sort_by_key(|(_, span)| *span);
    drawn.dedup();
    world.needs_browser = crate::compiler::check::screens::layers::needs_browser(&drawn);
    unsent.sort_by_key(|(_, span)| *span);
    unsent.dedup();
    for reasons in [&mut bugs, &mut shares, &mut sorts] {
        reasons.sort();
        reasons.dedup();
    }
    (Checked { world, tests, known, looks, drawn, unsent, bugs, shares, sorts, stands, unrecorded, speeds }, problems)
}

impl<'a> Checker<'a> {
    pub fn report(&mut self, span: Span, what: impl Into<String>) {
        self.problems.push(Problem::new(span, what));
    }

    pub fn written(&self, span: Span) -> String {
        self.world.files.written(span)
    }

    /// A type after `a` or `an`, as messages say it.
    pub fn a(&self, of: &Type) -> String {
        self.world.a(&self.settled(of))
    }

    // ---- Intent ----

    // ---- What is declared ----

    // ---- Places and names ----

    // ---- Functions ----
}

/// The rule or choice with a name, seen from one file, and the file it is in: one
/// of the file's own, or `Module.name` for one of a module above.
// @spec STR-022
pub fn promise<'t>(trees: &'t [tree::File], file: usize, name: &str) -> Option<(usize, &'t tree::Promise)> {
    let file = home(trees, file);
    match name.split_once('.') {
        None => trees[file].promises().find(|promise| promise.name.text == name).map(|promise| (file, promise)),
        Some((above, name)) => {
            let (file, module) = modules_above(trees, file).into_iter().find(|(_, module)| module.name.text == above)?;
            module.promises.iter().find(|promise| promise.name.text == name).map(|promise| (file, promise))
        }
    }
}

/// The program's file that a file belongs to: for a tests file the one beside it, and
/// for any other itself.
// @spec TEST-001
pub fn home(trees: &[tree::File], file: usize) -> usize {
    trees[file].home.unwrap_or(file)
}

fn is_above(trees: &[tree::File], file: usize, name: &str) -> bool {
    modules_above(trees, home(trees, file)).iter().any(|(_, module)| module.name.text == name)
}

/// Every module above a file's own, the nearest first, each with the file it is in.
fn modules_above(trees: &[tree::File], file: usize) -> Vec<(usize, &tree::Module)> {
    let mut all: Vec<(usize, &tree::Module)> = Vec::new();
    let mut next = trees[file].head().and_then(|module| module.above.as_ref());
    while let Some(name) = next {
        let of_folder = trees.iter().enumerate().skip(1).filter(|(_, tree)| tree.package == trees[file].package);
        let found = of_folder
            .filter_map(|(file, tree)| tree.head().map(|module| (file, module)))
            .find(|(_, module)| module.name.text == name.text);
        let Some((at, module)) = found.filter(|(at, _)| !all.iter().any(|(seen, _)| seen == at)) else { break };
        all.push((at, module));
        next = module.above.as_ref();
    }
    all
}

/// The goal that a file serves: its own, or that of the nearest module above it that has one.
// @spec TOOL-011
pub fn goal_served(trees: &[tree::File], file: usize) -> Option<(&tree::Module, &tree::Words)> {
    let own = trees[file].head().into_iter();
    own.chain(modules_above(trees, file).into_iter().map(|(_, module)| module))
        .find_map(|module| Some((module, module.why.as_ref()?)))
}

/// The name of the file for a module, without its ending: `word_count` for `WordCount`.
// @spec STR-001
pub fn file_for(module: &str) -> String {
    let mut name = String::new();
    for letter in module.chars() {
        if letter.is_ascii_uppercase() && !name.is_empty() {
            name.push('_');
        }
        name.push(letter.to_ascii_lowercase());
    }
    name
}
