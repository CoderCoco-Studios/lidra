# Go libraries: specs

Design: [go-design.md](go-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred.

## Types

- [x] **GO-001**: When a program imports from a Go package, the tool shall read the package's exported functions, methods and types with Go's own type checker.
- [x] **GO-002**: The tool shall map Go's types as the table in the design says, and shall write the shape with Go's own input names.
- [x] **GO-003**: When a Go function gives an error that is not `nil`, the call shall fail with a `GoError` that has its words and its name.
- [x] **GO-004**: If a Go function gives `nil` where its shape says a value, then the call shall fail, name the function and suggest `Option`.
- [x] **GO-005**: The tool shall leave a `context.Context` out of the shape and give one itself, and shall stop the call as a whole when its time is up.
- [x] **GO-006**: Where a function gives a value and a `bool` that has no name or is named `ok`, the shape shall say `Option`.
- [x] **GO-007**: An import's `error` line shall go by the name of an error value of the package, or by the error's type.
- [x] **GO-008**: Go's standard library shall need no line in `packages.lid`.

## Running

- [x] **GO-009**: The tool shall build one bridge for all Go packages of a program, with every function that maps, so that calling another one builds nothing.
- [x] **GO-010**: If the import of any Go package has `access Network` or `access Programs`, then all of the program's Go packages shall run in one helper, and `lidra check` shall name that import.
- [x] **GO-011**: When a Go library panics, sealed or in a helper, the call shall fail with a `GoError` and the program shall carry on.
- [x] **GO-012**: When an import says `unsafe`, its functions shall be called directly in the program, and a panic during a call shall still give a `GoError`.
- [x] **GO-013**: If Go is missing, then the check shall say how to install it.
- [D] **GO-014**: The tool shall pass channels, and hold values of generic types.
- [x] **GO-015**: Where Go packages of a program name the same type of another package, the typings shall say whose it is, and the program shall treat it as one type.
- [x] **GO-016**: Where a Go function takes any number of something that does not map, the shape shall leave it out, and the call shall give none.

## Generic functions

- [x] **GO-017**: Where a Go function has type parameters that a number, a `Text`, a `Bool` or a closed value satisfies, the shape shall have them as `<T>`.
- [x] **GO-018**: When a program calls a generic function, the bridge shall have it for the types of that call, and for no others.
- [x] **GO-019**: A value that is no number, `Text` or `Bool` shall pass through a generic function unchanged, and be equal in Go to a value that is equal in Lidra.
- [x] **GO-020**: If a generic function gives Go's empty value for a closed type, then the call shall fail and name the function.
- [x] **GO-021**: The tool shall map `iter.Seq` to `List` and `iter.Seq2` to `Map`.
- [x] **GO-022**: Where a Go function gives nothing and has one list among its inputs, the shape shall give that list as it is after the call.
