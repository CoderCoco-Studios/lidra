# Access specs

Design: [access-design.md](access-design.md). "Reject" means report a problem and not
run the program.

## Access

- [ ] **ACCESS-001**: The checker shall accept `system.Terminal`, `system.Screen`, `system.Files`, `system.Network`, `system.Clock`, `system.Random`, `system.Settings`, `system.Programs` and `system.Agents` wherever a type can stand, without an import.
- [ ] **ACCESS-002**: If an access is written without `system.`, and the program has no type of that name, then the checker shall reject it and show it with `system.`.
- [ ] **ACCESS-003**: If a program gives the name `system` to anything of its own, then the checker shall reject it.
- [ ] **ACCESS-004**: If `main` asks for something that is not an access, then the message shall list every access in `system`.
- [ ] **ACCESS-005**: When `lidra guide system` is used, the tool shall list everything in `system`, each with what it is for.

## How a program ends

- [ ] **ACCESS-006**: If `main` lists errors after `fails`, or has a call that can fail and is not handled, then the checker shall reject it and show a `match` with `system.exit`.
- [ ] **ACCESS-007**: When `system.exit(code, saying: words)` runs, the program shall close what each open `with` named, write out what was printed, write the words, if given, to standard error, and end with that exit code.
- [ ] **ACCESS-008**: If `system.exit` stands outside `main`, or in a function value or a `together` block in it, then the checker shall reject it.
- [ ] **ACCESS-009**: The checker shall accept `system.exit` wherever a value is expected.
- [ ] **ACCESS-010**: If the code given to `system.exit` is written as a number that is not from 0 to 125, then the checker shall reject it; if it is worked out while running, that is a bug.
