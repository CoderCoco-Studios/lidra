# Language specs

Design: [language-design.md](language-design.md). "Reject" means report a problem
and not run the program.

## Files and names

- [ ] **LANG-001**: The checker shall accept a file holding one `module` or `app` line, then its rules and choices, then any mix of functions, actions, errors and tests.
- [ ] **LANG-002**: If a file does not start with a `module` or `app` line, or has a second one, then the checker shall reject it. If it starts with a named `goal`, the message shall show the `module` line to write.
- [ ] **LANG-003**: If two functions share a name, or two parameters of one function share a name, then the checker shall reject the later one.
- [ ] **LANG-004**: If the name of a module, app, type, case, error or view does not start with a capital, or any other name does not start with a small letter, then the checker shall reject it.
- [x] **LANG-005**: The checker shall allow a function to be used above its definition.
- [ ] **LANG-006**: If a file contains `//` or `#` outside quotes, then the checker shall reject it with a message saying that Lidra has no comments and that reasons belong in a `goal`, `rule` or `choice`.
- [x] **LANG-007**: If a Lidra word (`goal`, `rule`, `choice`, `module`, `app`, `state`, `action`, `fn`, `type`, `error`, `const`, `var`, `test`, `import`, `export`, `keeps`, `fails`, `fail`, `try`, `match`, `if`, `else`, `for`, `in`, `while`, `break`, `continue`, `return`, `with`, `together`, `bug`, `and`, `or`, `not`, `is`, `to`, `until`, `as`, `true`, `false`, `recursive`, `ends`, `view`, `keyed`) is used as a name, or a name holds a letter outside A to Z, then the checker shall reject it.

## Intent

- [ ] **LANG-010**: If a `module` or `app` line has neither a goal in quotes nor `in` and a module, then the checker shall reject it.
- [ ] **LANG-011**: If a module holds nothing but its reasons, and no other module in the folder is `in` it, then the checker shall reject it.
- [x] **LANG-012**: If a goal's text is empty or only spaces, then the checker shall reject it.
- [ ] **LANG-013**: If a `goal` on a function, action, view or type has a name, then the checker shall reject it.

## Types and functions

- [x] **LANG-020**: If a name is used that nothing usable at that place declares, then the checker shall reject it.
- [x] **LANG-021**: If a call has the wrong number of values, or a value of the wrong type, then the checker shall reject it.
- [x] **LANG-022**: If a type is named that Lidra does not have and the file neither declares nor imports, then the checker shall reject it.
- [x] **LANG-023**: The result of a function shall be the value of the last expression in its body.
- [x] **LANG-024**: If the last expression's type differs from the declared result type, or gives a value where none is declared, then the checker shall reject the function.
- [x] **LANG-025**: If an expression before the last one gives a value, then the checker shall reject it as unused.
- [x] **LANG-027**: If a function body is empty, then the checker shall reject it.
- [x] **LANG-028**: The checker shall accept a function's `fails` list, its `keeps` list, its `ends` line and its `untested` line on indented lines of their own between its first line and its `{`.

## Text and printing

- [x] **LANG-030**: When a text contains a value in braces, the program shall insert it, a `Decimal` as APP-051 says.
- [x] **LANG-031**: If braces in a text hold anything but a `Text` or a number, then the checker shall reject it.
- [x] **LANG-032**: The program shall read `\"`, `\\`, `\n`, `\{` and `\}` in a text as a quote, a backslash, a line break and the two braces.
- [x] **LANG-033**: If a text holds a backslash sequence that is neither one of these nor one of EXPR-002, or a text not written between `"""` marks has no closing quote on its line, then the checker shall reject it.
- [x] **LANG-034**: When `terminal.print(text)` runs, the program shall write the text as UTF-8 followed by one line break.
- [x] **LANG-035**: When a call has several values, the program shall work them out from left to right.
- [x] **LANG-036**: If a running program needs more memory than it can get, then it shall say so on standard error and end with a non-zero exit code.

## Main and tests

- [x] **LANG-040**: If a function named `main` has a result type, a parameter that is not an access, or two parameters of one kind of access, then the checker shall reject it.
- [x] **LANG-041**: If a function named `main` is called from Lidra code, then the checker shall reject the call.
- [x] **LANG-042**: The checker shall count a test as passed when both sides are the same: a `Text` character for character, a `Decimal` by value, and an `Action` by its name and values.
- [x] **LANG-043**: If the condition of a test is not a `Bool`, then the checker shall reject the test.

## Values that stay and values that change

- [x] **LANG-050**: If code gives a new value to a `const`, a parameter, or any part of either, then the checker shall reject it.
- [x] **LANG-051**: If a `var` is declared outside a function, then the checker shall reject it.
- [x] **LANG-052**: If a `var` never changes after it is declared, then the checker shall reject it and suggest `const`.
- [x] **LANG-053**: When a value is given to a function or to another name, later changes to either shall not affect the other.
- [x] **LANG-054**: The tool shall work out a `const` declared outside a function while building, and the built program shall not work it out again.
- [x] **LANG-055**: If working out a `const` declared outside a function stops with an error, then the build shall fail with that error.
- [D] **LANG-056**: If a `const` declared outside a function reaches a library in another language, then the checker shall reject it.

## Layout

- [x] **LANG-060**: When a file of the program can be read, `lidra check` shall write it in Lidra's layout before checking it, change nothing but spaces, line breaks, commas at the end of a line and the short forms of EXPR-063 and EXPR-077, and say how many lines changed.
- [x] **LANG-061**: The layout shall put one statement on a line, and split at its commas any call, list, map or list of parameters that would pass 80 characters or that has two or more values of which one is an `fn` or takes more than one line.
- [x] **LANG-062**: Where a call, list, map or list of parameters is split, the layout shall put every value on a line of its own, with a comma after the last. A lone value that is itself a call, list, map, `fn` or text of many lines shall stay on the line of what holds it, and be split instead.
- [x] **LANG-063**: The layout shall put a block that holds more than one statement, another block, or a view's children, and one that would pass 80 characters, on lines of its own, two spaces further in, and any other block on one line. The blocks of one `if` shall be laid out alike, and the branches of a `match` shall each start a line.
- [x] **LANG-064**: When `lidra check` is run on a file already in the layout, it shall not write the file.
- [x] **LANG-065**: Where two or more calls joined by `.` would pass 80 characters, or one before the last takes more than one line, the layout shall start a line at each such call after the first. Where it holds signs, `and` or `or` inside parentheses, a call or a list, the layout shall start a line after each of them.
- [x] **LANG-066**: The layout shall put `fails` on a function's first line if it fits there and on a line of its own otherwise, `keeps`, `ends` and `untested` on lines of their own, and `{` alone on a line after any such line.
- [x] **LANG-067**: The layout shall keep a blank line between two statements or two declarations, never more than one. It shall put one before the `module` or `app` line, before the imports, after the last import or state, and between two declarations when either takes more than one line and the later is not a test.
