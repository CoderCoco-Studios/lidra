---
prefix: CLIB
---
# C libraries Specs

## Shapes

- [x] **CLIB-001**: The tool shall read a library's functions and types from its header with Clang.
- [x] **CLIB-002**: Where a function's result is an `int`, the checker shall ask for `fails unless`, `fails if` or a result type, unless the shape gives one.
- [x] **CLIB-003**: When a result is not among those after `fails unless`, or is among those after `fails if`, the call shall fail with `CError` holding that result as its code.
- [x] **CLIB-004**: Where a pointer to a pointer or to a number is an input, the checker shall ask whether it is filled in, unless the shape says.
- [x] **CLIB-005**: The program shall give back what an `out` input was filled with as the call's result, and shall not take it at the call.
- [x] **CLIB-006**: The program shall copy text that comes back as `const char *` and leave the original, and the checker shall ask who frees any other text that comes back.
- [x] **CLIB-007**: Where an input of a shape has a fixed value, the program shall give that value and the call shall not take one.
- [x] **CLIB-008**: Where a shape has `out` with `Bytes` and an input that is `room`, the call shall take `room`, and give back only the bytes that the library says it used.
- [x] **CLIB-009**: When a call fails after filling in a handle, the program shall free that handle.
- [x] **CLIB-010**: If a program imports a function with any number of inputs, a union, a bit field or a macro with inputs, then the checker shall reject it and say to wrap it in a C file.
- [x] **CLIB-011**: Where a shape says `says` and a function, `CError` shall hold the text that the function gives as its message.
- [x] **CLIB-012**: Where a call that was given handles makes a new one, the program shall free the new one before those.

## Finding and running

- [x] **CLIB-020**: Where a package is `from system`, the tool shall find it by `pkg-config`, or by its name where `pkg-config` does not know it, and its header by the typings' `header` line or the library's name.
- [x] **CLIB-021**: Where an import names a `.h` or `.c` file, the tool shall take it from beside the program and build it with the program.
- [x] **CLIB-022**: If a shape does not fit the header, then the checker shall reject it at the shape's line, in Lidra's words.
- [x] **CLIB-023**: The program shall make one call at a time to a C library, unless its import says `together`.
- [x] **CLIB-024**: `lidra build` shall put the helper of each C library that runs in one beside the program.
- [x] **CLIB-025**: Where a C import that is not sealed has an `access` line, `lidra check` shall say that nothing holds the library to it.
- [x] **CLIB-026**: Where a C import says `together`, the program shall run that library in a helper or directly, and not sealed.
- [x] **CLIB-027**: Where a C library comes as source, the tool shall build every `.c` file at the top of its folder and in its `src`, apart from any with a `main`.

## Giving a C library a function

- [x] **CLIB-030**: Where an input of a C function is a function whose inputs and result map, its shape shall have `fn(A) -> B` there, with the inputs in C's order.
- [x] **CLIB-031**: Where a given function's shape has an input with a fixed value, the program's function shall not get that input.
- [x] **CLIB-032**: When a program gives a function to a C library, the library shall be able to call it while a call runs, sealed, in a helper and with `unsafe`.
- [x] **CLIB-033**: Where an input is a function, the checker shall ask whether the library keeps it, unless the shape says.
- [x] **CLIB-034**: Where a shape says `kept by` and an input or `library`, the program shall let go of the function when that input's value is freed, or when the library ends.
- [x] **CLIB-035**: When a given function fails and its shape has `fails if`, the library shall get that value, and the running call shall fail with the Lidra error itself.
- [x] **CLIB-036**: When a given function fails and its shape has no `fails if`, the program shall stop the library's call, start the library afresh, and fail the call with the Lidra error itself.
- [x] **CLIB-037**: If an `unsafe` import is given a function that can fail and whose shape has no `fails if`, then the checker shall reject it.
- [x] **CLIB-038**: If a library already holds 64 functions for one input, then a call that gives another shall fail and say so.
- [x] **CLIB-039**: If a library calls a function that the program has let go of, then the running call shall fail with a `CError` named `Ended`.
