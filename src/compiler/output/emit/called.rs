//! The program of a library that other languages call, and what its consts are.

use super::*;
use crate::compiler::check::held::{read, Held};
use crate::compiler::check::surface::Surface;
use crate::languages::imports::libraries::Host;

impl Emitter<'_> {
    /// The library itself, whose functions for the package start with `core`.
    // @spec CALLED-073
    pub fn library(&mut self, workshop: &Workshop, surface: &Surface, core: &str, files: Option<&str>, host: Host) -> Result<Program, String> {
        let call = self.maker.called(surface);
        let start = vec![Line::Do(call!(call, 0, Code::None)), Line::Do(call!("cross_failed", Code::None, Code::None))];
        self.put("main_of_program", code::Item::Function(Function::new(None, vec![], start)));
        self.maker.work();
        self.bake_consts(workshop)?;
        // The consts were worked out here, and the rest runs where the package does.
        // @spec CARRIED-001
        self.has_libraries(host);
        self.in_wasm = host == Host::Wasm;
        let files = files.map_or(String::new(), |print| format!("#define LIDRA_FILES \"{print}\"\n"));
        let around = Around { before: format!("#define LIDRA_CALLED\n{files}#define LIDRA_NAMED(name) {core}##name\n"), after: include_str!("../../../library/native/languages/called.c"), own: core };
        Ok(self.whole(around, vec![Line::Do(call!("main_of_program")), code::give(0)]))
    }

    /// What each const that is offered holds.
    pub fn offered_consts(&mut self, workshop: &Workshop, surface: &Surface) -> Result<Vec<Held>, String> {
        if surface.consts.is_empty() {
            return Ok(vec![]);
        }
        self.maker.called(surface);
        let shows = self.maker.called_consts(surface);
        self.maker.work();
        let consts = consts(&self.reached(&shows));
        let first = consts.iter().map(|name| code::set(name, call!(format!("k_{name}"))));
        let lines = first.chain(shows).chain([Line::Do(call!("bake_end")), code::give(0)]).collect();
        let code = self.whole(Around::default(), lines);
        let told = crate::compiler::output::build::output(&workshop.compile("offered", &code, crate::compiler::output::build::Speed::OfTheBuild)?)?;
        let held = told.lines().zip(&surface.consts).map(|(line, id)| {
            let bytes: Vec<u8> = (0..line.len() / 2).filter_map(|at| u8::from_str_radix(&line[at * 2..at * 2 + 2], 16).ok()).collect();
            read(self.world, &self.world.consts[*id].of, &mut bytes.as_slice()).ok_or_else(|| format!("Lidra could not read the const {}. That is a fault in Lidra.", self.world.consts[*id].name))
        });
        held.collect()
    }
}
