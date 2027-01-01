# Structure specs

Design: [structure-design.md](structure-design.md). "Reject" means report a
problem and not run the program. All are in phase 3.

## Files

- [x] **STR-001**: The tool shall treat as one program the file it is given and every file that one imports, directly or through others, finding the module `WordCount` in `word_count.lid` in the same folder.
- [x] **STR-002**: If a file's `module` or `app` name does not match its file name, then the checker shall reject it and show the name the file should have.
- [x] **STR-003**: If an import stands before the `module` or `app` line, or after any function, type, error, `const`, action or test, then the checker shall reject it.
- [x] **STR-004**: If a file imports a name that the other file does not hold, or holds without `export`, then the checker shall reject it.
- [x] **STR-005**: If `export` stands before anything but a function, view, type, error or `const` outside a function, then the checker shall reject it.
- [x] **STR-006**: When a type is imported, the checker shall let the file use its cases and fields without importing them. If a file uses a case of a type that it neither declares nor imports, then the checker shall reject it and show the import.
- [x] **STR-007**: When an import gives a name another with `as`, the checker shall know it in that file by the new name only.
- [x] **STR-008**: If two imported names, or an imported name and one the file declares, are the same, then the checker shall reject the later and suggest `as`.
- [x] **STR-009**: If nothing in a file uses a name it imports, then the checker shall reject the import.
- [x] **STR-072**: The checker shall know a function that Lidra's own library does not offer as unknown outside the library, and let a file use its name.
- [x] **STR-073**: Where a file declares or imports a name of the standard library, the name shall mean the file's own there, except for the few that VAL-002 lists, which the checker shall reject.
- [x] **STR-010**: If files import each other in a circle, then the checker shall reject them and name the files of the circle.
- [x] **STR-011**: If the files of one program hold more than one `main`, then the checker shall reject the later.

## Names

- [x] **STR-015**: If a parameter, `const`, `var`, or name made by a pattern or loop repeats a name that can already be used at that place (another of these, a function or `const` of the file, an imported name, or a state), then the checker shall reject it and name the line of the first.
- [x] **STR-016**: If a parameter, a `const` or `var` inside a function, or a name made by a pattern or loop is never used, then the checker shall reject it and suggest `_`.
- [x] **STR-017**: The checker shall accept `_` in place of any such name, any number of times, and reject a use of `_` as a value.

## Reasons across files

- [x] **STR-020**: If a `module` or `app` line is `in` a module that the folder has no file for, or the modules so joined form a circle, then the checker shall reject it.
- [x] **STR-022**: The checker shall accept `Module.name` after `keeps` or `test` for a rule or choice of a module above the file's own, and reject it for any other module.
- [x] **STR-023**: When a problem is in a call to an imported function that keeps a rule or choice, the message shall show that reason.
- [x] **STR-024**: `lidra intent` shall print each module or app by that word, its name and its goal, if it has one, and under it those that are `in` it.
- [x] **STR-025**: When a module that holds nothing but its reasons is checked or tested, the tool shall take in every module in the folder that is under it.

## Fixed values

- [x] **STR-030**: If working out a `const` outside a function takes more than ten million loop turns and calls together, then the build shall fail and say so.
- [x] **STR-031**: The checker shall let a `const` exported by one file be imported and used by another.

## Reasons beside the code

- [x] **STR-080**: The checker shall accept, on lines after the first line of an `fn`, `action`, `view` or `type`, one `goal` with only its reason, then `rule` and `choice` lines, before `keeps`, `ends` and `untested`. A type made of one other type shall take only `choice` lines, after its reason.
- [x] **STR-081**: The checker shall accept `choice` lines after a `const`, `var` or `state`, and shall reject a `goal` or `rule` there with a message that says where it goes.
- [x] **STR-082**: The tool shall treat a function or type as keeping each rule and choice that stands on it.
- [x] **STR-083**: If other code `keeps` a reason that stands on something, then the checker shall say to move it to the top of the file.
- [x] **STR-084**: If two reasons of a file share a name, wherever they stand, then the checker shall reject the later one.
- [x] **STR-085**: A `test` shall prove a rule or choice that stands on something by its name, and the tool shall treat a rule there without a test like one at the top of a file.
- [x] **STR-086**: `lidra intent` shall print, under the module or app of the file, each thing that has reasons of its own with those reasons, and shall not list a choice on a value as unproved.
- [x] **STR-087**: When a problem is in a function or type that has a goal, or in a call to an imported one, the message shall show that goal.
- [x] **STR-088**: If a tests file has a reason on something, then the checker shall reject it.

## The app

- [x] **STR-040**: If the files of one program hold more than one `app`, or a file imports a name from the file that holds the `app`, then the checker shall reject it.
- [x] **STR-041**: The checker shall accept the app's name as the type of its whole state, the name with `()` as its starting state, and the name with named states as that state with those values in place of their starting ones.
- [x] **STR-042**: `state.after(action)` shall give the state the action leaves when it runs on `state`, or give back the action's error, and shall leave `state` as it was.
- [x] **STR-043**: The checker shall treat `after` as able to fail with every error that any action of the app lists.
- [x] **STR-044**: When `terminal.run` is given `start`, the app shall begin with that state in place of its starting one.
- [x] **STR-045**: When `terminal.run` is given `save` and an action ends without an error, the program shall call `save` with the new state before printing.
- [x] **STR-046**: When `save` gives back an error, the program shall print the error's words and the state shall be what it was before the action.

## What a program may touch

- [x] **STR-050**: If code outside a test makes an access by `mock`, then the checker shall reject it.
- [x] **STR-051**: When code uses a `system.Files` made by `inside(folder)` to reach a file outside that folder, the call shall fail.
- [x] **STR-070**: When code uses a `system.Network` made by `only(address)` to reach another address, the call shall fail.
- [x] **STR-052**: Where every parameter of a function is data and it reaches no library in another language, the tool shall count its result as fixed by its values when it decides which tests to run again.

## Proof

- [x] **STR-060**: The checker shall count `test condition` as passed when the condition is true.
- [x] **STR-061**: The checker shall count `test call fails Error(values)` as passed when the call gives back an error equal to the one written.
- [x] **STR-062**: The checker shall count `test { ... }` as passed when its last line is true. If the last line is not a `Bool`, then the checker shall reject the test.
- [x] **STR-063**: The checker shall count `test after [actions] condition` as passed when the condition, which may use any state by its name, is true once the actions have run in order from the starting state.
- [x] **STR-064**: When `test for any name: Type { ... }` runs, the tool shall try 100 values for each name, among them an empty text or collection, 0, and the largest and smallest numbers of a whole-number type, and count the test as passed when the last line is true for all.
- [x] **STR-065**: Every value tried for a named type or record with rules shall keep those rules.
- [x] **STR-066**: Where a name in `for any` is followed by `in` and a range or list, the tool shall take its values from there.
- [x] **STR-067**: The tool shall try the same values each time the same test runs.
- [x] **STR-068**: When a `for any` test fails, the tool shall show the failing values, and shall first look for simpler ones that still fail and show those instead.
- [x] **STR-069**: A `typing` test shall run `main` with mock access of every kind it asks for: no files, no command-line words, and a clock that moves only when every task waits.
- [x] **STR-071**: A `typing` test shall give `main` a `system.Network` that reaches no other machine.
