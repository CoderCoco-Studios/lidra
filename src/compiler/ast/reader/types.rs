//! Reads types, with their rules and errors.

use super::*;

impl Reader<'_> {
    // @spec DATA-001, DATA-003
    pub(super) fn type_def(&mut self) -> Read<TypeDef> {
        self.need("type")?;
        let name = self.name_here("the type's name")?;
        let generics = self.generics()?;
        let mut keeps = Vec::new();
        let has_reasons = self.reasons("type", &name, &mut keeps)?;
        if has_reasons && self.eat("keeps") || self.eat_here("keeps") {
            keeps.extend(self.dotted_names("the name of a rule or choice")?);
        }
        let (mut rules, mut includes) = (Vec::new(), Vec::new());
        let kind = if self.eat_here("{") || has_reasons && self.eat("{") {
            let mut fields = Vec::new();
            loop {
                if self.eat("}") {
                    break;
                }
                if self.is("rule") {
                    rules.push(self.rule()?);
                    continue;
                }
                if !rules.is_empty() {
                    return Err(self.expected("a rule or }"));
                }
                // @spec REUSE-001, REUSE-008
                if self.is("include") && self.tokens.get(self.at + 1).is_some_and(|token| token.breaks == 0) && matches!(self.ahead(1), Kind::Name(_)) {
                    self.step();
                    includes.push((fields.len(), self.any_name()?));
                    if !self.eat(",") && !self.fresh() && !self.is("}") {
                        return Err(self.expected("a comma, a line break or }"));
                    }
                    continue;
                }
                let field = self.param("a field's name or }", "a field's name")?;
                if let Some(start) = &field.start {
                    return Err(Problem::new(start.span, "a field has no value of its own, so that every place that makes a record decides"));
                }
                fields.push(field);
                if !self.eat(",") && !self.fresh() && !self.is("}") {
                    return Err(self.expected("a comma, a line break or }"));
                }
            }
            TypeDefKind::Record(fields)
        } else if self.eat_here("=") || has_reasons && self.eat("=") {
            self.eat("|");
            let mut cases = Vec::new();
            loop {
                let name = self.name("the name of a case")?;
                let mut fields = Vec::new();
                if self.is("(") && !self.fresh() {
                    fields = self.params()?;
                    if fields.is_empty() {
                        return Err(Problem::new(name.span, format!("{} holds nothing, so it needs no parentheses", name.text)));
                    }
                }
                cases.push(Case { name, fields });
                if !self.eat("|") {
                    break;
                }
            }
            TypeDefKind::Cases(cases)
        } else if self.eat_here(":") {
            let base = self.type_ref()?;
            let why = if matches!(self.kind(), Kind::Text(_)) && !self.fresh() { Some(self.words("")?) } else { None };
            if self.fresh() && self.is("goal") {
                return Err(Problem::new(self.here(), format!("the reason for {} stands in quotes after what it is made of", name.text)));
            }
            if self.is("choice") {
                self.choices("type", &name)?;
                let choices = self.reasons.last().map_or(&[][..], |on| &on.promises);
                keeps.extend(choices.iter().map(|choice| choice.name.clone()));
            }
            while self.is("rule") {
                rules.push(self.rule()?);
            }
            TypeDefKind::Named { base, why }
        } else if self.own && self.eat("native") {
            TypeDefKind::Native
        } else {
            if has_reasons && self.is(":") {
                return Err(Problem::new(self.here(), "the choices of a type that is one value stand after its first line"));
            }
            return Err(self.expected("{, = or :"));
        };
        Ok(TypeDef { name, generics, keeps, kind, includes, rules })
    }

    pub(super) fn rule(&mut self) -> Read<Rule> {
        self.need("rule")?;
        let name = self.name_here("the rule's name")?;
        let why = self.words_here("the rule's reason in quotes")?;
        let body = self.block()?;
        self.line_end().or_else(|problem| if self.is("}") { Ok(()) } else { Err(problem) })?;
        Ok(Rule { name, why, body })
    }

    pub(super) fn error(&mut self) -> Read<ErrorDef> {
        self.need("error")?;
        let name = self.name_here("the error's name")?;
        let fields = if self.is("(") && !self.fresh() { self.params()? } else { Vec::new() };
        let words = self.words_here("the error's words in quotes")?;
        Ok(ErrorDef { name, fields, words })
    }
}
