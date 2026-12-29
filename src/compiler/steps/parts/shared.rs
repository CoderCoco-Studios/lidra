//! What tasks share, such as a queue, and work that gives a value of any type. The runtime
//! does all of it, and is told about the type.

use super::holds::large;
use super::*;

fn how() -> (Of, String) {
    (native("closure"), "how".into())
}

fn site() -> (Of, String) {
    (Of::Native("site").at(), "site".into())
}

fn place_of(at: &str) -> (Of, String) {
    (Of::Any, at.into())
}

impl Shapes<'_> {
    /// Runs a function value with something and does `then` with what it gives, unless it
    /// gave back an error. Gives whether it did not.
    fn ran(&mut self, result: &Type, takes: Vec<Of>, given: Vec<Code>, then: Vec<Line>) -> Vec<Line> {
        let nothing = matches!(self.plain(result), Type::Nothing);
        let gives = if nothing { None } else { Some(self.of(result)) };
        let call = Code::CallAt {
            at: name("how").through("code").into(),
            gives: gives.clone(),
            takes: [vec![native("closure")], takes].concat(),
            given: [vec!["how".into()], given].concat(),
        };
        let first = gives.map_or_else(|| Line::Do(call.clone()), |of| let_("made", of, call.clone()));
        let mut body = vec![first, when("failed", vec![give(false)])];
        body.extend(if nothing { vec![] } else { then });
        body.push(give(true));
        body
    }

    /// What tasks do with values of these types, by the start of its name.
    pub(super) fn shared(&mut self, what: &str, types: &[Type]) -> Option<Item> {
        let bool = || Some(Of::Bool);
        match (what, types) {
            ("maps_at", [from, to]) => {
                let (one, own) = (self.of(from), self.name(from));
                let puts = set(self.there(to, "to"), "made");
                let mut body = vec![let_("item", one.clone(), self.there(from, "from")), Line::Do(call!(format!("keep_{own}"), "item"))];
                body.extend(self.ran(to, vec![one], vec!["item".into()], vec![puts]));
                return large(bool(), vec![how(), place_of("from"), place_of("to")], body);
            }
            // @spec TOG-007
            ("map_together", [from, to]) => {
                let lists = [from, to].map(|of| self.world.list(of.clone()));
                let [list, made] = [&lists[0], &lists[1]].map(|of| self.of(of));
                let room = call!(format!("list_room_{}", self.name(to)), name("list").through("count"));
                let given = vec![
                    self.facts(from),
                    name("list").cast(native("any_list")),
                    self.facts(to),
                    room.cast(native("any_list")),
                    "how".into(),
                    "limit".into(),
                    name(format!("maps_at_{}", self.names(types))),
                    "site".into(),
                ];
                let body = vec![Line::Do(call!(format!("share_{}", self.name(&lists[0])), "list")), give(Code::Call("any_map_together".into(), given).cast(made.clone()))];
                return large(Some(made), vec![(list, "list".into()), how(), (Of::Int, "limit".into()), site()], body);
            }
            ("locked_map_change", [key, value]) => {
                let map = Type::Made(self.world.known.map, types.to_vec());
                let shared = self.locked(&map);
                let (key_type, value_name, map_name) = (self.of(key), self.name(value), self.name(&map));
                let given = vec![
                    self.map_facts(key, value),
                    name("shared").cast(native("any_locked")),
                    name("key").place(),
                    "how".into(),
                    name(format!("changes_at_{value_name}")),
                    name(format!("share_at_{value_name}")),
                    name(format!("opens_at_{map_name}")),
                    "site".into(),
                ];
                return large(None, vec![(shared, "shared".into()), (key_type, "key".into()), how(), site()], vec![Line::Do(Code::Call("any_locked_map_change".into(), given))]);
            }
            ("run_app", [state, action]) => {
                let action_type = self.of(action);
                let (state_type, terminal) = (self.of(state), self.of(&Type::Made(self.world.known.terminal, vec![])));
                let (reads, act) = (format!("reads_at_{}", self.name(action)), format!("act_at_{}", self.names(types)));
                let run = call!("any_run_app", "terminal", name("now").cast(native("head")), "read", "show", "save", name("what").place(), reads, act);
                let functions = ["read", "show", "save"].map(|name| (native("closure"), name.to_string()));
                let takes = [vec![(terminal, "terminal".into()), (state_type, "now".into())], functions.to_vec()].concat();
                return large(None, takes, vec![later("what", action_type), Line::Do(run)]);
            }
            ("act_at", [state, action]) => {
                let state_type = self.of(state);
                let made = call!(format!("act_{}", self.names(types)), name("now").cast(state_type), self.there(action, "what"));
                return large(Some(native("head")), vec![(native("head"), "now".into()), place_of("what")], vec![give(made.cast(native("head")))]);
            }
            _ => {}
        }
        let [of] = types else { return None };
        let one = self.of(of);
        let own = self.name(of);
        let facts = self.facts(of);
        let gives_at = || name(format!("gives_at_{own}"));
        let changes_at = || name(format!("changes_at_{own}"));
        let queue = |shapes: &mut Self| (shapes.of(&Type::Made(shapes.type_in_core("Queue"), vec![of.clone()])), "queue".to_string());
        let any_queue = || name("queue").cast(native("any_queue"));
        let any_locked = || name("shared").cast(native("any_locked"));
        let shares = |what: &str| Line::Do(call!(format!("share_{own}"), what));
        match what {
            // ---- Work, with its value put in a place ----
            "gives_at" => {
                let puts = set(self.there(of, "to"), "made");
                large(bool(), vec![how(), place_of("to")], self.ran(of, vec![], vec![], vec![puts]))
            }
            "reads_at" => {
                let puts = set(self.there(of, "to"), "made");
                large(bool(), vec![how(), (native("text"), "line".into()), place_of("to")], self.ran(of, vec![native("text")], vec!["line".into()], vec![puts]))
            }
            "takes_at" => {
                let mut body = vec![let_("item", one.clone(), self.there(of, "from")), Line::Do(call!(format!("keep_{own}"), "item"))];
                body.extend(self.ran(&Type::Nothing, vec![one], vec!["item".into()], vec![]));
                large(bool(), vec![how(), place_of("from"), place_of("to")], body)
            }
            // The work takes the value over, so nothing is left in its place if it fails.
            "changes_at" => {
                let there = self.there(of, "at");
                let mut body = vec![let_("now", one.clone(), there.clone()), Line::Clear(there.clone())];
                body.extend(self.ran(of, vec![one], vec!["now".into()], vec![set(there, "made")]));
                large(bool(), vec![how(), place_of("at")], body)
            }
            // A list or map in a `Locked`, held by nothing else from here on.
            "opens_at" => {
                let there = self.there(of, "at");
                let opened = match self.layout(of) {
                    Layout::Map(key, value) => call!("any_map_copy", self.map_facts(&key, &value), name("now").cast(native("any_map")), 0).cast(one.clone()),
                    Layout::List(inner) => call!(format!("list_open_{}", self.name(&inner)), "now", 0),
                    _ => return None,
                };
                let body = vec![let_("now", one, there.clone()), when(call!("held_once", "now").not(), vec![set("now", opened)]), shares("now"), set(there, "now")];
                large(None, vec![place_of("at")], body)
            }
            "line_run" => large(None, vec![how(), place_of("to")], vec![Line::Do(call!(format!("gives_at_{own}"), "how", "to"))]),
            "line_undo" => {
                let made = self.there(of, "made");
                large(None, vec![place_of("made")], vec![Line::Do(call!(format!("drop_{own}"), made))])
            }
            "each_together" | "change_each_together" => {
                let list_type = self.world.list(of.clone());
                let (list, list_name) = (self.of(&list_type), self.name(&list_type));
                let any = |code: Code| code.cast(native("any_list"));
                let mut body = vec![Line::Do(call!(format!("share_{list_name}"), "list"))];
                if what == "each_together" {
                    body.push(Line::Do(call!("any_each_together", facts, any("list".into()), "how", "limit", format!("takes_at_{own}"), "site")));
                    return large(None, vec![(list, "list".into()), how(), (Of::Int, "limit".into()), site()], body);
                }
                let opened = call!(format!("list_open_{own}"), "list", 0);
                body.push(give(call!("any_change_each_together", facts, any(opened), "how", changes_at(), "site").cast(list.clone())));
                large(Some(list.clone()), vec![(list, "list".into()), how(), site()], body)
            }
            "clock_within" => {
                let clock = self.of(&Type::Made(self.type_in_core("Clock"), vec![]));
                let seconds = self.of(&Type::DECIMAL);
                let work = Line::Do(call!("any_within", facts, "clock", "seconds", "how", name("made").place(), gives_at()));
                let nothing = matches!(self.plain(of), Type::Nothing);
                let mut body = vec![empty("made", one.clone()), work];
                body.extend((!nothing).then(|| give("made")));
                large((!nothing).then_some(one), vec![(clock, "clock".into()), (seconds, "seconds".into()), how()], body)
            }
            // @spec VIEW-073
            "astray" => large(Some(one), vec![(native("text"), "why".into())], vec![Line::Do(call!("astray_words", "why")), Line::Never]),
            "attempted" => {
                let option_type = self.world.option(of.clone());
                let option = self.of(&option_type);
                let tag = self.of(&Type::Made(self.type_in_core("Attempt"), vec![]));
                let body = vec![
                    empty("made", option.clone()),
                    later("value", one),
                    when(call!("any_attempted", "what", "how", name("value").place(), gives_at()), vec![set("made", made(option.clone(), vec![true.into(), "value".into()]))]),
                    give("made"),
                ];
                large(Some(option), vec![(tag, "what".into()), how()], body)
            }

            // ---- Queues ----
            "queue_end" => large(None, vec![(native("head"), "it".into())], vec![Line::Do(call!("any_queue_end", "it", facts))]),
            "make_queue" => {
                let (whole, _) = queue(self);
                large(Some(whole.clone()), vec![(Of::Int, "limit".into()), site()], vec![give(call!("any_queue_make", format!("queue_end_{own}"), "limit", "site").cast(whole))])
            }
            "queue_put" => large(None, vec![queue(self), (one, "item".into()), site()], vec![shares("item"), Line::Do(call!("any_queue_put", facts, any_queue(), name("item").place(), "site"))]),
            "queue_next" => {
                let option_type = self.world.option(of.clone());
                let option = self.of(&option_type);
                let next = call!("any_queue_next", facts, any_queue(), name("next").part("value").place(), "site");
                large(Some(option.clone()), vec![queue(self), site()], vec![empty("next", option), set(name("next").part("has"), next), give("next")])
            }
            "queue_finish" => large(None, vec![queue(self)], vec![Line::Do(call!("any_queue_finish", any_queue()))]),
            "queue_waiting" => large(Some(Of::Int), vec![queue(self)], vec![give(call!("any_queue_waiting", any_queue()))]),

            // ---- Locked ----
            "locked_end" => large(None, vec![(native("head"), "it".into())], vec![Line::Do(call!("any_locked_end", "it", facts))]),
            "make_locked" => {
                let whole = self.locked(of);
                let made = call!("any_locked_make", facts, format!("locked_end_{own}"), name("start").place());
                large(Some(whole.clone()), vec![(one, "start".into()), (native("text"), "why".into())], vec![shares("start"), Line::Do(call!("drop", "why")), give(made.cast(whole))])
            }
            "locked_value" => {
                let value = call!("any_locked_value", facts, any_locked(), name("made").place(), format!("share_at_{own}"), "site");
                large(Some(one.clone()), vec![(self.locked(of), "shared".into()), site()], vec![later("made", one), Line::Do(value), give("made")])
            }
            "locked_change" => {
                let change = call!("any_locked_change", any_locked(), "how", changes_at(), "site");
                large(None, vec![(self.locked(of), "shared".into()), how(), site()], vec![Line::Do(change)])
            }
            "locked_put" => {
                let put = call!("any_locked_put", facts, any_locked(), name("value").place(), "site");
                large(None, vec![(self.locked(of), "shared".into()), (one, "value".into()), site()], vec![shares("value"), Line::Do(put)])
            }
            "locked_look" => {
                let bits = let_("bits", Of::Int, call!("any_locked_look", any_locked(), Code::Size(one.clone())));
                let value = name("bits").place().cast(one.clone().at()).there();
                large(Some(one), vec![(self.locked(of), "shared".into()), site()], vec![bits, give(value)])
            }
            "locked_step" => {
                let step = call!("any_locked_step", any_locked(), "how", changes_at(), Code::Size(one));
                large(None, vec![(self.locked(of), "shared".into()), how(), site()], vec![Line::Do(step)])
            }
            "locked_list_change" => {
                let list = self.world.list(of.clone());
                let shared = self.locked(&list);
                let given = vec![facts, any_locked(), "at".into(), "how".into(), changes_at(), name(format!("share_at_{own}")), name(format!("opens_at_{}", self.name(&list))), "site".into()];
                large(None, vec![(shared, "shared".into()), (Of::Int, "at".into()), how(), site()], vec![Line::Do(Code::Call("any_locked_list_change".into(), given))])
            }
            _ if what.starts_with("cc_") || what == "any_item" => self.crossed(what, of),
            _ => None,
        }
    }

    /// How a value goes to a library that is written in C, or as C, and comes from one.
    fn crossed(&mut self, what: &str, of: &Type) -> Option<Item> {
        let (one, own, facts) = (self.of(of), self.name(of), self.facts(of));
        let call = (self.of(&Type::Made(self.type_in_core("CCall"), vec![])), "call".to_string());
        let closed = |shapes: &mut Self| (shapes.of(&Type::Made(shapes.type_in_core("CShut"), vec![of.clone()])), "shut".to_string());
        let any_shut = || name("shut").cast(native("any_shut"));
        let is_float = matches!(self.plain(of), Type::Num(num) if num.is_float());
        // A number goes as the largest of its kind.
        let wide = if is_float { Of::Float } else { Of::Int };
        let value = || (one.clone(), "value".to_string());
        match what {
            "cc_put" => large(None, vec![call, value()], vec![let_("wide", wide, name("value")), Line::Do(call!("cc_add", "call", name("wide").place(), 8))]),
            "cc_take" => {
                let bits = name("bits").place().cast(wide.at()).there();
                large(Some(one.clone()), vec![call], vec![let_("bits", Of::Int, call!("cc_next", "call")), give(bits.cast(one.clone()))])
            }
            "cc_shut_end" => large(None, vec![(native("head"), "it".into())], vec![Line::Do(call!("any_shut_end", "it", facts))]),
            "cc_shut" => {
                let (whole, _) = closed(self);
                large(Some(whole.clone()), vec![], vec![give(call!("any_shut_make", format!("cc_shut_end_{own}")).cast(whole))])
            }
            "cc_put_open_closed" | "cc_put_open_same" => {
                let mut given = vec![facts, "call".into(), name("value").place(), any_shut()];
                if what == "cc_put_open_same" {
                    given.extend([name(format!("same_at_{own}")), name(format!("hash_at_{own}"))]);
                }
                let put = if what == "cc_put_open_same" { "any_shut_put_same" } else { "any_shut_put" };
                large(None, vec![call, value(), closed(self)], vec![Line::Do(call!(format!("share_{own}"), "value")), Line::Do(Code::Call(put.into(), given))])
            }
            "cc_put_open_number" => large(None, vec![call, value(), closed(self)], vec![Line::Do(call!(format!("cc_put_{own}"), "call", "value"))]),
            "cc_put_open_word" => large(None, vec![call, value(), closed(self)], vec![Line::Do(call!("cc_put_bytes", "call", "value"))]),
            "cc_take_open_closed" => {
                let take = call!("any_shut_take", facts, "call", name("value").place(), any_shut());
                large(Some(one.clone()), vec![call, closed(self)], vec![later("value", one.clone()), Line::Do(take), give("value")])
            }
            "cc_take_open_number" => large(Some(one.clone()), vec![call, closed(self)], vec![give(call!(format!("cc_take_{own}"), "call"))]),
            "cc_take_open_word" => large(Some(one.clone()), vec![call, closed(self)], vec![give(call!("cc_take_bytes", "call"))]),
            // @spec STR-066
            "any_item" => {
                let list_type = self.world.list(of.clone());
                let at = call!("any_int", 0, name("list").through("count").minus(1));
                let body = vec![let_("item", one.clone(), name("list").through("items").item(at)), Line::Do(call!(format!("keep_{own}"), "item")), give("item")];
                large(Some(one.clone()), vec![(self.of(&list_type), "list".into())], body)
            }
            _ => None,
        }
    }

    fn locked(&mut self, of: &Type) -> Of {
        let locked = Type::Made(self.type_in_core("Locked"), vec![of.clone()]);
        self.of(&locked)
    }

    /// A type of the standard library, by its name.
    fn type_in_core(&self, name: &str) -> TypeId {
        match self.world.names[0].get(name) {
            Some(Meaning::Type(id)) => *id,
            _ => unreachable!("Lidra's library has no {name}"),
        }
    }
}
