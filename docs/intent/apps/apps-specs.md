---
prefix: APP
---
# Apps specs

Design: [apps-design.md](apps-design.md). "Reject" means report a problem and not
run the program.

## App and state

- [ ] **APP-001**: The checker shall accept one `app` line in place of the `module` line, followed by its rules and choices, then its `state` lines.
- [x] **APP-002**: If a `state` has no starting value, or one of a different type, then the checker shall reject it.
- [x] **APP-003**: If code outside an action gives a `state` a new value, then the checker shall reject it.
- [x] **APP-005**: If an app has no `state`, or a `state` that is not data, then the checker shall reject it.
- [x] **APP-004**: If a function uses a `state` without being given the app, then the checker shall reject it.

## Actions

- [x] **APP-010**: When an action ends without an error, the state shall hold the values the action gave it.
- [x] **APP-011**: When an action gives back an error or meets a bug, the state shall be what it was before the action.
- [x] **APP-012**: When an action is written with its values outside an action, the program shall make an `Action` and leave the state unchanged.
- [x] **APP-013**: If an action has a result type or calls another action, then the checker shall reject it.
- [x] **APP-014**: If a file without an `app` has an action, then the checker shall reject it.

## Rules and choices

- [ ] **APP-020**: The checker shall accept `rule` and `choice` lines indented under a `module` or `app` line, each with a name and a reason.
- [x] **APP-021**: If a rule or choice has no reason, or shares its name with another, then the checker shall reject it.
- [x] **APP-022**: If `keeps` or a test names a rule or choice that is not in the file, then the checker shall reject it.
- [x] **APP-023**: When a rule or choice has no test, `lidra check` shall list it as not proved yet and exit as it otherwise would.
- [x] **APP-024**: When a problem is in code that keeps a rule or choice, or in its test, the message shall show the reason.

## Terminal

- [x] **APP-030**: While there is input, `terminal.run(read, show)` shall read a line, drop the spaces around it, run the action `read` gives, and print what `show` gives.
- [x] **APP-031**: When `read` or the action gives back an error, the program shall print the error's words, leave the state unchanged, and go on to the next line.
- [x] **APP-032**: The program shall skip a blank line.
- [x] **APP-033**: Where a person is typing, the program shall print `> ` before each line.
- [x] **APP-034**: When the input ends, the program shall end with exit code 0.
- [x] **APP-035**: If `read` or `show` does not have the shape `terminal.run` needs, then the checker shall reject the call.
- [x] **APP-037**: The program shall replace bytes that are not UTF-8 in a typed line with U+FFFD.
- [x] **APP-036**: The program's memory shall not grow with the number of lines typed.

## Tests

- [x] **APP-040**: The checker shall count `after [actions] name == value` as passed when the state holds that value once the actions have run in order from the starting state.
- [x] **APP-041**: If an action in `after` gives back an error, then the test shall fail and show the error's words.
- [x] **APP-042**: The checker shall count `typing [lines] shows [lines]` as passed when the program answers each line with the text in the same place.
- [x] **APP-044**: The checker shall reject a `typing` test whose two lists differ in length, or in a file with no `main`.
- [x] **APP-043**: When a `typing` test fails, the tool shall show the first line whose answer differs, the answer, and the one expected.

## Language

- [x] **APP-050**: The program shall work out `*` and `/` before `+` and `-`, each from left to right, and what is in parentheses first.
- [x] **APP-051**: When a `Decimal` is put in a text, the program shall write it without an exponent and without zeros at the end of its decimal places.
- [x] **APP-052**: `round(places)` shall give the nearest `Decimal` with at most that many decimal places, ties to even.
- [x] **APP-053**: If a text given to `Decimal` is not digits with at most one point and one leading `-`, or has more than 34 digits after any zeros at the start, then it shall fail with `NotANumber`, whose words show the text in quotes without the spaces around it.
- [x] **APP-054**: `match` on a text shall use the first branch that fits, where `{name}` at the end of a pattern stands for the rest of the text.
- [x] **APP-055**: If a `match` on a text has no branch that fits any text, or a branch that can never be reached, then the checker shall reject it.
- [x] **APP-056**: When a condition in `if` holds, the program shall run its first body, and otherwise the `else` body if there is one.

- [x] **APP-057**: Where an `if` has an `else` and both bodies give the same type, the `if` shall give the value of the body that runs, and a `match` likewise.
- [x] **APP-058**: If `==` or `!=` compares two different types that no widening of numbers joins, then the checker shall reject it.
- [x] **APP-059**: If code follows a line that always gives back an error, then the checker shall reject it.

## Seeing the intent

- [ ] **APP-060**: When `lidra intent` is given a file that `lidra check` accepts, the tool shall print each module or app with its goal, its rules and choices, the code that keeps each, and the lines of the tests that prove it, and otherwise report the problems as `lidra check` does.
