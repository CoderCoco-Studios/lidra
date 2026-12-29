---
prefix: LIB
---
# Libraries Specs

- [x] **LIB-001**: The program shall run each library in another language sealed or in a helper process, unless its import says `unsafe`.
- [x] **LIB-002**: When a library crashes during a call, or its helper has ended since the last one, the call shall fail with that language's kind of `ExternalError`, and the next call shall get a fresh library.
- [x] **LIB-003**: The program shall not repeat a call during which a library crashed.
- [x] **LIB-004**: If a handle was made by a library that has crashed since, then a call using it shall fail with that language's kind of `ExternalError`, named `LibraryRestarted`.
- [x] **LIB-005**: Where an import says `unsafe`, the program shall call that library natively inside its own process.
- [x] **LIB-006**: If an import says `unsafe` without a reason, then the checker shall reject it.
- [x] **LIB-007**: If a JavaScript or Python import says `unsafe`, then the checker shall reject it.
- [ ] **LIB-008**: If a program uses a library function that works neither sealed nor from a helper and its import does not say `unsafe`, then the checker shall reject it, naming the function and the reason, and shall not change how the library runs.
- [x] **LIB-009**: `lidra intent` shall list every `unsafe` import with its reason.
- [x] **LIB-010**: Where a C library compiles to WebAssembly and its import does not say `unsafe`, the tool shall seal it into the program.
- [x] **LIB-011**: Where a native library cannot be sealed, the program shall run it in a helper, and `lidra check` shall say why.
- [x] **LIB-012**: `lidra check` shall say for each imported library where it runs.
- [x] **LIB-013**: If a library that the lock lists as sealed can no longer be, then the checker shall reject the program, saying why and how to accept a helper.
- [x] **LIB-014**: If a sealed library reaches for something that its import's `access` does not list, then the call shall fail, naming the `access` line to add.
- [x] **LIB-015**: When `main` begins, a program that can reach a call to a library that needs a runtime (Node, Python or the JVM) shall start that runtime and load those libraries in the background, and `main` shall not wait for them.
- [x] **LIB-016**: When a program ends, it shall stop every helper it started, also one that is still starting.
- [x] **LIB-017**: The tool shall build a sealed library once for each version of it, and use that again.
- [ ] **LIB-018**: The tool shall find a native library as `.so` on Linux, `.dylib` on macOS and `.dll` on Windows from the same import.
- [x] **LIB-019**: Where a C input or result is a `long`, the program shall carry it as an `Int`, and the call shall fail if the number does not fit a `long` where the library runs. A sealed library's has 32 bits.
- [ ] **LIB-020**: On Windows, the program shall load a DLL by its full path, and shall not look for it in the folder it was started from.
- [ ] **LIB-021**: On Windows, `lidra build` shall put each DLL that the program needs and Windows does not have beside the program.
- [x] **LIB-022**: When a call to a sealed library is to stop, the program shall stop it, also inside a loop or a wait, and the next call shall get a fresh library.
- [x] **LIB-023**: Where the tools that seal a library are not installed, the program shall run it in a helper, and `lidra check` shall say how to install them.
- [x] **LIB-024**: Where a Rust or Go library compiles to WebAssembly and its import does not say `unsafe`, the tool shall seal it into the program.
- [x] **LIB-025**: Where a sealed library is over 3 MB of WebAssembly, the tool shall make it run fast only for `lidra build` and `lidra speed`, and shall otherwise have it ready as soon as it can.
