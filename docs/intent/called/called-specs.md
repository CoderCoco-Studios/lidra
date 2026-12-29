# Lidra libraries called from other languages: specs

Design: [called-design.md](called-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred.

## Making a package

- [x] **CALLED-001**: When `lidra export` is given a file and one of `c`, `js`, `python`, `java`, `rust` or `go`, the tool shall check the file as `lidra build` does and write a package for that language beside it.
- [x] **CALLED-002**: The package shall be usable on a machine that has neither Lidra nor Clang.
- [x] **CALLED-003**: If no exported function of the library is given access or uses a library that may reach outside, then the JavaScript package shall hold one WebAssembly file that runs in Node and in browsers.
- [x] **CALLED-004**: If an exported function of the library is given access or uses a library that may reach outside, then the JavaScript package shall hold a native add-on for Node.
- [x] **CALLED-005**: `lidra check` shall say which of the two a library with an `exports js` line gets, and name the line that decides it.
- [x] **CALLED-006**: When `lidra export` runs on another system over the same folder, the tool shall add that system's native library, keep those that are there, and name each that is from another version of the library.
- [x] **CALLED-007**: Where `packages.lid` has `version` and `exports` lines, the package shall have that version and that name, and otherwise 0.1.0 and the module's name.
- [x] **CALLED-008**: Where `packages.lid` has an `exports` line for a language, `lidra check` shall refuse what cannot be exported to it.
- [x] **CALLED-009**: If an exported function cannot cross, then `lidra export` shall name the function, what is in the way and what to write instead.
- [x] **CALLED-010**: After writing a package, where its language is installed, the tool shall send awkward values of each exported type through the package and back, and fail if one differs.
- [x] **CALLED-011**: Where the package's language is not installed, the tool shall say that the package was not tried.
- [x] **CALLED-013**: If a package for Java is asked for and there is no JDK, then `lidra export` shall say how to install one.
- [x] **CALLED-014**: If `lidra export` runs on Windows, then the tool shall say that it does not work there yet.

## What is in it

- [x] **CALLED-020**: The package shall offer everything that stands after `export` in the file, and nothing else, under names in its language's style.
- [x] **CALLED-021**: In JavaScript and Python, a function of two or more inputs shall take them by name.
- [x] **CALLED-022**: The documentation of each function in the package shall have the goal it serves, the rules it keeps and the errors it can give, in the words of the Lidra file.
- [x] **CALLED-023**: The package shall have the types of its language for every input, result and error field.
- [x] **CALLED-024**: The package's documentation shall say what each import of the library may reach, and which runtime it needs on the machine.
- [x] **CALLED-025**: Where an input has a value to start from, a JavaScript or Python caller can leave it out, a Java caller all such inputs together, a Rust caller with `None` and a Go caller with `nil`.

## Values

- [x] **CALLED-030**: Each value of data that crosses into or out of an exported function shall arrive equal, or the call shall fail.
- [x] **CALLED-031**: If a value given to an exported function breaks a rule of its type, then the call shall fail with that rule's error before the function runs.
- [x] **CALLED-032**: If JavaScript or Python gives a value of the wrong kind, then the call shall throw a `TypeError` before the function runs.
- [x] **CALLED-033**: If an `Int` that JavaScript's `number` cannot hold exactly crosses to or from JavaScript, then the call shall throw a `RangeError`.
- [x] **CALLED-034**: What a caller changes in a value after a call shall not change what the library had, nor the other way round.

## Errors and bugs

- [x] **CALLED-040**: When an exported function fails, the call shall give the error in its language's way, with the error's values as fields and its words as the message.
- [x] **CALLED-041**: In Rust, a function with several errors shall give an `enum` that has exactly those.
- [x] **CALLED-042**: When a bug stops an exported function, the caller's program shall go on and be told the words of the bug in its language's way for bugs.
- [x] **CALLED-043**: After a call that ended with an error, a bug or an exception of the caller's, the next call shall work as if it had not been.
- [x] **CALLED-044**: When a call ends, however it ends, the library shall have given back all memory of that call.

## Access

- [x] **CALLED-050**: A function that is given access shall take it from its caller, who can give all of it or a limited part as in Lidra.
- [x] **CALLED-051**: In JavaScript, a function that is given access or uses a library that may reach outside shall give a promise, and Node shall go on with other work until it is kept.
- [x] **CALLED-052**: While a call from Python waits, Python's other threads shall go on.
- [x] **CALLED-055**: If the network is handed over and the system has no libcurl, then the call shall fail with a bug that says so.

## Functions given

- [x] **CALLED-060**: An exported function that takes a function of data shall take one of the caller's language and run it on the thread that made the call, one at a time.
- [x] **CALLED-061**: When a given function throws or panics, the library's call shall end and give the same exception or panic to the caller.
- [x] **CALLED-062**: While a given function runs, it shall be able to call the same library.

## Running inside another program

- [x] **CALLED-070**: Calls to one library from several threads shall run at the same time and give what they would give alone.
- [x] **CALLED-071**: Outside WebAssembly, an exported function shall allow 10,000 calls inside each other, however little room the calling thread has.
- [x] **CALLED-072**: The library shall leave the signals, folder and settings of the caller's program as they are, and start nothing before the first call.
- [x] **CALLED-073**: Several Lidra libraries shall work in one program.

## Later

- [D] **CALLED-080**: Another language shall call the actions of an `app`.
- [D] **CALLED-081**: An exported function shall give a function as its result.
- [D] **CALLED-082**: `lidra export` shall make a native package for a system other than its own.
