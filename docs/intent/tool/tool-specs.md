# Tool specs

Design: [tool-design.md](tool-design.md).

## Commands

- [x] **TOOL-001**: When `lidra check` is given a file with no problems whose tests all pass, the tool shall print the number of modules and apps, functions, actions if it is an app, and tests, say how many tests ran and how many were unchanged, and exit with 0.
- [x] **TOOL-002**: When `lidra run` is given such a file with a `main`, the tool shall run it natively, pass its output through unchanged, and exit with the program's own exit code.
- [x] **TOOL-003**: When `lidra build` makes a native program of such a file with a `main`, the tool shall write it beside the file, named without `.lid` (with `.exe` on Windows), that runs without `lidra` or Clang.
- [x] **TOOL-004**: If a file has any problem or failing test, then `lidra run` and `lidra build` shall report it, run or write no program, and exit with 1.
- [x] **TOOL-005**: If `lidra run` or `lidra build` is given a file with no `main`, then the tool shall say so and exit with 1.
- [x] **TOOL-006**: The tool shall leave behind no files other than a built program and the `.lidra` folder, whether or not it succeeds.
- [x] **TOOL-007**: When `lidra run` is given words after the file's name, the tool shall hand every one of them to the program unchanged, including one that starts with `--`, apart from `--on` and a layer straight after the name (TERM-003).

## Rules without a test

- [x] **TOOL-040**: When a rule has no test, `lidra run` and `lidra build` shall write a warning with the rule's place, name and reason to standard error every time, including when every test is remembered, and otherwise work as if it had one.
- [x] **TOOL-041**: When `lidra test` is given a file with no problems whose tests all pass and whose every rule has a test, the tool shall print what `lidra check` prints and exit with 0; `--all` shall run every test.
- [x] **TOOL-042**: If a rule has no test, then `lidra test` shall report each such rule as a problem and exit with 1, after running the tests and reporting any that fail.

## Remembered tests

- [x] **TOOL-030**: When a test passes, the tool shall remember it under a fingerprint of the test, every function it reaches, and the version of Lidra.
- [x] **TOOL-031**: When a test's fingerprint matches a remembered pass, `lidra check`, `lidra test`, `lidra run` and `lidra build` shall count it as passed without running it.
- [x] **TOOL-032**: When `lidra check --all` is used, the tool shall run every test.
- [x] **TOOL-033**: The tool shall never remember a failing test as passed, and shall run it again on every command until it passes.
- [x] **TOOL-034**: If the `.lidra` folder is missing, damaged or cannot be written, then the tool shall run the tests it cannot account for and carry on.
- [D] **TOOL-035**: Where a test reaches a library in another language, the fingerprint shall include that library's version.
- [x] **TOOL-036**: A built program shall contain no tests and run none.

## Messages

- [x] **TOOL-010**: The tool shall start each problem in a Lidra file with the file name, line number, position in the line and a one-line description, and show the line with a mark under that position.
- [x] **TOOL-029**: When a value is wrong, the checker shall not also report what could not be worked out because of it.
- [x] **TOOL-011**: Where the file's `module` or `app` line could be read, the tool shall end each problem with that word, the name and the goal, or for a file without a goal of its own, those of the nearest module above that has one.
- [x] **TOOL-012**: When a test fails, the tool shall show the left side as written, the value it gave, and the value expected.
- [x] **TOOL-013**: If a file cannot be read as Lidra, then the tool shall report only the first place that failed.
- [x] **TOOL-014**: When a file can be read as Lidra, the tool shall report every checking problem in line order, and run no tests if there is one.
- [x] **TOOL-015**: When several tests fail, the tool shall report each of them.
- [x] **TOOL-016**: If an unknown name differs from a known one by one or two characters, then the tool shall suggest the known name on a `try:` line.
- [x] **TOOL-017**: The tool shall write problems to standard error and a program's own output to standard output.
- [x] **TOOL-018**: If a test stops before it finishes, then the tool shall report it as a problem at that test's line and exit with 1.
- [x] **TOOL-019**: Where an agent new to Lidra has been seen to repeat a mistake, the tool shall say what to write instead: for a call of `main`, a value in braces that is not a `Text`, types given in a call, a result type on a function without a name, a function asked of a range, a branch for the result of a call that gives nothing, and `fails` inside a test of many lines.

## When the tool cannot work

- [x] **TOOL-020**: If the file is missing, unreadable, not UTF-8, or does not end in `.lid`, then the tool shall say which and exit with 2.
- [x] **TOOL-021**: If Clang is needed and not found, then the tool shall say that Lidra needs it and how to install it, and exit with 2.
- [x] **TOOL-022**: If the command is missing or unknown, then the tool shall list the commands and exit with 2.
- [x] **TOOL-023**: If Clang or LLVM rejects what Lidra wrote, then the tool shall say that this is a fault in Lidra, not in the user's file, and exit with 2.
