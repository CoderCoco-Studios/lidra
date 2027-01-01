//! Puts a program together from its steps and its runtime, or a program that runs its tests.

use crate::compiler::output::build::{Outcome, Speed, Workshop};
use crate::languages::imports::libraries::{Host, Libraries};
use crate::compiler::output::Program;
use crate::compiler::output::runtime::{words, Item, Written};
use crate::compiler::output::llvm::join::{join, Built, Joined};
use crate::compiler::output::llvm::print::{Purpose, Shows};
use crate::compiler::steps::code::{self, call, name as named, of, Code, Function, Line};
use crate::compiler::steps::names;
use crate::compiler::steps::lower::{mock_access, mock_settings, Claim, Maker};
use crate::compiler::check::tests::places::Counted;
use crate::shared::fingerprint::fingerprint;
use crate::compiler::check::typed::*;
use crate::compiler::check::world::*;
use crate::compiler::output::llvm::ready::Library;
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

mod ahead;
mod called;
mod packed;

pub use packed::without_remarks;

const BASE: &str = concat!(include_str!("../../library/native/core/windows.c"), include_str!("../../library/native/core/base.c"), include_str!("../../library/native/core/decimal.c"));

/// The part of it that every system has.
const NUMBERS: &str = include_str!("../../library/native/core/decimal.c");

/// What C is told that is for a program whose tasks run.
const TASKS: &str = "#define TASKS\n";

/// Has the runtime able to keep big lists where Python sees them.
const SHARES: &str = "#define SHARES\n";

/// One test, and what tells whether it has to run again.
pub struct TestCode {
    name: String,
    /// The consts it needs, each after the ones it needs itself.
    pub consts: Vec<String>,
    pub fingerprint: String,
    /// Whether it is a const itself that is tried, which is the last of `consts`.
    of_const: bool,
}

pub struct Emitter<'w> {
    world: &'w World<'w>,
    maker: Maker<'w>,
    written: Written,
    runtime: String,
    /// The languages whose libraries run in an engine, and the place of each engine.
    engines: Vec<(usize, &'static str)>,
    libraries: &'w Libraries,
    /// The functions of the program that C libraries call by name.
    asked: Vec<String>,
    /// Whether the program is to be part of a web page.
    in_page: bool,
    /// Whether what follows is built as WebAssembly.
    in_wasm: bool,
    /// Whether a debugger can show what follows, and how that is built.
    // @spec LLVM-030, LLVM-032
    pub shows: Option<Speed>,
}

/// What stands around the C of a program's runtime.
struct Around<'a> {
    before: String,
    after: &'a str,
    /// What makes its names its own.
    own: &'a str,
}

impl Default for Around<'_> {
    fn default() -> Self {
        Around { before: String::new(), after: "", own: "lidra" }
    }
}

/// With no more than this before it.
fn after(before: &str) -> Around<'static> {
    Around { before: before.into(), ..Around::default() }
}

/// The code of the compiler that a test's result hangs on, besides what the program has.
const WRITERS: &str = concat!(
    include_str!("../steps/code.rs"),
    include_str!("../steps/ir.rs"),
    include_str!("../steps/lower.rs"),
    include_str!("llvm/print.rs"),
    include_str!("llvm/join.rs"),
    include_str!("llvm/debug.rs"),
);

impl<'w> Emitter<'w> {
    pub fn new(world: &'w World<'w>, purposes: &[Option<String>], libraries: &'w Libraries) -> Emitter<'w> {
        let purposes = purposes.iter().map(|purpose| purpose.clone().unwrap_or_default()).collect();
        // Another Lidra may write another program, so a pass counts for this one only.
        let runtime = fingerprint(&[BASE, WRITERS, env!("CARGO_PKG_VERSION")].concat());
        let mut maker = Maker::new(world, purposes);
        packed::pack(world, &mut maker, libraries);
        let mut emitter = Emitter { world, maker, written: Written::new(), runtime, engines: libraries.started(), libraries, asked: vec![], in_page: false, in_wasm: false, shows: None };
        emitter.has_libraries(Host::Program);
        emitter
    }

    /// Has the program know how the libraries are called, here or as WebAssembly.
    fn has_libraries(&mut self, host: Host) {
        let program = self.world.trees[1].module.as_ref().map_or("This program", |module| &module.name.text);
        let (known, asked) = self.libraries.setup_c(host);
        for (name, item) in known {
            self.put(&name, item);
        }
        self.asked = asked;
        for (name, item) in self.libraries.setup(program, host) {
            self.put(name, item);
        }
        self.beyond(None);
    }

    /// What may be asked of the browser, which is this one of the engines if a library runs
    /// there and the program can have a page.
    // @spec WEBJS-030
    fn beyond(&mut self, page: Option<usize>) {
        let words = |names: &[&str]| names.iter().map(|name| (code::native("text"), name.to_string())).collect::<Vec<_>>();
        let asked = [(code::native("far_engine"), "at".to_string())].into_iter().chain(words(&["library", "name", "rest"])).collect();
        let ask = if page.is_some() { call!("page_ask", "at", "library", "name", "rest") } else { call!("page_none", "library") };
        self.put("far_beyond", code::Item::Function(Function::new(Some(code::of("Option_Text")), asked, vec![code::give(ask)])));
        let dropped = vec![(code::native("far_engine"), "at".into()), (code::of("Held"), "held".into())];
        let drop = page.map(|_| Line::Do(call!("page_drop", "at", "held")));
        self.put("far_beyond_drop", code::Item::Function(Function::new(None, dropped, drop.into_iter().collect())));
        let told = page.map_or(false.into(), |at| call!("page_told", call!("far_at", at as i64), "report", "visit"));
        self.put("page_hears", code::Item::Function(Function::new(Some(code::Of::Bool), vec![(code::native("text"), "report".into()), (code::Of::Int, "visit".into())], vec![code::give(told)])));
    }

    /// Everything that these names need, each after what it needs itself.
    fn reach<'n>(&mut self, names: impl IntoIterator<Item = &'n str>) -> Vec<String> {
        self.written.reach(&mut self.maker.shapes, names)
    }

    /// The same for what some lines name.
    fn reached(&mut self, lines: &[Line]) -> Vec<String> {
        self.reach(names::of_lines(lines).iter().map(String::as_str))
    }

    /// Makes the programs that follow WebAssembly.
    // @spec WASM-001
    pub fn for_wasm(&mut self) {
        self.in_wasm = true;
        self.written.for_wasm();
        self.has_libraries(Host::Wasm);
    }

    /// Makes the programs that follow call JavaScript libraries that are compiled into it.
    // @spec WEBJS-013
    pub fn compiled(&mut self) {
        self.written.has(include_str!("../../library/native/languages/compiled.c"));
    }

    /// Whether a test starts tasks.
    pub fn in_tasks(&mut self, test: &TestCode) -> bool {
        has_tasks(&self.reach([test.name.as_str()]))
    }

    /// Makes the programs that follow part of a web page.
    // @spec WASM-002
    pub fn for_page(&mut self) {
        self.in_page = true;
        self.for_wasm();
        self.written.has(include_str!("../../library/native/screens/web.c"));
        packed::layers(&["web"], false, &mut self.maker);
    }

    /// Makes the programs that follow part of an app on Android.
    // @spec PHONE-002
    pub fn for_android(&mut self) {
        self.written.for_android();
        packed::layers(&["phone"], false, &mut self.maker);
    }

    // @spec TOOL-030, TOOL-031
    pub fn test(&mut self, number: usize, claim: &Claim) -> TestCode {
        let name = format!("test{number}");
        self.maker.test(&name, claim);
        if let Claim::Test(Test { kind, .. }) = claim {
            match kind {
                TestKind::Typing { .. } => self.main_of_test("Terminal"),
                TestKind::Doing { .. } => self.main_of_test("Screen"),
                TestKind::Asking { .. } => self.main_of_test("Agents"),
                _ => {}
            }
        }
        self.maker.work();
        let order = self.reach([name.as_str()]);
        let mut whole = self.runtime.clone();
        let mut names: Vec<&String> = order.iter().collect();
        names.sort();
        for item in names {
            whole += &self.told(item, &name);
        }
        TestCode { name, consts: consts(&order), fingerprint: fingerprint(&whole), of_const: matches!(claim, Claim::Const(_)) }
    }

    /// What tells this part of a program from another. A test may have another number without
    /// being another test.
    fn told(&mut self, item: &str, test: &str) -> String {
        let part = &self.written.items[item];
        if let Some(print) = &part.print {
            return print.clone();
        }
        let shapes = &mut self.maker.shapes;
        let is_of_test = item.contains(test) || part.names.iter().any(|name| name.contains(test));
        let text = if part.steps {
            let steps = shapes.items.get(item).map(|item| format!("{item:?}")).or_else(|| shapes.part(item).map(|item| format!("{item:?}")));
            without_places(&steps.unwrap_or_default())
        } else {
            part.text()
        };
        if is_of_test {
            return fingerprint(text.replace(test, "test"));
        }
        let print = fingerprint(text);
        self.written.items.get_mut(item).expect("it was there").print = Some(print.clone());
        print
    }

    /// The functions whose code is counted.
    pub fn counted(&self) -> &[Counted] {
        &self.maker.counted
    }

    /// The name of a const in the program.
    pub fn const_name(&mut self, id: ConstId) -> String {
        self.maker.constant(id)
    }

    fn main_of_program(&mut self) {
        self.start_main("main_of_program", vec![], |of| named(format!("real_{of}")).place());
    }

    /// Runs `main` with mock access of every kind, and the terminal, screen or agents that
    /// it is given.
    // @spec STR-069, VIEW-071
    fn main_of_test(&mut self, given: &str) {
        let name = match given {
            "Screen" => "main_of_steps",
            "Agents" => "main_of_asks",
            _ => "main_of_test",
        };
        let own = given.to_lowercase();
        let access = |of: &str| match of {
            of if of == own => own.as_str().into(),
            // A program for people too is told by this word that an agent starts it.
            // @spec AGENT-034
            "settings" if given == "Agents" => mock_settings(call!("list_add_Text", call!("list_room_Text", 1), call!("text_of", code::letters("mcp"), 3))),
            of => mock_access(of),
        };
        self.start_main(name, vec![(of(given), own.clone())], access);
    }

    fn start_main(&mut self, called: &str, takes: Vec<(code::Of, String)>, access: impl Fn(&str) -> Code) {
        let Some(id) = self.main() else { return };
        let name = self.maker.function(id, &[]);
        let given: Vec<Code> = self.world.functions[id].params.iter().map(|param| access(&self.world.access_kind(&param.of).unwrap_or_default().to_lowercase())).collect();
        let mut body = Vec::new();
        if given.contains(&named("real_network").place()) {
            body.push(Line::Do(call!("need_network")));
        }
        // The function lets go of what it is given.
        body.push(Line::Do(Code::Call(name, given)));
        self.maker.shapes.items.insert(called.into(), code::Item::Function(Function::new(None, takes, body)));
    }

    fn main(&self) -> Option<FunctionId> {
        self.world.functions.iter().position(|function| function.name == "main" && function.file > 0)
    }

    /// A program that runs the given tests: from a first one on, in steps.
    // @spec TOOL-012, TOOL-018
    pub fn tests(&mut self, tests: &[&TestCode]) -> Program {
        self.runs(tests, true)
    }

    /// The program that times things, which counts no turns, since a finished one does not.
    // @spec TESTLIB-020
    pub fn speeds(&mut self, speeds: &[&TestCode]) -> Program {
        self.runs(speeds, false)
    }

    fn runs(&mut self, tests: &[&TestCode], in_tests: bool) -> Program {
        // @spec RACE-001
        // What another program of tests listed is of no use to this one.
        self.seen(vec![]);
        let order = self.reach(tests.iter().map(|test| test.name.as_str()));
        let in_orders = in_tests && has_tasks(&order);
        let forget = || in_tests.then(|| Line::Do(call!("forget_seen")));
        let mut arms = Vec::new();
        for (at, test) in tests.iter().enumerate() {
            let mut arm = vec![Line::Do(call!("start_limit"))];
            for (place, name) in test.consts.iter().enumerate() {
                // What a const runs is noted with the const, which a test may find ready.
                arm.extend(forget().filter(|_| test.of_const && place + 1 == test.consts.len()));
                let ready = format!("ready_{name}");
                self.put(&ready, code::Item::Cell(code::Of::Bool));
                let mut work = vec![code::set(name, call!(format!("k_{name}"))), code::set(&ready, true)];
                if in_tests {
                    work.splice(0..0, [code::set("counting", true), code::set("steps_taken", 0)]);
                    work.push(code::set("counting", false));
                }
                arm.push(code::when(named(ready).not(), work));
            }
            arm.extend(forget().filter(|_| !test.of_const));
            arm.push(Line::Do(if in_orders { call!("in_orders", "number", &test.name) } else { call!(&test.name, "number") }));
            arms.push((at, arm));
        }
        let one = vec![Line::Switch { on: named("number").cast(code::Of::Small), arms, other: None }];
        self.put("one_test", code::Item::Function(Function::new(None, vec![(code::Of::Int, "number".into())], one)));
        let seen = order.iter().filter(|_| in_tests).filter_map(|name| name.strip_prefix("seen_")).map(String::from).collect();
        self.seen(seen);
        self.whole(after(if in_tests { "#define TESTS\n" } else { "" }), vec![Line::Do(call!("each_test", tests.len(), "one_test")), code::give(0)])
    }

    /// Lists the marks of these functions, for the tool to know the places that a test came to.
    fn seen(&mut self, names: Vec<String>) {
        let row = |name: String| {
            let marks = format!("seen_{name}");
            let Some(code::Item::Marks(count)) = self.maker.shapes.items.get(&marks) else { return None };
            Some(vec![code::letters(name), Code::from(&marks), (*count).into()])
        };
        let rows = names.into_iter().filter_map(row).chain([vec![Code::None, Code::None, 0.into()]]).collect();
        self.put("seen_all", code::Item::Rows("seen_row", rows));
    }

    /// Makes something part of the program, in place of what had its name.
    fn put(&mut self, name: &str, item: code::Item) {
        self.maker.shapes.items.insert(name.into(), item);
    }

    /// A program that prints the first screen of this one, as a terminal shows it.
    // @spec TERM-071
    pub fn drawing(&mut self, columns: u32, rows: u32) -> Program {
        self.main_of_test("Screen");
        let screen = Type::Made(self.world.known.screen, vec![]);
        let drawn = self.world.functions.iter().position(|function| function.file == 0 && function.name.ends_with("drawn") && function.params.first().is_some_and(|param| param.of == screen));
        let drawn = drawn.map_or(String::new(), |id| self.maker.function(id, &[]));
        self.maker.work();
        let screen = || named("screen");
        let mut lines = vec![
            code::set("testing", true),
            code::let_("screen", of("Screen"), call!("mock_screen", call!("list_room_Step", 0), i64::from(columns) * 8, 0, true)),
            Line::Do(call!("keep", screen())),
            Line::Do(call!("main_of_steps", screen())),
            code::when("failed", vec![code::give(1)]),
            Line::Do(call!("print_drawn", call!(drawn, screen(), i64::from(columns), i64::from(rows)))),
            code::give(call!("finish")),
        ];
        let consts = consts(&self.reached(&lines));
        lines.splice(0..0, consts.iter().map(|name| code::set(name, call!(format!("k_{name}")))));
        self.seen(vec![]);
        self.whole(after("#define TESTS\n"), lines)
    }

    // @spec ERR-007, TOOL-036
    pub fn program(&mut self, workshop: &Workshop) -> Result<Program, String> {
        self.main_of_program();
        self.maker.work();
        self.bake_consts(workshop)?;
        // @spec PKG-022, LIB-015
        let page = self.libraries.place_of_page();
        let reached = if self.engines.is_empty() && page.is_none() { Default::default() } else { self.reach(["main_of_program"]) };
        let calls = reached.iter().any(|name| name == "far_ask");
        let runs = |language: &str| {
            let of_it = self.world.trees.iter().enumerate().filter(|(_, tree)| tree.library.as_ref().is_some_and(|library| self.libraries.engine_of(library) == language));
            let starts: Vec<String> = of_it.map(|(file, _)| format!("f_{}_", self.maker.shapes.module(file))).collect();
            reached.iter().any(|name| starts.iter().any(|start| name.starts_with(start)))
        };
        let needed: Vec<Line> = self.engines.iter().filter(|(_, language)| calls && runs(language)).map(|(at, _)| Line::Do(call!("far_need", *at as i64))).collect();
        // @spec WEBJS-030
        if let Some(at) = page.filter(|_| calls && reached.iter().any(|name| name == "new_crew")) {
            self.beyond(Some(at));
        }
        // @spec TERM-005
        let screen = Type::Made(self.world.known.screen, vec![]);
        let drawn = self.world.main().is_some_and(|main| main.params.iter().any(|param| param.of == screen));
        let mut lines = vec![Line::Do(call!("show_by_line"))];
        if drawn && !self.in_page {
            lines.push(code::when(call!("choose_layer").not(), vec![code::give(2)]));
        }
        lines.extend(needed);
        lines.extend([Line::Do(call!("main_of_program")), code::give(call!("end_program"))]);
        Ok(self.whole(Around::default(), lines))
    }

    /// Works out the consts that the program uses, with a program of their own, and
    /// makes their values part of it.
    // @spec LANG-054
    fn bake_consts(&mut self, workshop: &Workshop) -> Result<(), String> {
        let names = consts(&self.reach(["main_of_program"]));
        if names.is_empty() {
            return Ok(());
        }
        // A const may hold any error.
        (0..self.world.errors.len()).for_each(|id| {
            self.maker.error(id);
        });
        self.maker.work();
        let ids: HashMap<String, ConstId> = (0..self.world.consts.len()).map(|id| (self.maker.constant_name(id), id)).collect();
        let mut lines = Vec::new();
        for name in &names {
            let of = self.maker.shapes.name(&self.world.consts[ids[name]].of);
            lines.push(code::set(name, call!(format!("k_{name}"))));
            lines.push(Line::Do(call!("bake_const", code::letters(name), call!(format!("bake_{of}"), call!("text_room", 64), name))));
        }
        lines.extend([Line::Do(call!("bake_end")), code::give(0)]);
        // It runs here, whatever the program is for.
        let code = if std::mem::take(&mut self.in_wasm) {
            let mut here = Written::new();
            here.takes_after(&self.written);
            here.for_here();
            let there = std::mem::replace(&mut self.written, here);
            let code = self.whole(Around::default(), lines);
            // What the steps have now is not what they had when these parts were made.
            self.written.takes_after(&there);
            self.in_wasm = true;
            code
        } else {
            self.whole(Around::default(), lines)
        };
        let baked = crate::compiler::output::build::output(&workshop.compile("consts", &code, crate::compiler::output::build::Speed::OfTheProgram)?)?;
        for line in baked.lines() {
            self.bake(line, &ids).ok_or_else(|| format!("Lidra could not read the consts that it worked out: {line}"))?;
        }
        Ok(())
    }

    /// Makes what one line of the program that works out consts tells part of this one.
    fn bake(&mut self, line: &str, ids: &HashMap<String, ConstId>) -> Option<()> {
        let mut words = line.split_ascii_whitespace();
        let (first, name) = (words.next()?, words.next()?);
        if first != "=" {
            return self.maker.shapes.baked_item(first, name, &mut words);
        }
        let of = self.world.consts[*ids.get(name)?].of.clone();
        let value = self.maker.shapes.baked(&of, &mut words)?;
        let own = self.maker.shapes.of(&of);
        self.put(name, code::Item::Known(own, value));
        Some(())
    }

    /// The whole program, which starts with these lines.
    fn whole(&mut self, around: Around, mut start: Vec<Line>) -> Program {
        let Around { before: defines, after, own } = around;
        if !defines.contains("TESTS") {
            // Only tests mark where they come.
            self.seen(vec![]);
        }
        self.put("whole_program", code::Item::Function(Function::new(Some(code::Of::Small), vec![], start.clone())));
        let starts: Vec<&str> = ["whole_program"].into_iter().chain(words(after)).collect();
        let mut order = self.reach(starts.iter().copied());
        if !self.asked.is_empty() && order.iter().any(|name| name == "cc_libraries") {
            let asked = self.asked.clone();
            order = self.reach(starts.iter().copied().chain(asked.iter().map(String::as_str)));
        }
        // @spec PY-020
        let shares = order.iter().any(|name| name == "far_take_wide" || name == "far_wide");
        if shares && own == Around::default().own {
            start.insert(0, Line::Do(call!("share_lists")));
            self.put("whole_program", code::Item::Function(Function::new(Some(code::Of::Small), vec![], start)));
        }
        let lends = order.iter().any(|name| name == "lidra_lent");
        // Only a program whose tasks run pays for what they need.
        let tasks = has_tasks(&order);
        let shows = self.shows.filter(|_| !self.in_wasm).map(|how| Shows { files: self.world.files.0.iter().map(|file| file.folder.join(std::path::Path::new(&file.name).file_name().unwrap_or_default())).collect(), all: how == Speed::OfTheBuild });
        let purpose = Purpose { tests: defines.contains("TESTS"), tasks, wasm: self.in_wasm, own: format!("{own}."), shows };
        // @spec LLVM-020
        let glued = "#define GLUED\n";
        let uses = USES.iter().find(|(part, _)| order.iter().any(|name| name == part)).map(|(_, uses)| *uses);
        // The tests of memory stand before the system's allocator, which a static program has not.
        let by_clang = !self.libraries.linked().is_empty();
        let of_system = uses.is_some() || std::env::var_os("LIDRA_OF_SYSTEM").is_some();
        let library = if !of_system || crate::compiler::output::llvm::inside::has_musl() { Library::Musl } else { Library::Usual };
        let ready = Some(&purpose).filter(|_| own == Around::default().own).and_then(|purpose| self.ahead(&format!("{glued}{defines}"), purpose, library).ok());
        if let Some(ready) = ready {
            let there = self.there(&order, &ready.holds);
            let joined = self.joined(after, &order, purpose.clone(), Built::Before(&ready, &there));
            if joined.fits {
                return with_print(Program { c: String::new(), llvm: joined.program, own: purpose.own, ready: Some(ready), lends, uses, by_clang });
            }
        }
        let defines = defines + if tasks { TASKS } else { "" } + if shares { SHARES } else { "" } + if self.libraries.glued() { glued } else { "" };
        let joined = self.joined(after, &order, purpose.clone(), Built::Now);
        let c = self.runtime_in_c(&defines, after, own, &order, &joined);
        with_print(Program { c, llvm: joined.program, own: purpose.own, ready: None, lends, uses, by_clang })
    }

    /// Which of these the runtime has already: those that are made of the same steps, and need
    /// nothing of that name that is not.
    // @spec LLVM-020, LLVM-021
    fn there<'n>(&mut self, order: &'n [String], holds: &HashMap<String, String>) -> HashSet<&'n str> {
        let known: Vec<&str> = order.iter().map(String::as_str).filter(|name| holds.contains_key(*name)).collect();
        let (mut there, mut other): (HashSet<&str>, HashSet<&str>) = known.iter().partition(|name| self.told(name, NO_TEST) == holds[**name]);
        while !other.is_empty() {
            let more: HashSet<&str> = known.iter().copied().filter(|name| there.contains(name) && self.written.items[*name].names.iter().any(|name| other.contains(name.as_str()))).collect();
            there.retain(|name| !more.contains(name));
            other = more;
        }
        there
    }

    /// What is in this order in LLVM's form, apart from the runtime's own parts.
    // @spec LLVM-010
    fn joined(&mut self, after: &str, order: &[String], purpose: Purpose, built: Built) -> Joined {
        let items: Vec<&Item> = order.iter().map(|name| &self.written.items[name]).filter(|item| !item.steps).collect();
        let runtime = [BASE].into_iter().chain(self.written.runtime()).map(String::from).chain(items.iter().map(|item| item.text())).collect();
        let named = words(after).chain(["whole_program"]).chain(matches!(built, Built::Ahead(_)).then(|| words(NUMBERS)).into_iter().flatten());
        let named = items.iter().flat_map(|item| item.names.iter().map(String::as_str)).chain(named).collect();
        join(&mut self.maker.shapes, runtime, order, &named, built, &self.maker.sites, purpose)
    }

    /// The C of the runtime's parts in this order, which knows what the program has of its own.
    fn runtime_in_c(&self, defines: &str, after: &str, own: &str, order: &[String], joined: &Joined) -> String {
        let items: HashMap<&str, &Item> = order.iter().map(|name| (name.as_str(), &self.written.items[name])).collect();
        let written = || order.iter().map(|name| (name, items[name.as_str()]));
        let mut code = format!("{defines}#define LIDRA_APART \"{own}.\"\n{BASE}");
        written().for_each(|(_, item)| code += &item.early);
        // A type held in another by its value has to be written in full before it.
        fn shape<'a>(name: &'a str, items: &HashMap<&'a str, &'a Item>, seen: &mut HashSet<&'a str>, code: &mut String) {
            let Some(item) = items.get(name).filter(|item| !item.shape.is_empty()) else { return };
            if !seen.insert(name) {
                return;
            }
            for word in &item.names {
                if items.get(word.as_str()).is_some_and(|other| other.early.is_empty()) {
                    shape(word, items, seen, code);
                }
            }
            *code += &item.shape;
        }
        let mut seen = HashSet::new();
        order.iter().for_each(|name| shape(name, &items, &mut seen, &mut code));
        code += &joined.before;
        written().for_each(|(_, item)| code += &item.head);
        for (name, item) in written() {
            let of = name.strip_prefix("T_").unwrap_or(name);
            item.single.iter().for_each(|one| {
                let _ = writeln!(code, "extern struct {of} {one} __asm__(\"{own}.{one}\");");
            });
            code += &item.data;
        }
        written().for_each(|(_, item)| code += &item.body);
        code + &joined.after + "\n" + after
    }
}

/// The parts of the runtime that load a library which only the system has, and what a
/// program uses that takes them.
// @spec LINUX-010, LINUX-012
const USES: [(&str, &str); 3] = [("find_network", "Network"), ("find_gtk", "a window"), ("gk_find", "a native window")];

/// Fills in the program's own fingerprint.
fn with_print(mut program: Program) -> Program {
    // A note that another program left is of no use to this one.
    let told = fingerprint(&[program.c.as_str(), &program.llvm].concat());
    for code in [&mut program.c, &mut program.llvm].into_iter().filter(|code| code.contains(PRINT)) {
        *code = code.replace(PRINT, &told);
    }
    program
}

/// Stands for the program's own fingerprint until its code is whole, and is as long.
const PRINT: &str = "@@@@@@@@@@@@@@@@PRINT@@@@@@@@@@@";

/// Stands for the name of a test where there is none.
const NO_TEST: &str = "\0";

/// Whether any of these parts of a program is only for programs with tasks.
fn has_tasks(order: &[String]) -> bool {
    order.iter().any(|name| ["run_block", "wait_on", "hold_on", "sleep_on"].contains(&name.as_str()))
}

/// The calls of libraries' generic functions that a program and its tests reach, each with
/// its types and where it is.
// @spec GO-018
pub fn open_calls(checked: &crate::compiler::check::checker::Checked, libraries: &Libraries, files: usize) -> Vec<(FunctionId, Vec<Type>, crate::compiler::ast::source::Span)> {
    let world = &checked.world;
    let mut maker = Maker::new(world, vec![String::new(); files]);
    packed::pack(world, &mut maker, libraries);
    let plain = |info: &FunctionInfo| info.file > 0 && world.trees[info.file].library.is_none() && info.tree.role == crate::compiler::ast::tree::Role::Function && info.view.is_none() && info.mock.is_none() && info.tree.generics.is_empty();
    for id in (0..world.functions.len()).filter(|id| plain(&world.functions[*id])) {
        maker.function(id, &[]);
    }
    let consts = (0..world.consts.len()).filter(|id| world.consts[*id].file > 0).map(Claim::Const);
    let claims = consts.chain(checked.known.iter().map(Claim::Known)).chain(checked.looks.iter().map(Claim::Look)).chain(checked.tests.iter().chain(&checked.speeds).map(Claim::Test));
    for (number, claim) in claims.enumerate() {
        maker.test(&format!("test{number}"), &claim);
    }
    maker.work();
    maker.open_calls
}

/// The names of the consts among these.
fn consts(order: &[String]) -> Vec<String> {
    order.iter().filter(|name| name.starts_with("c_")).cloned().collect()
}

/// Some steps without where they are in the source, since a line may move and stay the same.
fn without_places(steps: &str) -> String {
    let mut parts = steps.split("Site(");
    let mut text = parts.next().unwrap_or_default().to_string();
    for part in parts {
        text += "Site";
        text += part.split_once(')').map_or(part, |(_, rest)| rest);
    }
    text
}

impl Outcome {
    pub fn passed(&self) -> bool {
        matches!(self, Outcome::Passed)
    }

    /// Whether the test ended before all it had to ask was asked, by no fault of a value.
    pub fn stopped(&self) -> bool {
        match self {
            Outcome::With { outcome, .. } | Outcome::Steps { outcome, .. } | Outcome::Told { outcome, .. } => outcome.stopped(),
            _ => matches!(self, Outcome::Stopped(_)),
        }
    }
}
