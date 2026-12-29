# Rust libraries: specs

Design: [rust-design.md](rust-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred.

## Types

- [x] **RUST-001**: When a program imports from a Rust crate, the tool shall read the crate's public functions, methods and types from rustdoc's JSON, once for each version and set of features. A form of that JSON newer than those it was tried with shall be read all the same, and refused only when nothing in it can be read.
- [x] **RUST-002**: If rustdoc's JSON has a form that the tool does not know, then the check shall stop and name the Rust version it needs.
- [x] **RUST-003**: The tool shall map Rust's types as the table in the design says, and shall write the shape with Rust's own input names.
- [x] **RUST-004**: The tool shall write what a `Result` holds when it went well, and a call that gives an error shall fail.
- [x] **RUST-005**: When a function gives an iterator, the call shall give a `List` of all it had, or fail with the first error among them.
- [x] **RUST-006**: When a held Rust value borrows from inputs of its call, it shall keep them until it is let go.
- [x] **RUST-007**: When a method uses its value up and the value cannot be copied, a later use of it shall fail with a `RustError` named `UsedUp`.
- [x] **RUST-008**: If a program calls a function whose types have no place in Lidra, then the checker shall name the type and suggest a Rust file beside the program.
- [x] **RUST-015**: A held Rust value shall have `to_text` where its type implements `Display`, a function for each public field that maps, and the functions that public traits of its crate give it.

## Running

- [x] **RUST-009**: The tool shall build one bridge for each version of a crate, with every function that maps, so that calling another one builds nothing.
- [x] **RUST-010**: When a sealed crate panics, the call shall fail with a `RustError` named `Panic`, and the program shall carry on.
- [x] **RUST-011**: If a crate's import has `access Network`, or the crate does not compile to WebAssembly, then it shall run in a helper, and `lidra check` shall say why and that nothing holds it to its `access` lines.
- [x] **RUST-012**: When an import says `unsafe`, its functions shall be called directly in the program, and a panic shall still give a `RustError`.
- [x] **RUST-013**: `RustError` shall hold the words of the error and the name of its case or type, and an import's `error` line shall go by that name.
- [x] **RUST-014**: If Cargo or the `wasm32-wasip1` target is missing, then the check shall say how to install it.
- [x] **RUST-016**: The tool shall call `async` functions.
- [x] **RUST-017**: A program shall give functions of its own to a crate.
