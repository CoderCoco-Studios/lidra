# Access specs

Design: [access-design.md](access-design.md). "Reject" means report a problem and not
run the program.

## Access

- [x] **ACCESS-001**: The checker shall accept `system.Terminal`, `system.Screen`, `system.Files`, `system.Network`, `system.Clock`, `system.Random`, `system.Settings`, `system.Programs` and `system.Agents` wherever a type can stand, without an import.
- [x] **ACCESS-002**: If an access is written without `system.`, and the program has no type of that name, then the checker shall reject it and show it with `system.`.
- [x] **ACCESS-003**: If a program gives the name `system` to anything of its own, then the checker shall reject it.
- [x] **ACCESS-004**: If `main` asks for something that is not an access, then the message shall list every access in `system`.
- [x] **ACCESS-005**: When `lidra guide system` is used, the tool shall list everything in `system`, each with what it is for.

## How a program ends

- [x] **ACCESS-006**: If `main` lists errors after `fails`, or has a call that can fail and is not handled, then the checker shall reject it and show a `match` with `system.exit`.
- [x] **ACCESS-007**: When `system.exit(code, saying: words)` runs, the program shall stop its other tasks, close what each open `with` named, write out what was printed, write the words, if given, to standard error, and end with that exit code.
- [x] **ACCESS-008**: The checker shall accept `exits` with codes and ranges after the result and `fails` of a function, `main` included.
- [x] **ACCESS-009**: If a function can end the program with a code that it does not list, by itself, through a call or through a function value that it makes or names, then the checker shall reject it and show the line with the code.
- [x] **ACCESS-010**: If a function lists a code that it can never end the program with, then the checker shall reject it.
- [x] **ACCESS-011**: The checker shall accept `system.exit` wherever a value is expected.
- [x] **ACCESS-012**: If a code in `system.exit` or `exits` is written as a number that is not from 0 to 125, then the checker shall reject it.
- [x] **ACCESS-013**: If a code is worked out while running, then the checker shall ask for a range after `exits`; if the code is outside that range, that is a bug.
- [x] **ACCESS-014**: If an `action`, a `view`, a fixed value or a rule can exit, then the checker shall reject it.
- [x] **ACCESS-015**: While tasks of a `together` block run, an exit in one shall end the program only if no task before it in the code failed or exited.
- [x] **ACCESS-016**: When `test call exits code` runs, the test shall pass if the call ends the program with that code. If any other test meets an exit, then it shall fail and show the code and the words.
- [x] **ACCESS-017**: If an exported function of a library can exit, then `lidra export` shall refuse it.
