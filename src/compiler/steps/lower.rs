//! Turns checked code into steps, one function at a time: a Lidra function for
//! the types it is used with, a function value, a const, a rule or a test.

use crate::compiler::steps::kinds;
use crate::compiler::steps::code::{self, Code, Line, *};
use crate::compiler::steps::parts::{numbered, set_fields, unless_kept, Json};
use crate::compiler::steps::shapes::Shapes;
use crate::compiler::check::tests::places::{self, Counted, What};
use crate::compiler::steps::ir::{self, Args, How, Label, Mode, Op, Var, Variable, FAILED};
use crate::compiler::ast::source::Span;
use crate::compiler::ast::tree::Role;
use crate::compiler::check::typed::{Code as Written, Line as Lined, *};
use crate::compiler::check::world::*;
use std::collections::{HashSet, VecDeque};

mod called;
mod lend;
mod patterns;
mod together;
mod values;

mod asked;
mod lines;
mod loops;
mod runtime;
mod spots;
mod tests;
use spots::*;

/// Something that still has to be made into steps.
pub enum Job {
    Function(String, FunctionId, Vec<Type>),
    /// A function given as a value.
    Named(String, FunctionId, Vec<Type>),
    Closure(String, Closure, Fill, Owner),
    Const(String, ConstId),
    Rule(String, TypeId, usize, Vec<Type>),
    Words(String, ErrorId),
    /// What calls a function that another one ended with.
    Turn(String, FunctionId, Vec<Type>),
}

/// Where code stands, for the messages of its bugs.
#[derive(Clone, Default)]
pub struct Owner {
    pub file: usize,
    /// What the code is for: the rules it keeps, then its goal.
    pub purpose: String,
    /// Which of the functions that are counted it is part of.
    pub counted: Option<usize>,
}

/// A place where a bug can stop the program, for what is told of it.
#[derive(Clone, PartialEq)]
pub struct Site {
    /// The file and line, as messages start with them.
    pub place: String,
    pub code: String,
    pub purpose: String,
}

pub struct Maker<'w> {
    pub shapes: Shapes<'w>,
    /// Every place where a bug can stop the program.
    pub sites: Vec<Site>,
    jobs: VecDeque<Job>,
    asked: HashSet<String>,
    /// Whether the program has views, whose function values are compared.
    draws: bool,
    /// Each file's goal, as messages show it.
    pub purposes: Vec<String>,
    pub counted: Vec<Counted>,
    /// The calls of generic functions of a library, with the types of each.
    pub open_calls: Vec<(FunctionId, Vec<Type>, Span)>,
}

/// What a test looks at, however it is written.
pub enum Claim<'t> {
    Test(&'t Test),
    /// A const must be worked out without an error.
    Const(ConstId),
    /// Something known while building must keep the rules of its type.
    Known(&'t Value),
    /// A call that ends when a look written in the code cannot be read.
    Look(&'t Value),
}

impl<'w> Maker<'w> {
    pub fn new(world: &'w World<'w>, purposes: Vec<String>) -> Maker<'w> {
        let draws = world.trees[1..].iter().flat_map(|tree| &tree.items).any(|item| matches!(&item.kind, crate::compiler::ast::tree::ItemKind::Function(function) if function.role == crate::compiler::ast::tree::Role::View));
        Maker { shapes: Shapes::new(world), sites: Vec::new(), jobs: VecDeque::new(), asked: HashSet::new(), open_calls: Vec::new(), draws, purposes, counted: places::counted(world) }
    }

    fn ask(&mut self, name: &str, job: Job) {
        if self.asked.insert(name.to_string()) {
            self.jobs.push_back(job);
        }
    }

    /// Writes everything that has been asked for, and what that asks for.
    pub fn work(&mut self) {
        while let Some(job) = self.jobs.pop_front() {
            self.write(job);
        }
    }

    fn write(&mut self, job: Job) {
        let world = self.shapes.world;
        match job {
            Job::Function(name, id, of) => self.write_function(name, id, of),
            Job::Named(name, id, of) => self.write_named(name, id, of),
            Job::Closure(name, closure, fill, owner) => self.write_closure(name, closure, fill, owner),
            Job::Const(name, id) => {
                let info = &world.consts[id];
                let of = self.shapes.name(&info.of);
                let owner = Owner { file: info.file, purpose: self.purposes[info.file].clone(), counted: None };
                self.plain_function(&format!("k_{name}"), &info.name, &info.code, &Fill::default(), &info.of, owner);
                // Naming the function here puts what it needs before this.
                self.shapes.items.insert(name.clone(), Item::Const { of: code::of(of), by: format!("k_{name}") });
            }
            Job::Rule(name, id, at, of) => {
                let info = &world.types[id];
                let fill = Fill::of(&info.generics, &of);
                let owner = Owner { file: info.file, purpose: self.purposes[info.file].clone(), counted: None };
                self.plain_function(&name, &world.errors[info.rules[at].error].name, &info.rules[at].code, &fill, &Type::Bool, owner);
            }
            Job::Words(name, id) => self.write_words(name, id),
            Job::Turn(name, id, of) => self.write_turn(name, id, of),
        }
    }

    /// Writes a function of the program, for the types it is called with.
    fn write_function(&mut self, name: String, id: FunctionId, of: Vec<Type>) {
        let world = self.shapes.world;
        let info = &world.functions[id];
        let fill = Fill::of(&info.generics, &of);
        let owner = Owner { file: info.file, purpose: self.purpose(info.file, &info.tree.keeps), counted: self.counted.iter().position(|counted| counted.function == id) };
        let is_action = info.tree.role == Role::Action;
        let memory = info.view.and_then(|view| world.functions[view].memory.as_ref()).map(|memory| memory.case);
        let result = if memory.is_some() { world.acted() } else if is_action { info.code.locals[info.code.params[0]].of.clone() } else { fill.of_type(&info.result) };
        let mut writer = Writer::new(self, &info.code, &fill, owner, &name);
        writer.itself = Some((id, of));
        writer.result = result.clone();
        writer.act(vec![Line::Turn], vec![]);
        writer.state = if is_action { info.code.params.first().copied() } else { None };
        writer.memory = memory;
        writer.seen(What::Entry, info.tree.name.span);
        writer.kept = info.mock.map(|_| (info.code.params[0], info.code.params[0] + 1));
        let ends = if info.tree.recursive.is_some() {
            let site = writer.site(info.tree.name.span);
            writer.run(call!("deeper", site), vec![]);
            vec![set("depth", code::name("depth").minus(1))]
        } else {
            vec![]
        };
        let mut hands_on = false;
        let body = if info.tree.recursive.is_some() {
            let top = writer.label();
            writer.top = Some(top);
            writer.borrowing(&info.code, !info.fails.is_empty(), |writer| {
                let steps = writer.steps(|writer| writer.whole(&info.code.body));
                writer.push(Op::Loop(top, steps));
            });
            hands_on = writer.hands_on;
            writer.finish(&info.code.params, &ends)
        } else if info.tree.test {
            // Nobody handles an error in here, so it ends the test.
            writer.testing = true;
            let handler = writer.label();
            (writer.fail, writer.out) = (handler, handler);
            let steps = writer.steps(|writer| writer.borrowing(&info.code, false, |writer| writer.whole(&info.code.body)));
            writer.push(Op::Block(handler, steps));
            writer.push(Op::Stop { line: Line::Do(call!("test_failed")), args: vec![] });
            writer.finish(&info.code.params, &ends)
        } else {
            writer.borrowing(&info.code, !info.fails.is_empty(), |writer| writer.whole(&info.code.body));
            writer.finish(&info.code.params, &ends)
        };
        let params = given_types(&info.code.params, &info.code.locals, &fill);
        let vars = &info.code.params;
        if world.swapped.contains(&id) {
            self.swappable(&name, &params, &result, vars);
        }
        if hands_on {
            self.takes_turns(&name, &params, &result, vars);
        }
        let own = if world.swapped.contains(&id) { format!("{name}__own") } else if hands_on { turning(&name) } else { name };
        self.add(own.clone(), &params, &result, false, vars, body);
        self.comes_from(&own, &info.name, Some(info.tree.name.span), &info.code, &fill);
    }

    /// The function that others call where one can end with a call of another: it makes each
    /// such call once the one before is over, so that they use no call space.
    // @spec LLVM-040
    fn takes_turns(&mut self, name: &str, params: &[Type], result: &Type, vars: &[Var]) {
        let given: Vec<Code> = given_names(params, vars).into_iter().map(Code::Name).collect();
        let first = Code::Call(turning(name), given);
        let next = Code::CallAt { at: code::name("next").into(), gives: self.gives(result), takes: vec![], given: vec![] };
        let begin = vec![let_("next", Of::Any, "turn_code"), set("turn_code", Code::None)];
        let turns = |line: Line| Line::While(code::name("turn_code").by(By::Differs, Code::None), [begin, vec![line]].concat());
        let body = if is_nothing(result) {
            vec![Line::Do(first), turns(Line::Do(next))]
        } else {
            vec![let_("made", self.shapes.of(result), first), turns(set("made", next)), give("made")]
        };
        self.add(name.to_string(), params, result, false, vars, body);
    }

    /// Calls a function with what the one before left for it.
    fn write_turn(&mut self, name: String, id: FunctionId, of: Vec<Type>) {
        let info = &self.shapes.world.functions[id];
        let fill = Fill::of(&info.generics, &of);
        let result = fill.of_type(&info.result);
        let fields: Vec<_> = info.params.iter().enumerate().map(|(at, param)| (self.shapes.of(&fill.of_type(&param.of)), format!("a{at}"))).collect();
        let given = whole(turn_given(&name));
        let called = self.function(id, &of);
        // Its job came first, so what it is made of is known.
        let called = Some(turning(&called)).filter(|own| self.shapes.items.contains_key(own)).unwrap_or(called);
        let call = Code::Call(called, (0..fields.len()).map(|at| code::name("it").part(format!("a{at}"))).collect());
        self.shapes.items.insert(turn_given(&name), Item::Whole { base: Base::Nothing, fields: [vec![(Of::Small, "none".to_string())], fields].concat() });
        let mut body = vec![let_("it", Of::Whole(turn_given(&name)), code::name("turn_holds").cast(given).there()), Line::Do(call!("free", "turn_holds"))];
        body.extend(gives_back(&result, call));
        let gives = self.gives(&result);
        self.shapes.items.insert(name, Item::Function(Function::new(gives, vec![], body)));
    }

    /// Writes a function that is given as a value by its name.
    fn write_named(&mut self, name: String, id: FunctionId, of: Vec<Type>) {
        let world = self.shapes.world;
        let info = &world.functions[id];
        let fill = Fill::of(&info.generics, &of);
        let params: Vec<Type> = info.params.iter().map(|param| fill.of_type(&param.of)).collect();
        let vars: Vec<Var> = (0..params.len()).collect();
        let given: Vec<Code> = given_names(&params, &vars).into_iter().map(Code::Name).collect();
        let (result, body) = if let (Role::Action, Some(app)) = (info.tree.role, world.app) {
            let action = Type::Made(app.action, vec![]);
            let case = world.actions.iter().position(|action| *action == id).unwrap_or_default();
            let mut body = vec![later("action", self.shapes.of(&action))];
            body.extend(self.case_code(&action, case, given, "action".into()));
            body.push(give("action"));
            (action, body)
        } else {
            let result = fill.of_type(&info.result);
            let body = if let Some(native) = &info.tree.native {
                let (called, _, _) = self.native(native, &of);
                let mut body = vec![let_("made", self.shapes.of(&result), Code::Call(called, given))];
                // The function of the runtime only looks at what it is given.
                for (at, of) in params.iter().enumerate().filter(|(_, of)| !matches!(of, Type::Lent(_))) {
                    body.push(Line::Do(call!(format!("drop_{}", self.shapes.name(of)), format!("v{at}"))));
                }
                body.push(give("made"));
                body
            } else {
                gives_back(&result, Code::Call(self.function(id, &of), given))
            };
            (result, body)
        };
        self.add(format!("{name}_code"), &params, &result, true, &vars, body);
        self.shapes.items.insert(name.clone(), Item::Closure(format!("{name}_code")));
    }

    /// Writes a function value, with what it takes along from around it.
    fn write_closure(&mut self, name: String, closure: Closure, fill: Fill, owner: Owner) {
        let code = Written { params: closure.params.clone(), locals: closure.locals, body: closure.body };
        let result = fill.of_type(&closure.result);
        let takes: Vec<(Var, Type)> = closure.takes.iter().map(|(_, inside)| (*inside, fill.of_type(&code.locals[*inside].of))).collect();
        let mut writer = Writer::new(self, &code, &fill, owner, &name);
        writer.result = result.clone();
        for (at, (var, _)) in takes.iter().enumerate() {
            writer.put(*var, code::name("self").cast(whole(&name)).through(format!("t{at}")), vec![], How::Part);
        }
        writer.borrowing(&code, true, |writer| writer.whole(&code.body));
        let body = writer.finish(&code.params, &[]);
        let params = given_types(&code.params, &code.locals, &fill);
        self.add(format!("{name}_code"), &params, &result, true, &code.params, body);
        self.comes_from(&format!("{name}_code"), "fn", None, &code, &fill);
        if takes.is_empty() {
            self.shapes.items.insert(name.clone(), Item::Closure(format!("{name}_code")));
            return;
        }
        let fields: Vec<(String, String)> = takes.iter().enumerate().map(|(at, (_, of))| (self.shapes.name(of), format!("t{at}"))).collect();
        let part = |of: &str, field: &str| code::name(of).cast(whole(&name)).through(field);
        let mut same: Vec<Line> = fields.iter().map(|(of, field)| when(call!(format!("same_{of}"), part("one", field), part("other", field)).not(), vec![give(false)])).collect();
        same.push(give(true));
        let takes = ["one", "other"].map(|side| (native("closure"), side.to_string())).to_vec();
        self.shapes.items.insert(format!("{name}_same"), Item::Function(Function::new(Some(Of::Bool), takes, same)));
        self.whole_of(&name, Base::Closure, &fields);
    }

    /// Makes what stands in memory with these fields, and what lets go of it and shares it.
    fn whole_of(&mut self, name: &str, base: Base, fields: &[(String, String)]) {
        let each = |does: &str| fields.iter().map(|(of, field)| Line::Do(call!(format!("{does}_{of}"), code::name("it").cast(whole(name)).through(field)))).collect::<Vec<_>>();
        let on_head = |body: Vec<Line>| Item::Function(Function::new(None, vec![(native("head"), "it".into())], body));
        let mut end = each("drop");
        end.push(Line::Do(call!("free", "it")));
        let items = &mut self.shapes.items;
        items.insert(name.to_string(), Item::Whole { base, fields: fields.iter().map(|(of, field)| (code::of(of), field.clone())).collect() });
        items.insert(format!("{name}_end"), on_head(end));
        items.insert(format!("{name}_share"), on_head(each("share")));
    }

    /// Writes an error: its shape, and what gives its words.
    fn write_words(&mut self, name: String, id: ErrorId) {
        let world = self.shapes.world;
        let info = &world.errors[id];
        let short = info.name.clone();
        let owner = Owner { file: info.file, purpose: self.purposes.get(info.file).cloned().unwrap_or_default(), counted: None };
        self.plain_function(&format!("W_{name}"), &short, &info.code, &Fill::default(), &Type::Text, owner);
        let fields: Vec<(String, String)> = info.fields.iter().enumerate().map(|(at, field)| (self.shapes.name(&field.of), format!("f{at}"))).collect();
        self.whole_of(&name, Base::Error, &fields);
        let part = |at: usize| code::name("it").cast(whole(&name)).through(format!("f{at}"));
        let mut words: Vec<Line> = fields.iter().enumerate().map(|(at, (of, _))| Line::Do(call!(format!("keep_{of}"), part(at)))).collect();
        words.push(give(Code::Call(format!("W_{name}"), (0..fields.len()).map(part).collect())));
        let mut show = self.shapes.show_parts(&short, &info.fields, part);
        show.push(give("to"));
        let items = &mut self.shapes.items;
        let error = || (native("error"), "it".to_string());
        items.insert(format!("{name}_words"), Item::Function(Function::new(Some(native("text")), vec![error()], words)));
        items.insert(format!("{name}_show"), Item::Function(Function::new(Some(native("text")), vec![(native("text"), "to".into()), error()], show)));
        let kind = Item::ErrorKind { name: short, words: format!("{name}_words"), show: format!("{name}_show"), share: format!("{name}_share") };
        items.insert(format!("{name}_kind"), kind);
        items.insert(format!("{name}_only"), Item::Error { whole: name.clone(), kind: format!("{name}_kind") });
    }

    /// The function that every call of a swapped one reaches: it asks what stands in
    /// its place now, if a test put something there.
    // @spec TEST-060
    fn swappable(&mut self, name: &str, params: &[Type], result: &Type, vars: &[Var]) {
        let given: Vec<Code> = given_names(params, vars).into_iter().map(Code::Name).collect();
        let takes = std::iter::once(native("closure")).chain(params.iter().map(|of| self.shapes.of(of))).collect();
        let by = Code::CallAt { at: code::name("by").through("code").into(), gives: self.gives(result), takes, given: [vec!["by".into()], given.clone()].concat() };
        let mut body = vec![let_("by", native("closure"), Code::Shared(code::name(format!("{name}_by")).into())), when("by", gives_back(result, by))];
        body.extend(gives_back(result, Code::Call(format!("{name}__own"), given)));
        self.add(name.to_string(), params, result, false, vars, body);
        self.shapes.items.insert(format!("{name}_by"), Item::Cell(native("closure")));
    }

    /// Writes code that gives a value and is no function of the program.
    fn plain_function(&mut self, name: &str, known: &str, code: &Written, fill: &Fill, result: &Type, owner: Owner) {
        let mut writer = Writer::new(self, code, fill, owner, name);
        writer.result = result.clone();
        writer.whole(&code.body);
        let body = writer.finish(&code.params, &[]);
        let params: Vec<Type> = code.params.iter().map(|id| fill.of_type(&code.locals[*id].of)).collect();
        self.add(name.to_string(), &params, result, false, &code.params, body);
        self.comes_from(name, known, None, code, fill);
    }

    /// The line where this stands, if it is in the program and not in Lidra's own library.
    fn place(&self, span: Span) -> Option<Place> {
        (span.file > 0).then(|| Place { file: span.file as usize, line: self.shapes.world.files.line(span) })
    }

    /// Notes what a person knows a function by: its name, where it starts, or else where its
    /// first line is, and the values with names in it.
    // @spec LLVM-030, LLVM-031
    fn comes_from(&mut self, function: &str, name: &str, starts: Option<Span>, code: &Written, fill: &Fill) {
        let first = code.body.lines.first().map(|line| line.span);
        let Some(place) = starts.or(first).and_then(|span| self.place(span)) else { return };
        let shapes = &mut self.shapes;
        let known = |(var, local): (Var, &Local)| NamedValue { var, name: local.name.clone(), of: shapes.name(&fill.of_type(&local.of)), given: code.params.contains(&var) };
        let values = code.locals.iter().enumerate().filter(|(_, local)| !local.name.is_empty() && local.name != "_").map(known).collect();
        self.shapes.items.comes_from(function, Origin { name: name.into(), place, values });
    }

    /// Adds a function to the program, with names for what it takes.
    fn add(&mut self, name: String, params: &[Type], result: &Type, closure: bool, vars: &[Var], body: Vec<Line>) {
        let mut takes = if closure { vec![(native("closure"), "self".to_string())] } else { vec![] };
        takes.extend(params.iter().zip(given_names(params, vars)).map(|(of, name)| (self.shapes.of(of), name)));
        let gives = self.gives(result);
        self.shapes.items.insert(name, Item::Function(Function::new(gives, takes, body)));
    }

    /// What a function that gives this type gives.
    fn gives(&mut self, of: &Type) -> Option<Of> {
        if is_nothing(of) { None } else { Some(self.shapes.of(of)) }
    }

    // ---- Texts ----

    pub fn text(&mut self, of: &str) -> Code {
        self.bytes(of.as_bytes())
    }

    pub fn bytes(&mut self, of: &[u8]) -> Code {
        let name = format!("s_{}", crate::shared::fingerprint::fingerprint(of));
        if !self.shapes.items.contains_key(&name) {
            self.shapes.items.insert(name.clone(), Item::Text(of.to_vec()));
        }
        code::name(name).place().cast(native("text"))
    }
}

/// The name of a function's own code, where others call it by what takes turns with it.
fn turning(name: &str) -> String {
    format!("{name}__turns")
}

/// The name of what a function is given for its turn.
fn turn_given(turn: &str) -> String {
    format!("{turn}_given")
}

/// Lines that give back what a call gives, which may be nothing.
fn gives_back(result: &Type, call: Code) -> Vec<Line> {
    if is_nothing(result) { vec![Line::Do(call), Line::Return(None)] } else { vec![give(call)] }
}

/// A mock access that has nothing in it, by the name of its type in small letters.
// @spec STR-069, TEST-020
pub fn mock_access(of: &str) -> Code {
    let no_texts = || call!("map_empty_Text_Text");
    match of {
        "screen" => call!("mock_screen", call!("list_room_Step", 0), 800, 0, "first_layer"),
        "files" => call!("mock_files", no_texts(), false),
        "clock" => call!("mock_clock", call!("decimal_of", 946_728_000), call!("zone_utc")),
        "random" => call!("mock_random", 1),
        "programs" => call!("mock_programs", call!("map_empty_Text_Ran")),
        "settings" => mock_settings(call!("list_room_Text", 0)),
        "network" => call!("quiet_network"),
        "agents" => call!("mock_agents"),
        of => call!(format!("mock_{of}"), call!("list_room_Text", 0)),
    }
}

/// Mock settings with these words after the program's name.
pub fn mock_settings(words: Code) -> Code {
    call!("mock_settings", words, call!("map_empty_Text_Text"), 0)
}

fn is_nothing(of: &Type) -> bool {
    matches!(of, Type::Nothing | Type::Never | Type::Wrong)
}

/// A value that has a place already, so that no variable has to be made for it.
#[derive(Clone)]
struct Spot {
    /// What holds it, for which `Code::Arg(0)` stands in the code.
    base: Option<Var>,
    code: Code,
}

impl Spot {
    fn with(self, change: impl FnOnce(Code) -> Code) -> Spot {
        Spot { base: self.base, code: change(self.code) }
    }
}

/// What a pattern names, once everything in it fits.
enum Named {
    Part(Var, Spot),
    /// The letters of a text between two positions.
    Slice(Var, Spot, Code, Code),
    Rest(Var, Spot, usize, Type),
}

struct Writer<'m, 'w> {
    maker: &'m mut Maker<'w>,
    fill: &'m Fill,
    owner: Owner,
    /// The name of what is written, for the names of functions made in it.
    name: String,
    made: usize,
    vars: Vec<Variable>,
    types: Vec<Type>,
    /// The steps being written, with those around them before.
    open: Vec<Vec<Op>>,
    labels: Label,
    /// Where an error goes that turns up here.
    fail: Label,
    /// Where an error goes that leaves this function.
    out: Label,
    /// Where a failure of what is tried goes that only leaves the function, and what is tried.
    leaves: (Label, Option<Span>),
    /// For each loop around this code, where it ends and where a turn does.
    loops: Vec<(Label, Label)>,
    /// What each `with` around this code has opened, where an error from closing
    /// it goes, and how many loops were around it.
    withs: Vec<(Vec<Var>, Label, usize)>,
    result: Type,
    /// The state that an action gives back.
    state: Option<Var>,
    /// For an action of a view, which case of `Memory` holds that state.
    memory: Option<usize>,
    /// For an action of a mock, where the mock keeps its states, and those now.
    kept: Option<(Var, Var)>,
    /// The function being written, whose last call to itself is a jump to its top.
    itself: Option<(FunctionId, Vec<Type>)>,
    top: Option<Label>,
    /// The parameters that whoever calls this lent.
    lent: Vec<Var>,
    /// Whether it ends with a call that whoever called it makes.
    hands_on: bool,
    testing: bool,
    /// The line that the steps being written come from, if they say so.
    line: Option<Place>,
}

impl<'m, 'w> Writer<'m, 'w> {
    fn new(maker: &'m mut Maker<'w>, code: &Written, fill: &'m Fill, owner: Owner, name: &str) -> Writer<'m, 'w> {
        let mut writer = Writer {
            maker,
            fill,
            owner,
            name: name.into(),
            made: 0,
            vars: vec![],
            types: vec![],
            open: vec![vec![]],
            labels: FAILED,
            fail: FAILED,
            out: FAILED,
            leaves: (FAILED, None),
            loops: vec![],
            withs: vec![],
            result: Type::Nothing,
            state: None,
            memory: None,
            kept: None,
            itself: None,
            top: None,
            lent: vec![],
            hands_on: false,
            testing: false,
            line: None,
        };
        for local in &code.locals {
            let of = fill.of_type(&local.of);
            let var = writer.new_var(&of);
            writer.vars[var].named = !local.name.is_empty();
        }
        writer
    }

    fn finish(mut self, params: &[Var], ends: &[Line]) -> Vec<Line> {
        let result = if is_nothing(&self.result) { None } else { Some(self.maker.shapes.name(&self.result)) };
        let ops = self.open.pop().unwrap_or_default();
        let params: Vec<Var> = params.iter().copied().filter(|var| !self.lent.contains(var)).collect();
        ir::write(&self.vars, &params, &ops, result.as_deref(), ends)
    }

    // ---- Steps ----

    fn new_var(&mut self, of: &Type) -> Var {
        let of = self.fill.of_type(of);
        let counted = !self.maker.shapes.is_plain(&of);
        self.vars.push(Variable { of: self.maker.shapes.name(&of), counted, named: false });
        self.types.push(of);
        self.vars.len() - 1
    }

    fn label(&mut self) -> Label {
        self.labels += 1;
        self.labels
    }

    fn push(&mut self, op: Op) {
        let Some(steps) = self.open.last_mut() else { return };
        // Nothing runs after a step that leaves.
        if !matches!(steps.last(), Some(Op::Jump(_) | Op::Again(_) | Op::Return(_) | Op::Stop { .. })) {
            steps.push(op);
        } else if let Op::From(_) = op {
            self.line = None;
        }
    }

    /// Notes which line of the program the next steps come from.
    // @spec LLVM-030
    fn from(&mut self, place: Option<Place>) {
        let Some(place) = place.filter(|place| self.line != Some(*place)) else { return };
        self.line = Some(place);
        self.push(Op::From(place));
    }

    fn place(&self, span: Span) -> Option<Place> {
        self.maker.place(span)
    }

    fn steps(&mut self, write: impl FnOnce(&mut Self)) -> Vec<Op> {
        self.open.push(vec![]);
        write(self);
        self.open.pop().unwrap_or_default()
    }

    fn block(&mut self, write: impl FnOnce(&mut Self, Label)) {
        let label = self.label();
        let steps = self.steps(|writer| write(writer, label));
        self.push(Op::Block(label, steps));
    }

    fn act(&mut self, lines: Vec<Line>, args: Args) {
        self.push(Op::Do { to: None, lines, args, fail: None });
    }

    /// Makes a call that gives nothing.
    fn run(&mut self, call: Code, args: Args) {
        self.act(vec![Line::Do(call)], args);
    }

    /// Gives a variable a value.
    fn put(&mut self, to: Var, value: impl Into<Code>, args: Args, how: How) {
        self.push(Op::Give { to, value: value.into(), args, fail: None, how });
    }

    /// Gives a variable a value by lines of its own.
    fn fill_in(&mut self, to: Var, lines: Vec<Line>, args: Args) {
        self.push(Op::Do { to: Some(to), lines, args, fail: None });
    }

    fn give(&mut self, of: &Type, value: impl Into<Code>, args: Args) -> Var {
        let to = self.new_var(of);
        self.put(to, value, args, How::New);
        to
    }

    fn set(&mut self, to: Var, from: Var) {
        if self.vars[to].of != "Unit" {
            self.put(to, Code::Arg(0), vec![(from, Mode::Own)], How::New);
        }
    }

    fn jump_if(&mut self, test: Code, args: Args, label: Label) {
        self.push(Op::If { test, args, then: vec![Op::Jump(label)], other: vec![] });
    }

    fn of(&self, value: &Value) -> Type {
        self.maker.shapes.plain(&self.fill.of_type(&value.of))
    }

    fn type_name(&mut self, of: &Type) -> String {
        let of = self.fill.of_type(of);
        self.maker.shapes.name(&of)
    }

    /// Where some code is, for the message of a bug there.
    fn site(&mut self, span: Span) -> Code {
        let code = self.maker.shapes.world.files.written(span);
        self.site_of(span, &code)
    }

    // @spec LANG-036
    fn site_of(&mut self, span: Span, code: &str) -> Code {
        let files = self.maker.shapes.world.files;
        let site = Site { place: format!("{}: ", files.place(span)), code: code.to_string(), purpose: self.owner.purpose.clone() };
        let at = self.maker.sites.iter().position(|known| *known == site).unwrap_or_else(|| {
            self.maker.sites.push(site);
            self.maker.sites.len() - 1
        });
        Code::Site(at)
    }

    /// The label to go to when this fails, noting what failed if a test runs it.
    fn failing(&mut self, span: Span) -> Option<Label> {
        if self.testing {
            let code = self.maker.shapes.world.files.written(span);
            self.act(vec![set("doing", letters(&code))], vec![]);
        }
        Some(self.fail)
    }

    // ---- Counting ----

    /// Notes that the program came to this place.
    // @spec COVER-010, COVER-014
    fn seen(&mut self, what: What, span: Span) {
        let Some(counted) = self.owner.counted.map(|at| &self.maker.counted[at]) else { return };
        let Some(number) = counted.number(what, span) else { return };
        let (name, count) = (format!("seen_{}", counted.name), counted.places.len());
        if !self.maker.shapes.items.contains_key(&name) {
            self.maker.shapes.items.insert(name.clone(), Item::Marks(count));
        }
        self.act(vec![Line::Seen(name, number)], vec![]);
    }

    /// Writes something that may jump to a label, and notes when it does.
    fn seen_leaving(&mut self, what: What, span: Span, to: Label, write: impl FnOnce(&mut Self, Label)) {
        if self.owner.counted.is_none() {
            write(self, to);
            return;
        }
        self.block(|writer, on| {
            writer.block(|writer, leaves| {
                write(writer, leaves);
                writer.push(Op::Jump(on));
            });
            writer.seen(what, span);
            writer.push(Op::Jump(to));
        });
    }

    // ---- Lines ----

    fn read(&mut self, spot: &Spot, of: &Type) -> Var {
        let to = self.new_var(of);
        self.read_into(to, spot);
        to
    }

    fn read_into(&mut self, to: Var, spot: &Spot) {
        let mut args = vec![];
        let code = Self::spelled(spot, &mut args);
        self.put(to, code, args, How::Part);
    }

    /// Works out several values in order. One that a later one could change is copied first.
    fn all(&mut self, values: &[&Value]) -> Vec<Var> {
        let mut made = Vec::new();
        for (at, value) in values.iter().enumerate() {
            let var = self.value(value, false);
            let copied = matches!(value.kind, Kind::Local(_)) && values[at + 1..].iter().any(|later| changes(later));
            made.push(if copied { self.read(&self.spot_of(var), &value.of) } else { var });
        }
        made
    }

    /// Works out several values that are only looked at.
    fn looks(&mut self, values: &[&Value]) -> Vec<Spot> {
        if values.iter().any(|value| changes(value)) {
            return self.all(values).into_iter().map(|var| self.spot_of(var)).collect();
        }
        values.iter().map(|value| self.spot_or_made(value)).collect()
    }
}

/// The types of a function's parameters, as the function takes them.
fn given_types(params: &[LocalId], locals: &[Local], fill: &Fill) -> Vec<Type> {
    let of = |local: &Local| if local.lent { Type::Lent(fill.of_type(&local.of).into()) } else { fill.of_type(&local.of) };
    params.iter().map(|id| of(&locals[*id])).collect()
}

/// What the function calls its parameters: `s` and a number for the place of one that
/// is lent, whose value is then in `v` and that number.
fn given_names(params: &[Type], vars: &[Var]) -> Vec<String> {
    params.iter().zip(vars).map(|(of, var)| if let Type::Lent(_) = of { format!("s{var}") } else { format!("v{var}") }).collect()
}
