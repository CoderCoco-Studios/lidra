//! What a screen needs from what draws it: docs/intent/layers.

mod common;
use common::*;

fn checked(code: &str) -> String {
    let code = format!("{APP}{code}");
    let folder = Folder::with(&name_of(&code), &code);
    let name = folder.names().into_iter().find(|name| name.ends_with(".lid")).unwrap_or_default();
    let ran = folder.lidra(&["check", &name]);
    assert_eq!(ran.code, 0, "{}", ran.err);
    ran.out
}

// @spec LAYER-021
#[test]
fn check_says_which_layers_can_show_a_program() {
    let out = checked("view Front(_: Try) { Words(\"Hi\", look: [Blur(2), Fill(Panel)]) }\nfn main(screen: system.Screen) { screen.run(Front) }\n");
    assert!(out.contains("Layers: page yes. terminal yes."), "{out}");
    let out = checked("fn main(terminal: system.Terminal) { terminal.print(\"Hi\") }\n");
    assert!(!out.contains("Layers:"), "{out}");
}
