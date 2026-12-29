---
prefix: RACE
---
# Race Specs

Design: [race-design.md](race-design.md).

- [x] **RACE-001**: Where two tasks of a test can go on at one time, the tool shall run the test in the order of TOG-040 first, and then in up to 99 others, the same ones each time.
- [x] **RACE-002**: While a test tries an order, the program shall let another task go first before each use of a `Locked`, a queue, access or a library, and where a task waits, and nowhere else.
- [x] **RACE-003**: The tool shall take half the orders from those with the fewest changes of task, and half by chance from a fixed seed.
- [x] **RACE-004**: Where a test has 100 orders or fewer, the tool shall try each, and `lidra intent` shall say `every order` beside its rule.
- [x] **RACE-005**: When a test fails in one order, the tool shall look for one that fails with fewer changes of task, and show its steps with task, line and what is used, and the command that repeats it.
- [x] **RACE-006**: `lidra test <file> <words> --order <n>` shall run the tests named in that one order.
- [x] **RACE-007**: When a failure differs from what is expected only in the order of a list, the message shall say that the order of tasks decides it.
- [x] **RACE-010**: `lidra test --race` shall try 10,000 orders for each such test, or the number given with `--orders`, from a new seed each time.
- [x] **RACE-020**: Where a C library that is not sealed is built from source, `--race` shall run each test ten more times with the library built with ThreadSanitizer and in a helper, and a data race found shall fail the test. On Windows, which has no ThreadSanitizer, the library shall be listed as not watched.
- [x] **RACE-021**: Where any other native library that is not sealed is used on Linux, `--race` shall run it under Valgrind, and a data race reported shall be a warning, one for each library.
- [x] **RACE-022**: `--race` shall list each imported library as watched, needing no watching, or not watched and why, and name the package to install when a tool is missing.
- [D] **RACE-023**: Where a Go library that is not sealed is built from source, `--race` shall build it with `-race`, and a data race found shall fail the test.
- [x] **RACE-024**: While libraries are watched, calls of several tasks to a library whose import says `together` shall run at one moment.
