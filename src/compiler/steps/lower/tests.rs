//! The functions that run a test.

use super::*;

impl<'w> Maker<'w> {
    /// Writes a function that runs one test and tells how it ended.
    // @spec LANG-042, APP-040, APP-041, STR-061
    pub fn test(&mut self, name: &str, claim: &Claim) {
        let empty = Written::default();
        let world = self.shapes.world;
        let (code, file) = match claim {
            Claim::Test(test) => (&test.code, test.file),
            Claim::Const(id) => (&empty, world.consts[*id].file),
            Claim::Known(value) | Claim::Look(value) => (&empty, value.span.file as usize),
        };
        let owner = Owner { file, purpose: String::new(), counted: None };
        let fill = Fill::default();
        let mut writer = Writer::new(self, code, &fill, owner, name);
        writer.result = Type::Nothing;
        writer.testing = true;
        let handler = writer.label();
        (writer.fail, writer.out) = (handler, handler);
        let steps = writer.steps(|writer| {
            writer.claim(claim);
            writer.push(Op::Return(None));
        });
        writer.push(Op::Block(handler, steps));
        writer.run(call!("gave_back", "number"), vec![]);
        let body = writer.finish(&[], &[]);
        self.shapes.items.insert(name.to_string(), Item::Function(Function::new(None, vec![(Of::Int, "number".into())], body)));
        if let Claim::Test(test) = claim {
            self.comes_from(name, "test", Some(test.span), code, &fill);
        }
    }

    /// The function that starts `main` for a test.
    // @spec TEST-020
    pub(super) fn start_of_test(&mut self) -> &'static str {
        const NAME: &str = "main_started";
        if self.shapes.items.contains_key(NAME) {
            return NAME;
        }
        self.shapes.items.insert(NAME.into(), Item::Flag(false));
        let world = self.shapes.world;
        let Some(id) = world.functions.iter().position(|function| function.name == "main" && function.file > 0) else { return NAME };
        let main = self.function(id, &[]);
        let params = &world.functions[id].params;
        let names: Vec<String> = params.iter().map(|param| world.access_kind(&param.of).unwrap_or_default().to_string()).collect();
        // What the runtime uses of the library, which this program may not.
        let core = |name: &str| if let Some(Meaning::Type(id)) = world.names[0].get(name) { Type::Made(*id, vec![]) } else { Type::Wrong };
        let used = ["Terminal", "Screen", "Network", "Step", "Request", "Answer", "Ran", "Size"].map(core);
        params.iter().map(|param| &param.of).chain(&used).for_each(|of| {
            self.shapes.name(of);
        });
        self.shapes.name(&world.list(Type::Text));
        self.shapes.name(&world.list(used[3].clone()));
        self.shapes.name(&world.option(used[6].clone()));
        let numbered = |start: &str| names.iter().enumerate().map(|(at, of)| (code::of(of), format!("{start}{at}"))).collect::<Vec<_>>();
        let fields = [vec![(Of::Small, "none".to_string())], numbered("a")].concat();
        self.shapes.items.insert("main_given".into(), Item::Whole { base: Base::Nothing, fields });
        let given = (0..names.len()).map(|at| name("it").part(format!("a{at}"))).collect();
        let body = vec![
            let_("it", Of::Whole("main_given".into()), name("given").cast(whole("main_given")).there()),
            Line::Do(call!("free", "given")),
            Line::Do(Code::Call(main, given)),
        ];
        self.shapes.items.insert("run_main".into(), Item::Function(Function::new(None, vec![(Of::Any, "given".into())], body)));
        let own = |of: &str| names.iter().position(|name| name == of).map_or(Code::None, |at| format!("a{at}").into());
        let room = call!("room_for", 0, Code::Size(Of::Whole("main_given".into())), 1, 0);
        let mut body = vec![let_("given", whole("main_given"), room)];
        body.extend((0..names.len()).map(|at| set(name("given").through(format!("a{at}")), format!("a{at}"))));
        body.push(give(call!("program_start", "run_main", "given", own("Terminal"), own("Screen"), own("Network"))));
        self.shapes.items.insert(NAME.into(), Item::Function(Function::new(Some(code::of("Program")), numbered("a"), body)));
        NAME
    }
}
