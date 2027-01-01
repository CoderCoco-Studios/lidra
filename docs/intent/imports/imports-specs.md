---
prefix: IMP
---
# Imports Specs

## Shapes

- [x] **IMP-001**: When the program calls a function of a library that has no shape, and the library's own types answer every question about it, `lidra check` shall write the shape into the library's typings file, making the file if there is none.
- [x] **IMP-002**: A shape that the tool writes shall hold the inputs that the program's calls give and those the library requires, and no others.
- [x] **IMP-003**: When a call names an input that the library has and the shape does not, `lidra check` shall add it to the shape.
- [x] **IMP-004**: If a C header leaves something open, then the checker shall reject the call, naming the typings file, the function and what is open, and shall show lines that would answer it.
- [x] **IMP-005**: The checker shall accept a typings file, or a line in one, that was written by hand.
- [x] **IMP-006**: The checker shall check each call to a library against its shape, as it checks a call to a Lidra function.
- [x] **IMP-007**: When the version of a library or a shape has changed, `lidra check` shall compare them and reject a shape that the library's types contradict, unless it says `own` with a reason.
- [x] **IMP-008**: `lidra guide` with a language and a library's name shall print what the library offers as shapes, and with a function's name as well, that function's whole shape.
- [x] **IMP-009**: The tool shall put the lines of an import in the order `access` or `unsafe`, `error`, `rule`.
- [x] **IMP-049**: If an import is followed by `for` and a name, then the reader shall reject it with a message saying that an import serves the goal of its file.
- [x] **IMP-010**: The checker shall find a library's name for a Lidra name by the library's way of spelling, and shall use the text after a shape's name where one is given.
- [x] **IMP-011**: When a rule of an import has no passing test, the tool shall report it as it does any rule.
- [x] **IMP-012**: The tool shall look for a library's typings in `typings/<name>.<language>.types.lid` beside the program, and use that one file for every import of the library.
- [x] **IMP-013**: The tool shall never change or remove a shape that a typings file holds, apart from its layout, inputs that calls add, and lines marked `guess`.
- [x] **IMP-014**: If a line says `own` without a reason, or does not differ from the library's types, then the checker shall reject it.
- [x] **IMP-015**: If two imports of one library differ in `access` or `unsafe`, then the checker shall reject the later one.
- [x] **IMP-016**: When a file imports a held type, the checker shall let it use the functions declared for that type.
- [x] **IMP-017**: When a call does not fit a shape, the message shall show the shape.
- [x] **IMP-018**: If a file that starts with `typings for` has another name or place than its library's typings, or a file that ends in `.types.lid` does not start with `typings for`, then the checker shall reject it and give the right name.
- [x] **IMP-019**: Where a shape names types in `< >`, or `Any` in an input, each call shall say anew what they are.

## Values

- [x] **IMP-020**: When a value that comes back does not fit the shape, the call shall fail with that language's kind of `ExternalError`, whose message says where in the value and what was found.
- [x] **IMP-021**: The program shall ignore a field that a shape's record does not have, and read a missing one as `None` where its type allows.
- [x] **IMP-022**: The program shall leave out a field or an option that is `None`.
- [x] **IMP-023**: Where a shape has `type Name`, the program shall hold a value of it by a handle, and let `name.function(...)` call the functions declared for that type.
- [x] **IMP-024**: If a held type is kept in an app's state, compared, or written as JSON, then the checker shall reject it.
- [x] **IMP-025**: When the last holder of a value with `freed by` lets it go, the program shall call the function named there once.

## Functions given to a library

- [x] **IMP-030**: While a call to a library runs, the program shall run a Lidra function that the library was given each time the library calls it, and give the library its result.
- [x] **IMP-031**: When a Lidra function fails while a library calls it, the library shall see an error, and if the library lets that error through, the call shall fail with the Lidra error itself.
- [x] **IMP-032**: The program shall let a library call a function that it kept from an earlier call while a later call to it runs.
- [x] **IMP-033**: If a library calls a Lidra function while no call to it runs, then the library shall get an error and the Lidra function shall not run.

## Running

- [x] **IMP-040**: Tasks shall be able to call one library at the same time, and each shall get the result of its own call.
- [x] **IMP-041**: If a package that an import names has no line in `project.lid`, then the checker shall reject the import and show the `lidra add` command for it.
- [x] **IMP-042**: `lidra build` shall list what another machine needs in order to run the program.

## Forms, streams and files beside the program

- [x] **IMP-043**: Where a library's function has several forms, the tool shall write the shape of the first that fits the input names and types that the call gives.
- [x] **IMP-044**: If a program needs a second form of a function, then the check shall say so and show a line that gives it a name of its own.
- [x] **IMP-045**: The tool shall write an input that a library reads from as `Bytes`, and one that it writes to as `out`, whose content shall be the call's result.
- [x] **IMP-046**: The tool shall import a file in the library's language that stands beside the program, for C, Rust, Go, Python, Java and JavaScript, and it shall use the packages of its language that `project.lid` lists.
- [x] **IMP-047**: A package that such a file uses shall count as imported.
- [x] **IMP-048**: Where a held value of Python or Java came from another that has `freed by`, the helper shall call what frees the other only once the program has let go of both.
