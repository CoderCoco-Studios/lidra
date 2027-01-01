# Programs as WebAssembly: specs

Design: [wasm-design.md](wasm-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred.

## Building

- [x] **WASM-001**: When `lidra build` is given `--wasm`, the tool shall write one `.wasm` file for WASI 0.1 beside the program.
- [x] **WASM-002**: When `lidra build` is given `--page`, the tool shall write a folder of plain files that any web host can give out.
- [x] **WASM-003**: When `lidra run` is given `--on web`, the tool shall build that folder and show it from this machine.
- [x] **WASM-004**: `lidra check` shall say whether the program can be built as each, and name the line that rules one out.
- [x] **WASM-005**: If a program that cannot be built so is built or run so, then the tool shall refuse and name the line and what it needs.
- [x] **WASM-006**: Where `project.lid` says `builds page` or `builds wasm`, `lidra check` shall refuse a program that cannot be.
- [x] **WASM-007**: If what the build needs is missing, then the tool shall give the command that installs it.

## The same results

- [x] **WASM-010**: A program built for WebAssembly shall give the same values, errors and words as the native one.
- [x] **WASM-011**: When a bug ends a program for the command line, the program shall say what the native one says and end with the same code.
- [x] **WASM-012**: When `lidra test` is given `--wasm`, the tool shall also run each test as WebAssembly and report each whose result differs, except a test that uses what WebAssembly does not have, which it counts.

## In a page

- [x] **WASM-020**: The page shall draw the program's screen with no other program running.
- [x] **WASM-021**: The page shall answer the person while the program works.
- [x] **WASM-022**: In a page, tasks that wait shall wait at the same time, and a `Queue`, jobs beside a screen and time limits shall work.
- [x] **WASM-023**: In a page, `system.Files` shall be a folder that the browser keeps for that page and no other site can read.
- [x] **WASM-024**: In a page, `system.Network` shall reach what its limits allow, and a site that refuses pages shall give a network error that says so.
- [x] **WASM-025**: If the browser cannot suspend a call, then the page shall say which browsers can.
- [x] **WASM-026**: When a bug ends the program, the page shall show its words.
- [x] **WASM-027**: The page shall load only its own files, and ask only the sites that the program's `system.Network` allows.

## For the command line

- [x] **WASM-030**: In a program built with `--wasm`, the tasks of a block shall run one after the other, in the order of the code.
- [x] **WASM-031**: In a program built with `--wasm`, `system.Files` shall reach only the folders that the host gives.

## Libraries

- [x] **WASM-040**: A program built for WebAssembly shall have its C, Rust and Go libraries sealed inside, and a crash in one shall give an error.
- [x] **WASM-041**: Where an import of Rust or Go says `unsafe`, the tool shall seal the library in WebAssembly all the same and say so.
- [D] **WASM-043**: A program built with `--wasm` shall reach the network.
