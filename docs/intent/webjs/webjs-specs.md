# JavaScript libraries in WebAssembly programs: specs

Design: [webjs-design.md](webjs-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred.

## Which libraries fit

- [x] **WEBJS-001**: `lidra check` shall find out whether each JavaScript library that a program can reach fits a page, by putting it together and loading it without Node, where nothing else keeps the program out of one.
- [x] **WEBJS-002**: Where a library does not fit, the tool shall name the import and what the library needs.
- [x] **WEBJS-003**: Where a package offers other files for browsers, the tool shall take those.
- [x] **WEBJS-004**: When a call asks for something that is not there, the call shall give a `JSError` that says what.
- [x] **WEBJS-005**: `lidra test --wasm` shall run the tests with the libraries as a page has them, and shall count apart each test whose library does not fit one or needs a newer Node to be waited for.
- [x] **WEBJS-006**: A JavaScript file beside the program shall fit a page and run there as a package does, with the files and packages that it uses.

## Running

- [x] **WEBJS-010**: A call shall give the same value, error and types as in a native program.
- [x] **WEBJS-011**: In a page, when a call gives a promise, the call shall wait for it, and other tasks shall go on.
- [x] **WEBJS-012**: If a function given to a library would have to wait, then the call shall give a `JSError` that says so.
- [x] **WEBJS-013**: A program built with `--wasm` shall hold each JavaScript library that a reachable call needs, compiled to WebAssembly, and shall hold no JavaScript engine.

## Access

- [x] **WEBJS-020**: In a page, where no import of a JavaScript library lists `system.Network`, a library shall find no way to ask a site.
- [x] **WEBJS-021**: Where an import lists `system.Files` or `system.Programs`, the tool shall say that the program cannot be built for a page.
- [x] **WEBJS-022**: Where no import of a library lists `Browser`, the library shall not run on the page.

## On the page

- [x] **WEBJS-030**: Where an import lists `access Browser`, its library shall run on the page, and a call shall wait for its answer while other tasks go on.
- [x] **WEBJS-031**: The checker shall accept `from js "browser:path"` only with `access Browser`, and shall take its types from TypeScript's declarations of the browser.
- [x] **WEBJS-032**: When such a call gives an object that is not plain data, the program shall hold it, and calls on it shall run on the page.
- [x] **WEBJS-033**: If a function that gives a value is handed to a library with `access Browser`, then the checker shall reject it and say why.
- [x] **WEBJS-034**: If a program with such an import has no `system.Screen`, then the checker shall reject the import.
- [x] **WEBJS-035**: If no browser draws the `system.Screen`, then such a call shall give a `JSError` that says so.
- [x] **WEBJS-036**: Such calls shall work the same in a native program whose `system.Screen` is a page as in a program built with `--page`.

## In a file for the command line

- [x] **WEBJS-040**: If a library cannot be compiled or does not start, then `lidra check` shall name the import and what it needs.
- [x] **WEBJS-041**: `lidra test --wasm` shall run the tests with the compiled libraries where the program is one for the command line.
- [x] **WEBJS-042**: When a program calls a library many times, the memory of values that nothing holds any more shall be used again.
- [x] **WEBJS-043**: If a program calls a compiled library and no test of it does, then `lidra check` shall advise one.
