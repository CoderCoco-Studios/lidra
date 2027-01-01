---
prefix: TEST
---
# Testing Specs

Design: [testing-design.md](testing-design.md). "Reject" means report a problem and not run the program.

## Tests files

- [x] **TEST-001**: When a program is checked, the tool shall read `<name>.tests.lid` beside each of its files `<name>.lid`, and count the tests in it as that file's.
- [x] **TEST-002**: If a file that ends in `.tests.lid` does not start with `tests for` and the name of the module or app beside it, then the checker shall reject it and give the right name.
- [x] **TEST-003**: The checker shall let a tests file use every name of its program's file without importing it.
- [x] **TEST-004**: If `mock`, `step`, `swap`, `test fn` or `main.start` stands outside a tests file, then the checker shall reject it.
- [x] **TEST-005**: The checker shall let a tests file import an exported mock or `test fn` with `from tests Name`, and reject such an import in any other file.
- [x] **TEST-006**: A built program shall hold nothing from a tests file.

## Steps and checks

- [x] **TEST-010**: The tool shall count a test as passed when every line in it that gives a `Bool`, in a step or not, is true. A `Bool` line inside an `if` or a loop counts each time it is reached.
- [x] **TEST-011**: If a test has no line that gives a `Bool`, then the checker shall reject it.
- [x] **TEST-012**: When a check fails, the tool shall not run the rest of that test.
- [x] **TEST-013**: The checker shall let a name made in a step be used in the steps after it.
- [x] **TEST-014**: When a test with steps fails, the message shall list the steps in order as `ok`, `failed` or `not run`.
- [x] **TEST-015**: When a test that started `main` fails, the message shall show what was on its screen or last printed, and what each mock service and library was asked.

## Running the whole program

- [x] **TEST-020**: `main.start` shall run the program's `main` with the accesses given by name, and an empty mock for each other access it asks for.
- [x] **TEST-021**: When `do`, `ask` or `start` is called, the test shall go on only when every task of the program has ended or waits, under TOG-040, TOG-041 and VIEW-074.
- [x] **TEST-022**: If a step names something that is not there, then the test shall fail and show what is.
- [x] **TEST-023**: `do(Say(line))` shall type a line in the terminal, and `do(Wait(time))` shall let that much mock time pass.
- [x] **TEST-024**: `ask(request)` shall give the `Answer` of a program that serves on its mock `system.Network`.
- [x] **TEST-025**: When `close` has been called, a later `main.start` with the same `system.Files` shall find what the first left there.
- [x] **TEST-026**: `ended()` shall give `None` while the program runs, and after that its exit code and the words it wrote to standard error.

## Mock services

- [x] **TEST-030**: When a program asks a `system.Network` made with `services:` for an address under a service's `at`, the network shall run that service's `answer` with the request and give its `Answer`.
- [x] **TEST-031**: A mock shall keep its states from one action to the next, run its actions one at a time, and start afresh each time one is made.
- [x] **TEST-032**: If a test gives a value to a mock's state, then the checker shall reject it.
- [x] **TEST-033**: If an action of a mock gives back an error, then the test shall fail and show the request or call.
- [x] **TEST-034**: After `becomes(trouble)`, a mock shall behave as the design's table says until the next `becomes`.
- [x] **TEST-035**: `for any` over `Trouble` shall try every case, with `Slow` by 1 second, 30 seconds and 5 minutes.

## Recordings

- [x] **TEST-040**: `lidra record <file> <name>` shall run the tests that use the recording of that name with its real address, and write each request and answer in order to `recordings/<name>.json`.
- [x] **TEST-041**: The tool shall reach a real service from a test under `lidra record` only.
- [x] **TEST-042**: When a request is not in the recording, the test shall fail and show the request and the `lidra record` command.
- [x] **TEST-043**: The tool shall put an environment variable listed in `keys` into a request only as it leaves, and shall write its name in place of its value wherever the value appears.
- [x] **TEST-044**: The tool shall never write a cookie or an `authorization` header to a recording.
- [x] **TEST-045**: Where a mock says `like`, the checker shall ask a new one each recorded request in order, and reject it when a status, a field or a kind of value differs, naming which.

## Mock libraries

- [x] **TEST-050**: If a function of a library's mock is not in the library's typings file, or differs from its shape, then the checker shall reject it and show the shape.
- [x] **TEST-051**: When a test calls a function that the mock lacks, the test shall fail and name it, unless the function gives a held value, which the mock shall make.
- [x] **TEST-052**: After `swap <language> "<library>" with <mock>`, each call to that library shall go to the mock until the test ends.
- [x] **TEST-053**: Where every test that reaches a library swaps it, the tool shall not start that library's engine for the tests.
- [x] **TEST-054**: If a test can reach a library whose `access` includes the network, and neither swaps it nor finds `test real` with a reason on the import, then the checker shall reject the test and show both ways out.

## Swapped functions

- [x] **TEST-060**: After `swap <function> with <function value> "why"`, each call to that function shall run the new one until the test ends, in every task.
- [x] **TEST-061**: If the new function's inputs, result or errors differ from the first's, or the reason is missing, then the checker shall reject the swap.
- [x] **TEST-062**: If a test named for a rule or choice swaps a function that keeps it, or swaps a library to prove a rule of its import, then the checker shall reject it.
- [x] **TEST-063**: If a swapped function is used to work out a `const` outside a function, then the checker shall reject the swap.

## What is listed

- [x] **TEST-070**: `lidra intent` shall list under each rule the mocks and swaps that its tests use, with each swap's reason, each recording's date, and `from memory` for a service held to none.
- [x] **TEST-071**: The fingerprint of a test shall include the mocks, recordings and typings files it uses.
