---
prefix: COVER
---
# Coverage Specs

Design: [coverage-design.md](coverage-design.md).

## Rules

- [x] **COVER-001**: If no test named for a rule runs a function that keeps it, then the tool shall treat the rule as one without a test, and name the function.
- [x] **COVER-002**: Where a rule has several functions that keep it, the tool shall name each that no test of the rule runs.

## Counting

- [x] **COVER-010**: When a test runs, the tool shall note which lines and which branches of the program it reached, and keep them with the test's fingerprint.
- [x] **COVER-011**: `lidra cover` shall give the same report whether a test was run or remembered.
- [x] **COVER-012**: The tool shall count as branches both sides of an `if`, with or without `else`, each case of a `match`, both outcomes of `else`, `and` and `or`, and a `try` that passes an error on and one that does not.
- [x] **COVER-013**: The tool shall not count tests, tests files, goals, imports, types, errors or typings files.
- [x] **COVER-014**: A built program shall hold no counters.

## Report

- [x] **COVER-020**: `lidra cover` shall print the share of rules proved, of lines run and of branches run, and list each place that was not run: first code that keeps a rule or choice, with its words, then other code.
- [x] **COVER-021**: Where no line of a function was run, the report shall name the function once in place of its lines.
- [x] **COVER-022**: `--changed` shall limit the report to lines that differ from the main branch.
- [x] **COVER-023**: `--lcov <file>` shall write the lines and branches in the LCOV format, and `--page` one HTML file that shows the code with each line's state in words as well as color.
- [x] **COVER-024**: When `lidra test` is given `--lines` or `--branches` and the share is lower, the tool shall say so, list what was not run, and exit with 1.
- [x] **COVER-025**: The tool shall leave a function marked `untested "why"` out of the shares and list it with its reason. If it has no reason, or the function keeps a rule, then the checker shall reject it.

## Breaking code on purpose

- [x] **COVER-030**: `lidra cover --break` shall change one line at a time in a copy, run the tests that reach it, and report the line, the change and the rule it keeps when they all pass.
- [x] **COVER-031**: The tool shall never write a changed line to the program's own files.
- [x] **COVER-032**: The tool shall try at most one change to a line, only where a test runs it, and without `--all` only in code that keeps a rule or choice or that differs from the main branch.
- [x] **COVER-033**: The tool shall not change looks, a drawing's measures or the words on a screen.
- [x] **COVER-034**: The tool shall not count a change that the checker rejects, and shall count one that never ends or stops with a bug as noticed.
