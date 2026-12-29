//! Functions of the runtime, and of what a library's generic functions are called with.

use super::*;

impl<'w> Maker<'w> {
    /// A function of the runtime, what it does with what it is given, and
    /// whether it wants to know where it is called.
    pub(super) fn native(&mut self, how: &str, of: &[Type]) -> (String, String, bool) {
        let mut words = how.split(' ');
        let name = words.next().unwrap_or_default();
        let (mut modes, mut site) = (String::new(), false);
        words.for_each(|word| if word == "s" { site = true } else { modes = word.into() });
        if name == "action_place" {
            self.action_place();
        }
        if name == "action_words" || name == "action_name" {
            self.action_words();
        }
        let name = match (name, of) {
            // @spec GO-019
            ("cc_put_open" | "cc_take_open" | "cc_among", [of]) => self.opened(name, of),
            ("json_write", [of]) => self.json(Json::Write, of),
            ("json_read", [of]) => self.json(Json::Read, of),
            ("far_value", [of]) => self.json(Json::Send, of),
            ("far_rich", [of]) => self.json(Json::SendRich, of),
            ("far_wants_wide", [of]) => self.json(Json::Wants, of),
            ("far_python", [of]) => self.json(Json::SendWide, of),
            ("far_take_rich", [of]) => self.json(Json::ReceiveRich, of),
            ("far_take", [of]) => self.json(Json::Receive, of),
            ("note_words", [of]) => self.noted(of, true),
            ("note_value", [of]) => self.noted(of, false),
            _ => self.shapes.native(name, of),
        };
        (name, modes, site)
    }

    /// The function that works with a value whose type a call of a library's generic
    /// function says.
    pub(super) fn opened(&mut self, name: &str, of: &Type) -> String {
        let kind = kinds::kind_of(of);
        if name == "cc_among" {
            let name = format!("cc_among_{kind}");
            let number = code::name("place").cast(Of::UInt).by(By::Multiply, 16).plus(kinds::at_of(kind) as usize);
            let function = Function::new(Some(Of::Int), vec![(Of::Any, "of".into()), (Of::Int, "place".into())], vec![give(number.cast(Of::Int))]);
            self.shapes.items.insert(name.clone(), Item::Function(function));
            return name;
        }
        let how = match kind {
            "closed" if name == "cc_put_open" && self.shapes.world.broken(of, Promise::Equal).is_none() => "same",
            "closed" => "closed",
            "Text" => "word",
            _ => "number",
        };
        self.shapes.native(&format!("{name}_{how}"), std::slice::from_ref(of))
    }

    /// Notes which types a generic function of a library is called with.
    // @spec GO-018
    pub(super) fn opens(&mut self, id: FunctionId, of: &[Type], span: Span) {
        let info = &self.shapes.world.functions[id];
        if !of.is_empty() && self.shapes.world.trees[info.file].library.is_some() {
            self.open_calls.push((id, of.to_vec(), span));
        }
    }

    /// Lines that make a case out of values and put it in a place.
    pub(super) fn case_code(&mut self, of: &Type, case: usize, given: Vec<Code>, to: Code) -> Vec<Line> {
        let of = self.shapes.plain(of);
        let own = self.shapes.of(&of);
        if self.shapes.world.inside(&of, self.shapes.world.known.option).is_some() {
            return vec![set(to, if given.is_empty() { Code::Empty(own) } else { made(own, [vec![true.into()], given].concat()) })];
        }
        if self.shapes.is_plain(&of) {
            return vec![set(to, case)];
        }
        if given.is_empty() {
            return vec![set(to, name(self.shapes.case(&of, case)).place())];
        }
        let mut lines = self.shapes.case_room(&of, case);
        lines.extend(set_fields("made", given));
        lines.push(set(to, name("made").cast(own)));
        vec![Line::Scope(lines)]
    }
}
