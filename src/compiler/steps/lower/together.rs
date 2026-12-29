//! Turns work that is done at once into steps.

use super::*;

impl Writer<'_, '_> {
    /// Runs each line's work as a task, and gives the names their values.
    // @spec TOG-001, TOG-002, TOG-012
    pub(super) fn together(&mut self, lines: &[(Option<LocalId>, Value)]) -> Var {
        let works: Vec<&Value> = lines.iter().map(|(_, work)| work).collect();
        let made = self.all(&works);
        let row = |parts| code::made(Of::Native("task_line"), parts);
        let (mut rows, mut places) = (Vec::new(), Vec::new());
        for (at, (_, work)) in lines.iter().enumerate() {
            let Type::Function(function) = self.of(work) else { continue };
            let says = letters(&self.maker.shapes.world.files.written(work.span));
            if is_nothing(&function.result) {
                rows.push(row(vec![Code::Arg(at), "quiet_run".into(), "quiet_undo".into(), Code::None, says]));
                places.push(None);
                continue;
            }
            // Nothing lets go of what is here until its name has it.
            let of = self.type_name(&function.result);
            self.vars.push(Variable { of: of.clone(), counted: false, named: false });
            self.types.push(function.result.clone());
            let place = self.vars.len() - 1;
            rows.push(row(vec![Code::Arg(at), format!("line_run_{of}").into(), format!("line_undo_{of}").into(), Code::Var(place).place(), says]));
            places.push(Some(place));
        }
        let count = rows.len();
        let all = Of::Row(Of::Native("task_line").into(), count);
        let lines_run = vec![let_("lines", all.clone(), code::made(all, rows)), Line::Do(call!("run_lines", "lines", count))];
        let args = made.into_iter().map(|var| (var, Mode::Borrow)).collect();
        self.push(Op::Do { to: None, lines: vec![Line::Scope(lines_run)], args, fail: Some(self.out) });
        for ((name, _), place) in lines.iter().zip(places) {
            if let (Some(name), Some(place)) = (name, place) {
                self.put(*name, Code::Var(place), vec![], How::New);
            } else if let Some(place) = place {
                let of = self.vars[place].of.clone();
                self.run(call!(format!("drop_{of}"), Code::Var(place)), vec![]);
            }
        }
        self.nothing()
    }

    /// Goes through what a queue is given, until it is finished.
    // @spec TOG-031
    pub(super) fn each_queued(&mut self, name: Option<LocalId>, span: Span, queue: Var, body: &Body) {
        let Type::Made(_, inside) = self.types[queue].clone() else { return };
        let next = self.maker.shapes.native("queue_next", &inside);
        let held = self.read(&self.spot_of(queue), &self.types[queue].clone());
        let item = self.new_var(&self.maker.shapes.world.option(inside[0].clone()));
        let site = self.site(span);
        let words = format!("takes one from {}", self.maker.shapes.world.files.written(span));
        self.repeat(
            |writer, done| {
                writer.act(vec![Line::Chance { site: site.clone(), words }], vec![]);
                writer.put(item, call!(&next, Code::Arg(0), &site), vec![(held, Mode::Borrow)], How::New);
                writer.jump_if(Code::Arg(0).part("has").not(), vec![(item, Mode::Borrow)], done);
                if let Some(name) = name {
                    writer.put(name, Code::Arg(0).part("value"), vec![(item, Mode::Own)], How::New);
                }
            },
            |_, _| {},
            body,
        );
    }
}
