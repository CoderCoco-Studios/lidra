---
title: Messages from the checker
summary: The exact shape of the messages lidra prints, how to read and act on them, the kinds of message, and a catalogue of common ones with cause and fix.
---

The checker's messages are the main way the tool talks to whoever writes the code, and that is often an AI agent that has never seen Lidra. So the messages have one fixed shape, say what to write instead where the tool can tell, and end with the reason the code exists. This page describes that shape, the kinds of message, and the most common messages with their cause and their fix.

## The shape of a problem

A problem in a Lidra file always looks like this:

```console
$ lidra check fees.lid
fees.lid:5:9: there is no rule or choice called never_negativ
    keeps never_negativ
          ^
  try: never_negative
  module Fees: Work out a late fee.
```

| Part | Example | Meaning |
| --- | --- | --- |
| The place | `fees.lid:5:9:` | The file, the line, and the position in the line, each counted from 1. The position counts characters, and a tab counts as one |
| The message | `there is no rule or choice called never_negativ` | What is wrong, in one line. It uses the names in your code |
| The line | `    keeps never_negativ` | The line of the file as it is written, after two spaces |
| The mark | `^` | Under the position where the problem starts |
| Notes | `try: never_negative` | Zero or more lines, each after two spaces. A line that starts with `try:` gives what to write instead |
| Rules and choices | `rule adds_up: The shares add up to the bill, to the cent.` | When the code in question keeps or proves a rule or choice: its name and its sentence. One line for each |
| The goal | `module Fees: Work out a late fee.` | The file's module or app with its goal, as the last line. It is left out only where the module line could not be read |

Every problem has the place, the message, the line and the mark. The other parts appear when they apply.

Here is a problem with a rule. The function it is in says `keeps adds_up`, so the message shows the rule that the code must go on keeping while you fix it:

```console
$ lidra check bill.lid
bill.lid:11:17: else gives what to use for None, but cents.quotient(people) is an Int, which is always there
    const share = cents.quotient(people) else 0
                  ^
  rule adds_up: The shares always add up to the whole bill.
  module Bill: Split a restaurant bill fairly.
```

:::why
A message that only says what is wrong leaves the fixer free to make the error go away in any manner, including one that breaks the point of the code. Ending each message with the rule and the goal puts the reason next to the mistake, where it cannot be overlooked. In one small trial, no agent broke a rule when the rules were in the code, and four of ten did when they were taken out.
:::

### Order, and how many

- When a file cannot be read as Lidra at all, the tool reports one problem: the first place where reading failed. What follows a syntax mistake is not worth reporting.
- When the files can be read, the tool reports every problem of the checker, by file and then in line order. No test runs while there is one.
- A value that is wrong is reported once. What could not be worked out because of it is not reported as well.
- When tests fail, each failing test is reported.

### Where messages go

Problems and warnings go to standard error. The summary of a command that succeeds goes to standard output. A command that reports a problem ends with exit status 1. See [Exit status](overview.md#exit-status).

A problem can be in any file of the program: a tests file, the project file, or a typings file. The place names the file. A problem in the project file or in a typings file has no goal line.

## Reading a message

1. **Go to the place.** The first line gives file, line and position. The mark shows the exact word.
2. **Read the message as a sentence about your code.** It names the thing and says what it is and what was expected: `fee should give an Int, but its last line gives a Text`.
3. **Take the `try:` line, if it fits.** It is what the tool would write. It is a suggestion from the names and types at hand, and can be wrong about what you meant.
4. **Read the rule and the goal.** The fix must still keep them.
5. **Fix every problem, then run `lidra check` again.** The messages of one run do not depend on each other, apart from the case of a file that cannot be read.

## For agents

- **Run `lidra check` after each change, and act on the first line of each problem.** The place is exact: do not search for the text.
- **`lidra check` rewrites the file** in Lidra's layout, also when it reports problems. Read the file again before the next edit, or line numbers and text will not match.
- **Apply a `try:` line when it does what the code means.** It often is the whole fix: a misspelled name, a missing argument name, a function that has another name in Lidra.
- **Never weaken a rule, a choice or a test to make a message go away.** When a message shows a `rule` line, the rule is the owner's. If the code cannot keep it, stop and ask the owner.
- **Trust the message over habit.** Lidra differs from the languages you know in small ways, and the checker has a message for the common slips: there are no comments, arguments are named, an error must be listed after `fails`.
- **Look a word up** with `lidra guide <word>` when a message names a type or a function you do not know.
- **Finish with `lidra test`.** It adds the problems of rules that are not proved.
- Through [the MCP server](../agents/mcp.md), `check` and `test` give the same text.

## Kinds of message

| Kind | Looks like | From | Exit status |
| --- | --- | --- | --- |
| A problem in the code | The shape above | Every command that takes a file | 1 |
| A failing test | The shape above, with `test failed` and what the test gave | Every command that runs tests | 1 |
| A rule that is not proved | The shape above, at the rule or at the function that keeps it | `lidra test` | 1 |
| A warning | The shape above, and the message starts with `warning:` | `lidra check`, and `run`, `build`, `debug` and `export` for a rule without a test | Unchanged |
| A coverage bar that is not met | `Tests run 83% of the lines (10 of 12), and 90% was asked for.` | `lidra test --lines`, `--branches` | 1 |
| The tool cannot work | A plain sentence with no place, often with a `try:` line | Every command | 2 |
| The list of commands | The text of `lidra --help` | A command or option that does not exist | 2 |
| `system.exit` with words | The words, alone | Your program | The code it gives |
| A bug | The place of the `bug`, its sentence, and the goal | Your program | 101 |

The last two come from the running program and not from the checker. They are described on [Evaluation, errors and bugs](../reference/evaluation.md).

### When the tool cannot work

A message without a place means that nothing is wrong with your code, as far as the tool got. Something outside it is missing:

```console
$ lidra check nothere.lid
There is no file called nothere.lid.
$ lidra speed greet.lid
greet.lid has no speed to run.
  try: speed "what is timed" { ... }, in the file or its tests file
$ lidra build greet.lid --wasm
what builds WebAssembly is not all here: 'bits/wordsize.h' file not found
  try: sudo apt install lld wasi-libc libclang-rt-dev-wasm32, or set WASI_SDK_PATH to the folder of a WASI SDK
```

If the tool says that a fault is in Lidra itself and not in your file, it is: report it.

## Catalogue

Each message below was produced by the program beside it. The names in a message are those of your code, so search this page for the fixed words around them.

### The file

| Message | Cause | Fix |
| --- | --- | --- |
| `a file starts with its module or app line` | The file begins with something else. Every file says what it is for first | Write `module Shop "What it is for."` as the first line |
| `a file starts with its module or app line, which holds its goal` | The file begins with a `goal` that has a name | Write the line after `try:` in its place |
| `Shop says neither what it is for nor which module it is in` | The `module` or `app` line has only a name | Add the goal in quotes, or `in` and a larger module |
| `there is no module or app called Shop in this folder` | The name after `in` is that of no file beside this one | Correct the name, or create `shop.lid` |
| `Shop holds no code, and no other module is in it` | The file has only a `module` line with its rules and choices | Write code, or another module that is `in` it |
| `an import names no goal. It serves the goal of its file` | `for` and a name follow the library's name in an import | Take them out |
| `this file holds Fees, so its name should be fees.lid` | The file's name does not fit its module's name | Rename the file. `LateFees` lives in `late_fees.lid` |
| `Lidra has no comments. Put the reason in a goal, rule or choice, where it is checked` | A line starts with `//` or `#` | Say why in a goal, a rule or a choice. See [Intent](../guide/intent.md) |
| `there is no file prices.lid beside this one` | An `import ... from Prices` names a module whose file is missing | Create the file, or correct the name |
| `there is no main to run` | `run`, `build`, `debug` or `draw` was given a program without `main` | Write `fn main(terminal: system.Terminal) { ... }`, or use `lidra check` |

```console
$ lidra check fees.lid
fees.lid:3:1: Lidra has no comments. Put the reason in a goal, rule or choice, where it is checked
  // the daily rate
  ^
  module Fees: Work out a late fee.
```

```console
$ lidra check late.lid
late.lid:1:8: this file holds Fees, so its name should be fees.lid
  module Fees "Work out a late fee."
         ^
  module Fees: Work out a late fee.
```

### Reading the code

A message that starts with `expected` comes from reading the file, before any checking. It names what could stand at that place and what stands there. It is always the only message of its run.

```console
$ lidra check shop.lid
shop.lid:3:37: expected a value, but found }
  fn off(price: Int) -> Int { price - }
                                      ^
  module Shop: Take a share off a price.
```

```console
$ lidra check bill.lid
bill.lid:5:18: expected {, but found ..
    for person in 0..people { seen += 1 }
                   ^
  module Bill: Split a restaurant bill fairly.
```

The second is a habit from another language: a range in Lidra is written `0 until people` or `1 to people`.

### Names

| Message | Cause | Fix |
| --- | --- | --- |
| `nothing here is called per_dey` | The name is not declared in this scope. A `try:` line gives a name that differs by one or two letters | Correct the spelling, declare the name, or import it |
| `a Loan has no field called day` | The record has no such field | Use a field it has |
| `a List<Int> cannot max` | The type has no function of that name. A `try:` line gives Lidra's name for what other languages call that | Use the name given, or look the type up with `lidra guide List` |
| `there is already a function called fee` | Two declarations share a name | Rename one. Lidra has no overloading |
| `rate never changes, so it is a const` | A `var` that is never assigned again | Write `const` |
| `sum is a const, so it never changes` | An assignment to a `const` | Declare it with `var` |
| `unused is never used` | A name is declared and never read | Take it out, or write `_` in its place |

```console
$ lidra check fees.lid
fees.lid:5:35: nothing here is called per_dey
  fn fee(days: Int) -> Int { days * per_dey }
                                    ^
  try: per_day
  module Fees: Work out a late fee.
```

```console
$ lidra check bill.lid
bill.lid:7:4: a List<Int> cannot max
    (shares.max() else 0) - (shares.min() else 0)
     ^
  try: largest
  rule no_one_free: Nobody pays nothing while another pays more than a cent.
  module Bill: Split a restaurant bill fairly.
```

A name such as `terminal` or `files` that is "not called" anything usually means that the function was not handed that access. Add it as a parameter and pass it from `main`. See [Access](../guide/access.md).

### Types and values

| Message | Cause | Fix |
| --- | --- | --- |
| `fee should give an Int, but its last line gives a Text` | The value of the function's last line is not of its result type | Give back a value of that type, or change the result type |
| `fee should give an Int, but its last line gives nothing` | The last line is a statement, such as an `if` without `else` | Add the `else` branch, or a last line with the value |
| `fee needs an Int for days, but got a Text` | An argument of the wrong type | Pass the right type. Lidra converts nothing silently |
| `+ needs numbers, but got an Option<Int>` | A value that may be missing is used as if it were there | Say what to use for `None`: `fees.first() else 0` |
| `first_fee should give an Int, but its last line gives an Option<Int>` | The same, at the end of a function | Take the `try:` line: `fees.first() else ...` |
| `else gives what to use for None, but ... is an Int, which is always there` | An `else` after a value that cannot be missing | Remove the `else` |
| `only a Text or a number can go in braces, and ... is a List<Int>` | A text holds `{...}` around a value that has no one way to be written | Make the text first, as the `try:` line shows, for example with `.join(", ")` |
| `this match has no branch for Game` | A `match` does not cover every case of the type | Add the branch, or a `_` branch |
| `this breaks rule in_range of Percent: From 0 to 100.` | A value written in the code breaks a rule of its type | Write a value that keeps the rule |

```console
$ lidra check fees.lid
fees.lid:3:40: first_fee should give an Int, but its last line gives an Option<Int>
  fn first_fee(fees: List<Int>) -> Int { fees.first() }
                                         ^
  try: fees.first() else ...
  module Fees: Work out a late fee.
```

```console
$ lidra check fees.lid
fees.lid:6:3: this match has no branch for Game
    match kind {
    ^
  module Fees: Work out a late fee.
```

### Calls

| Message | Cause | Fix |
| --- | --- | --- |
| `fee takes 2 values, so each needs its name` | A call with two or more arguments that does not name them | Name each argument, in the declared order. The `try:` line shows the call |

```console
$ lidra check fees.lid
fees.lid:4:6: fee takes 2 values, so each needs its name
  test fee(2, 25) == 50
       ^
  try: fee(days: 2, rate: 25)
  module Fees: Work out a late fee.
```

See [Functions and calls](../guide/functions.md).

### Errors

| Message | Cause | Fix |
| --- | --- | --- |
| `fee gives back NoDays, but does not list it` | A `fail` of an error that the function does not list | Add `fails NoDays` to the function |
| `fee(2) can fail with NoDays, and two does not list it` | A call that can fail, in a function that neither handles the error nor lists it | Handle it with `else` or `match`, or pass it on: `try fee(2)` and `fails NoDays` |
| `fee lists NoDays, but never gives it back` | An error after `fails` that nothing in the function can give | Take it out of the list |
| `main gives nothing back. system.exit(2) ends the program with an exit code` | `main` has a result type | Remove it. To end with a code of your own, call `system.exit` |
| `fee(2) can fail with NoDays, and main has to handle it` | A call in `main` that can fail and is not handled | Handle it with `match`. To end the program there: `NoDays as problem => system.exit(1, saying: problem.message)` |
| `main is the last function, so it lists no errors and handles each one` | `fails` after `main` | Take it out, and handle each error with `match` |

```console
$ lidra check fees.lid
fees.lid:10:19: fee(2) can fail with NoDays, and two does not list it
  fn two() -> Int { fee(2) }
                    ^
  module Fees: Work out a late fee.
```

See [Errors](../guide/errors.md).

### Access and exit codes

| Message | Cause | Fix |
| --- | --- | --- |
| `Files comes from system, and is written with it` | An access without `system.` before it | Write `system.Files` |
| `main asks for what the program may touch, and an Int is not that` | A parameter of `main` that is not an access | Ask for one of the nine that the message lists. Words from the command line come through `system.Settings` |
| `system.exit(2) ends the program with 2, and b does not list it` | A function can end the program, by itself or through a call, with a code that it does not list | Add `exits 2` after its result and its `fails`. Its callers need it too, up to `main` |
| `c lists the exit code 3, but never ends the program with it` | A code after `exits` that nothing in the function can use | Take it out of the list |
| `code is worked out while running, so d lists the range it is in` | `system.exit` was given a value that is not written as a number | Write a range: `exits 0 to 125` |
| `an exit code is from 0 to 125, and 200 is not` | A code that a program cannot end with | Choose one from 0 to 125 |

See [Access](../guide/access.md) and [Ending the program](../guide/errors.md#ending-the-program).

### Intent

| Message | Cause | Fix | From |
| --- | --- | --- | --- |
| `there is no rule or choice called never_negativ` | A `keeps`, or a test's name, names a rule or choice that the file does not have | Correct the name, or write the rule under the module line | Every command |
| `rules and choices go under the module or app line, or on what they are about` | A `rule` or `choice` line stands where none can, for example after a type that is not written as Lidra writes it | Move it under the module line, or correct the declaration above it | Every command |
| `rule no_one_free has no test` | No test is named for the rule | Write `test no_one_free: ...` | `lidra test`. A warning from `run` and `build` |
| `no test of rule never_negative runs fn fee, which keeps it` | The rule has a test, and the test never runs the code that says it keeps the rule | Make the test call that code | `lidra test` |

```console
$ lidra test fees.lid
fees.lid:4:4: no test of rule never_negative runs fn fee, which keeps it
  fn fee(days: Int) -> Int
     ^
  module Fees: Work out a late fee.
```

Under `lidra check`, the last two are not problems. They are listed under `Not proved yet:` in the summary.

### Apps

| Message | Cause | Fix |
| --- | --- | --- |
| `only an action can change count` | A function assigns to the app's state | Make it an `action`. See [Apps: state and actions](../guide/apps.md) |
| `this app does not say that it runs on a phone` | `--on phone` or `--android` for an app without `phone` in its `on` line | Add `phone` after `on` |

```console
$ lidra check counter.lid
counter.lid:6:14: only an action can change count
  fn reset() { count = 0 }
               ^
  app Counter: Count things.
```

### Tests

A failing test says what the test's left side gave and what was expected. The notes depend on the form of the test:

| Notes | Meaning |
| --- | --- |
| `fee(2) gave 50` and `expected 60` | The two sides of `==` differ |
| `fee(0) gave back NoDays: A loan lasts a day or more.` | The code gave an error where a value was expected |
| `fee(2) gave 50` and `expected it to fail with NoDays` | A `fails` test whose code did not fail |
| `with cents = 1, people = 2` | The made-up values of a `for any` test for which it fails |
| Numbered steps, and `repeat it: lidra test ... --order 2` | The order of tasks in which the test fails |
| `this test is stuck: it was still running after 10 seconds` | The test did not end. Look for a loop that never ends, or give it longer with `--limit` |
| `this test stopped before it finished` | The test met a bug, or leaned on something that is not there, such as a recording that was never made |

```console
$ lidra check fees.lid
fees.lid:9:1: test failed
  test fee(0) == 0
  ^
  fee(0) gave back NoDays: A loan lasts a day or more.
  module Fees: Work out a late fee.
fees.lid:10:1: test failed
  test fee(2) fails NoDays
  ^
  fee(2) gave 50
  expected it to fail with NoDays
  module Fees: Work out a late fee.
```

```console
$ lidra check fees.lid
fees.lid:8:1: this test is stuck: it was still running after 10 seconds
  test fee(2) == 0
  ^
  if it only needs longer: lidra test fees.lid --limit 60.seconds
  module Fees: Work out a late fee.
```

A value written in a test that breaks a rule of its type is reported at the value, beside the test's own failure:

```console
$ lidra check shop.lid
shop.lid:9:1: test failed
  test off(price: 200, share: Percent(150)) == 100
  ^
  off(price: 200, share: Percent(150)) gave -100
  expected 100
  module Shop: Take a share off a price.
shop.lid:9:29: this breaks rule in_range of Percent: From 0 to 100.
  test off(price: 200, share: Percent(150)) == 100
                              ^
  module Shop: Take a share off a price.
```

The pages under [Testing](../testing/overview.md) show the messages of each form of test, of mocks and of recordings.

### Packages

| Message | Cause | Fix |
| --- | --- | --- |
| `nothing imports slugify` | The project file has a package that no file imports | Import it, or take the `try:` line: `lidra remove js slugify` |
| `ann/colors is not in project.lid` | An import names a package that the project file lacks | Take the `try:` line: `lidra add lidra ann/colors` |

```console
$ lidra check blog.lid
project.lid:1:3: nothing imports slugify
    js "slugify" 1.6.9
    ^
  try: lidra remove js slugify
```

### Warnings

A warning has the shape of a problem and does not stop anything.

```console
$ lidra run untested_bill.lid
untested_bill.lid:1:8: warning: rule no_one_free has no test
    rule no_one_free "Nobody pays nothing while another pays more than a cent."
         ^
  module UntestedBill: Split a restaurant bill fairly.
334, 333, 333
```

```console
$ lidra check people.lid
people.lid:9:6: warning: Member and Guest both have name, street and town. Put them in a type and include it
  type Guest {
       ^
  or, if they only look alike, say so with a choice under the module line, and keeps with its name after the type's name
  module People: Keep the people of a club.
OK: 1 module, 1 function, 1 test (1 run)
```

## When the program itself speaks

A built program has no checker in it. Two kinds of message come from it, both on standard error.

`system.exit(1, saying: problem.message)` prints the words and nothing else, and ends the program with the code it gives:

```console
$ lidra run fees.lid
There is no file called loans.csv.
```

A bug prints the place of the `bug`, its sentence, and the goal of the file it is in, and ends the program with exit status 101:

```console
$ lidra run week.lid
start
week.lid:4:21: A week is never empty, but this one has 0 days.
  module Week: Show what a bug does.
```

## See also

- [lidra check](check.md)
- [lidra test](test.md)
- [Errors](../guide/errors.md)
- [Evaluation, errors and bugs](../reference/evaluation.md)
- [Testing overview](../testing/overview.md)
- [A one-page guide for agents](../agents/writing-lidra.md)
