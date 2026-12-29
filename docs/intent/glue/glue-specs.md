# Functions given to Go and Rust, and Rust calls that wait: specs

Design: [glue-design.md](glue-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred.

## Giving a function

- [x] **GLUE-001**: Where a Go or Rust function takes a function whose inputs and result map, its shape shall have `fn(A) -> B` there.
- [x] **GLUE-002**: Where a Rust function takes a trait of its crate that every function of one form has, the typings shall offer a second form that takes that function.
- [x] **GLUE-003**: When a program gives a function to a Go or Rust library, the library shall be able to call it as often as it likes while a call runs, sealed, in a helper and with `unsafe`.
- [x] **GLUE-004**: A library shall be able to call a function that it kept from an earlier call while a later call to it runs.
- [x] **GLUE-005**: Unless the import says `together`, the program shall run one function given to a library at a time.

## Failing inside

- [x] **GLUE-006**: When a given function fails and the library's own type for it can give an error, the library shall get an error.
- [x] **GLUE-007**: When that error comes out of the library's call, the call shall fail with the Lidra error itself.
- [x] **GLUE-008**: When a given function fails and the library's own type for it can give no error, the program shall stop the library's call and fail it with the Lidra error itself.
- [x] **GLUE-009**: When a sealed Rust crate was stopped, a later use of a value held from it shall fail and say that the crate was started afresh.

## Calling the library from inside

- [x] **GLUE-010**: While a library runs a given function, that function shall be able to call the same library.
- [x] **GLUE-011**: If a value that was only lent to a given function is used after the function returned, then the use shall fail with an error named `Ended`.
- [x] **GLUE-012**: If a given function uses a Rust value that the running call is changing, then the use shall fail with a `RustError` named `InUse`.
- [x] **GLUE-013**: When a sealed Go library waits for something that cannot come, the call shall fail with a `GoError` named `Deadlock`.

## Calls that wait

- [x] **GLUE-014**: An `async` Rust function shall have the shape of one that is not, and a call to it shall wait for its result.
- [x] **GLUE-015**: Where a crate uses Tokio, its `async` functions shall run on that Tokio, and otherwise on a loop that Lidra brings.
- [x] **GLUE-016**: What drives `async` functions shall last as long as the library runs.
- [x] **GLUE-017**: Where an import says `together`, several `async` calls shall wait at the same time.

## Only where needed

- [x] **GLUE-018**: The bridge of a library shall have glue only for the functions that the program calls with one of its own, and for the `async` functions that it calls.
- [x] **GLUE-019**: A program that uses no glue shall build to the same library code as if Lidra had none to offer.
- [x] **GLUE-020**: When the tool writes glue, it shall name the library and the functions.
- [x] **GLUE-021**: `lidra guide` shall list the functions that would need glue, whether the program calls them or not.
- [x] **GLUE-022**: When a program gives a function to a sort in a helper, `lidra check` shall warn that each comparison crosses to it.
- [x] **GLUE-025**: When a bug or a stop ends a given function, the program shall take the whole answer of the library's call before the bug or the stop goes on, and what the program holds of a library in Go, in a helper or with `unsafe` shall stay usable.
- [D] **GLUE-024**: A program shall fill an interface of Go or a trait of Rust.
