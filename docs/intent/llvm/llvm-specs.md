# Straight to LLVM: specs

Design: [llvm-design.md](llvm-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred.

## Nothing to install

- [x] **LLVM-001**: The tool shall check, test, run and build a program without C, Rust or Go libraries on a machine that has no Clang, C compiler, linker or SDK.
- [x] **LLVM-002**: Where a program imports a C, Rust or Go library and Clang is missing, `lidra check` shall name the import and give the command that installs Clang.
- [x] **LLVM-003**: If LLVM ends without an answer, then the tool shall say that this is a fault in Lidra, and end with an error of its own.
- [x] **LLVM-004**: A program built on Linux shall run on every Linux of the same processor whose glibc is 2.34 or later.
- [x] **LLVM-005**: A tool with LLVM inside, and what it builds without `--debug`, shall not name a folder of the machine that built the tool.

## Programs through LLVM

- [x] **LLVM-010**: A program shall be made from its steps through LLVM alone, with its runtime as the only part that was ever C.
- [x] **LLVM-012**: The tool shall build `.wasm` files and pages from the same steps as native programs.
- [x] **LLVM-013**: No program of the speed trial shall run more than 10% slower than the same program built through C was.
- [x] **LLVM-014**: If a call to the runtime does not fit the runtime's function, then the tool shall refuse to build.

## Quick to build

- [x] **LLVM-020**: The tool shall not compile the runtime when it builds a program.
- [x] **LLVM-021**: Once `calculator_screen` is read and checked, building its tests shall take at most a quarter of the time that a build through C took on the same machine, and building the program at most a quarter.

## Finding a mistake

- [x] **LLVM-030**: When a debugger stops a program that `lidra run` or `lidra test` started, it shall show the Lidra file, line and function.
- [x] **LLVM-031**: In a program built for tests, with `--debug`, by `lidra debug`, or on Linux by a `lidra run` that a debugger started, the debugger shall show numbers, `Bool` and `Text` by their Lidra names and values, and say of a `Text` that the function used for the last time that it did.
- [x] **LLVM-032**: When `lidra build` is given `--debug`, the program shall hold the same; otherwise it shall not.
- [x] **LLVM-033**: Where a debugger has Lidra's views, it shall write records, types with cases, lists, maps, sets, options and `Decimal` as Lidra writes them, such as `[Item(name: "Tea", price: 2.5)]`.
- [x] **LLVM-034**: `lidra debug` shall build a program as for tests and run it, with the words after the file's name, in GDB or LLDB with those views, or in the one that `LIDRA_DEBUGGER` names. If none is installed, then the tool shall say how to install one.

## Calls that cost no depth

- [x] **LLVM-040**: When the last step of a `recursive` function is a call to a function of its circle, the call shall add nothing to the depth and use no call space, native and as WebAssembly.

## The compiler's own code

- [x] **LLVM-050**: A step shall hold no text in C or in LLVM's form.
- [x] **LLVM-051**: Only the code of an output shall know what that output is.

## Later

- [D] **LLVM-060**: The tool shall build a program for another system than the one it runs on.
