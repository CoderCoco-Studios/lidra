---
prefix: TESTLIB
---
# Testing Library Specs

Design: [testlib-design.md](testlib-design.md).

- [x] **TESTLIB-001**: `Type.mock(...)` shall give a value of any type of data, with the fields given and plain ones for the rest, keeping every rule of the type, and the same each time.
- [x] **TESTLIB-002**: If `Type.mock` stands outside a tests file, then the checker shall reject it.
- [x] **TESTLIB-003**: If no plain value that keeps a type's rules is found, then the test shall fail and name the rule and the field to give.
- [x] **TESTLIB-010**: `saved(name)` shall give the text of `saved/<name>.txt` beside the program, and a comparison with it that fails shall show the lines that differ.
- [x] **TESTLIB-011**: `lidra test --save <name>` shall write that one result, and no other command shall write one.
- [x] **TESTLIB-012**: When a saved result is missing, the test shall fail and show the command that writes it.
- [x] **TESTLIB-013**: The fingerprint of a test shall include the saved results it uses.
- [x] **TESTLIB-020**: `lidra speed` shall build each `speed` as a finished program is built, run it until its middle time settles or ten seconds have passed, and print that time, its spread and those of the last run on this machine.
- [x] **TESTLIB-021**: No command but `lidra speed` shall run a `speed`.
- [x] **TESTLIB-030**: When a test says `skipped`, the tool shall check it, not run it, list it with its reason, and treat its rule as one without a test. If the reason is missing, then the checker shall reject it.
- [x] **TESTLIB-040**: When `lidra test` is given words after the file, the tool shall run only the tests named for a rule or choice of that name, or whose first line holds the words, and say how many it left out.
- [x] **TESTLIB-041**: While `lidra test --watch` runs, the tool shall run the tests that a saved change affects.
- [x] **TESTLIB-042**: `lidra test --tries <n>` shall try `n` values for each `for any`, starting from a new seed, and a failure shall print the seed and the command that repeats it.
- [x] **TESTLIB-043**: `lidra test --junit <file>` shall write the results in the JUnit XML format.
- [x] **TESTLIB-044**: If a test runs for more than ten seconds of real time, or the time given with `--limit`, then the tool shall stop it and fail it as stuck.
