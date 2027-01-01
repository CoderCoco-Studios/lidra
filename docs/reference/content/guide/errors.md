---
title: Errors
summary: How functions declare, give back, pass on and handle errors with error, fails, fail, try and match, and how bug marks what should never happen.
---

In Lidra an error is a value that a function gives back in place of its result. Nothing is thrown. A function lists every error it can give back after `fails`, and a caller cannot ignore one: each call that can fail is either passed on with `try` or handled with `match`.

Lidra separates two things that other languages mix. An **error** is an outcome the program expects and handles, such as a line that cannot be read. A **bug** is a state the author believes is impossible. Errors are part of a function's type. Bugs stop the work in progress and report the line.

## Declaring and giving back an error

```lidra
module Loans "Tell a library what each reader owes."

error BadLine(line: Text) "Cannot read \"{line}\"."
error TooLate(days: Int, most: Int) "{days} days is more than {most}."

fn read_days(line: Text) -> Int fails BadLine {
  match Int(line) {
    days => days
    NotANumber => fail BadLine(line)
  }
}

fn checked(line: Text) -> Int fails BadLine, TooLate {
  const days = try read_days(line)
  if days > 60 { fail TooLate(days, most: 60) }
  days
}

fn describe(line: Text) -> Text {
  match checked(line) {
    days => "{days} days late"
    BadLine(line: bad) => "Unreadable: {bad}"
    TooLate as problem => problem.message
  }
}

fn main(terminal: system.Terminal) {
  terminal.print(describe("12"))
  terminal.print(describe("soon"))
  terminal.print(describe("90"))
}
```

```console
$ lidra run loans.lid
12 days late
Unreadable: soon
90 days is more than 60.
```

The example uses every part of error handling:

| Word | Where | Meaning |
| --- | --- | --- |
| `error` | Top level of a file | Declares a kind of error, with its values and its words |
| `fails` | After a function's result type | Lists the errors the function can give back |
| `fail` | In a function body | Ends the function and gives back that error |
| `try` | Before an expression | If anything in it fails, give the same error back from this function |
| `match` | Around a call that can fail | A branch for the result and one for each error |

### The error declaration

```lidra
error BadLine(line: Text) "Cannot read \"{line}\"."
error TooLate(days: Int, most: Int) "{days} days is more than {most}."
```

An error has a capitalized name, values in parentheses if it carries any, and its words in quotes. The words are required, and they can use the error's values in braces.

You make an error like a record: `TooLate(days, most: 60)`. An error value has a field for each of its values, and a `message` field that holds its words with the values filled in:

```lidra
error TooLate(days: Int, most: Int) "{days} days is more than {most}."
error Closed "The library is closed."

fn main(terminal: system.Terminal) {
  const problem = TooLate(days: 90, most: 60)
  terminal.print(problem.message)
  terminal.print("{problem.days} {problem.most}")
  terminal.print(Closed.message)
}
```

```console
$ lidra run loans.lid
90 days is more than 60.
90 60
The library is closed.
```

An error's values must be data. An error can be exported and imported like a type.

### fail

`fail` ends the function at once and gives the error back to the caller. It can stand wherever a value of any type is expected, because control never continues past it:

```lidra
error Negative(days: Int) "{days} is less than nothing."

fn fee(days: Int) -> Decimal fails Negative {
  const rate = if days < 0 { fail Negative(days) } else { 0.25 }
  rate * days
}
```

This is also why `fail` works on the right of `else`: `names[at] else fail NoName`.

## The fails list is exact

A function's `fails` list is checked against its body in both directions. An error that can leave the function and is not listed is a problem:

```text
loans.lid:8:19: read_days gives back BadLine, but does not list it
      NotANumber => fail BadLine(line)
                    ^
```

So is a listed error that the function can never give back:

```text
loans.lid:5:35: double lists BadLine, but never gives it back
  fn double(days: Int) -> Int fails BadLine { days * 2 }
                                    ^
```

The list on a function's first line is therefore the whole truth about how it can fail. A function with no `fails` cannot fail.

:::why
A thrown exception is invisible at the place it is called, so a reader, or an agent, misses it. Lidra has no second form either: there is no `Result` type with `Ok` and `Err`, because that would be two ways to say the same thing. `fails` is the only way to say that a function can fail, and the checker keeps it exact.
:::

## A call that can fail must be dealt with

Outside a test, a call that can fail needs `try` or `match`. Ignoring it is a problem that names the errors:

```text
loans.lid:13:16: read_days("3") can fail with BadLine, and main has to handle it
    const days = read_days("3")
                 ^
```

## Passing an error on: try

`try` before an expression means: if anything here fails, end this function and give back the same error. Otherwise carry on with the value.

```lidra
  const days = try read_days(line)
```

The error passed on must be in the function's own `fails` list.

### What one try covers

One `try` covers every call in the expression that follows it:

```lidra
fn total(first: Text, second: Text) -> Int fails BadLine {
  try read_days(first) + read_days(second)
}

fn all(lines: List<Text>) -> List<Int> fails BadLine {
  try lines.map(read_days)
}

fn safe(lines: List<Text>) -> List<Int> {
  lines.map(fn(line) {
    match read_days(line) {
      days => days
      BadLine => 0
    }
  })
}

fn run(terminal: system.Terminal) fails BadLine {
  const both = try total(first: "3", second: "4")
  const lenient = safe(["1", "x", "3"]).sum()
  terminal.print("{both} {lenient}")
  const sum = try all(["1", "x", "3"]).sum()
  terminal.print("{sum}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    BadLine as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run loans.lid
7 4
Cannot read "x".
```

In `total`, one `try` covers both calls. In `all`, `map` fails with whatever the function given to it fails with, and stops at the first error.

A `try` does not reach into braces. Code inside a block or a function value may run later, or not at all, so it needs its own `try` or `match`:

```text
loans.lid:13:28: read_days(lines[0] else "") can fail with BadLine, so it needs try or match
    try if lines.count > 0 { read_days(lines[0] else "") } else { 0 }
                             ^
```

Inside a function value, a `try` counts toward the errors of the function value itself, not of the function around it.

`try` stands at the start of an expression. In the middle of one, put it in parentheses: `1 + (try 10 / count)`.

### A try that covers nothing

A `try` with nothing to pass on is a problem, so that a `try` in the code always marks a real exit:

```text
loans.lid:6:13: nothing after this try can fail
    const d = try double(1)
              ^
```

## Dealing with an error: match

A `match` on a call that can fail has a branch for the value and a branch for each error the call lists:

```lidra
fn describe(line: Text) -> Text {
  match checked(line) {
    days => "{days} days late"
    BadLine(line: bad) => "Unreadable: {bad}"
    TooLate as problem => problem.message
  }
}
```

An error in a pattern is written like a [case](choosing.md#fields-of-a-case): its name, and optionally its values fitted by name. Three forms are common:

| Pattern | Gives you |
| --- | --- |
| `BadLine` | Nothing. The error is recognized and its values are dropped |
| `BadLine(line)` or `BadLine(line: bad)` | The error's values, by name |
| `BadLine as problem` | The whole error, with `problem.message` and its fields |

Every listed error needs a branch, by the same coverage check as any `match`:

```text
loans.lid:14:3: this match has no branch for TooLate
    match checked("3") {
    ^
```

When someone adds an error to a function's `fails` list, the checker points at every `match` on a call to it.

### Handling some errors and passing on others

A branch can handle an error, or give it back unchanged with `fail` and the name that `as` made:

```lidra
fn lenient(line: Text) -> Int fails BadLine {
  match checked(line) {
    days => days
    TooLate => 60
    BadLine as problem => fail problem
  }
}
```

`lenient` turns `TooLate` into a value and passes `BadLine` on, so it lists only `BadLine`.

### A function that gives nothing

When the call gives no value, the `match` has branches for the errors only. What follows the `match` runs when nothing went wrong:

```lidra
error Closed "The library is closed."

fn open_door(hour: Int) fails Closed {
  if hour < 9 { fail Closed }
}

fn main(terminal: system.Terminal) {
  match open_door(7) {
    Closed as problem => terminal.print(problem.message)
  }
  match open_door(10) {
    Closed => terminal.print("closed")
  }
  terminal.print("done")
}
```

```console
$ lidra run loans.lid
The library is closed.
done
```

A branch for "no error" is refused: `open_door(7) gives nothing, so its branches are only errors`.

## Several errors at once: the Error type

`A | B as problem` handles several errors in one branch. The name then has the type `Error`, which has `message` and no other field, since the errors may carry different values.

```lidra
error BadLine(line: Text) "Cannot read \"{line}\"."
error TooLate(days: Int) "{days} days is too many."
error Wrapped(why: Text) "Could not check: {why}"

fn log(terminal: system.Terminal, problem: Error) {
  terminal.print("log: {problem.message}")
}

fn again(terminal: system.Terminal, line: Text) -> Int fails BadLine, TooLate {
  match checked(line) {
    days => days
    BadLine | TooLate as problem => {
      log(terminal, problem)
      fail problem
    }
  }
}

fn wrapped(line: Text) -> Int fails Wrapped {
  match checked(line) {
    days => days
    BadLine | TooLate as problem => fail Wrapped(problem.message)
  }
}
```

Three uses of `Error` appear here:

- `Error` is a type for a parameter, a field or an item of a list. Any error is a value of it, so `log` accepts every error.
- `fail problem` gives back the original error unchanged. The checker counts the function as able to give back each error that the pattern lists, here `BadLine` and `TooLate`.
- `fail Wrapped(problem.message)` turns several low-level errors into one error of your own, which is how a module keeps its `fails` lists short.

`Error` cannot stand after `fails`, and `fail` cannot be given an `Error` that came from anywhere but an `as`:

```text
loans.lid:3:37: fails lists exactly which errors, and Error could be any
  fn bad(problem: Error) -> Int fails Error { fail problem }
                                      ^
```

There is no catch-all. A function that could give back "any error" would end the exact lists that make errors visible.

## Ending the program

`main` lists no errors, since nobody is above it to handle them. It handles each one. `system.exit` ends the program with an exit code from 0 to 125, and writes its words to standard error:

```lidra
fn run(terminal: system.Terminal, settings: system.Settings) fails BadLine {
  const days = try read_days(settings.words.first() else "none")
  terminal.print("{days} days")
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    BadLine as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run loans.lid 12
12 days
$ lidra run loans.lid soon
Cannot read "soon".
```

`exits 1` on the first line says which codes the function can end the program with. Any function can call `system.exit`, and each function above it lists the same codes, up to `main`. The first line of `main` therefore says every way a command-line program can end.

An exit gives the caller no chance to do something else. Use `fail` where a caller could handle the trouble, and `system.exit` where the program cannot go on.

## Errors of a function you were given

A function that takes another function usually fails with whatever that function fails with. A type name in angle brackets, written after `fails` in the parameter's function type, stands for those errors:

```lidra
fn twice<E>(line: Text, read: fn(Text) -> Int fails E) -> Int fails E {
  try read(line) * 2
}

fn or_zero<E>(line: Text, read: fn(Text) -> Int fails E) -> Int {
  match read(line) {
    days => days
    E as problem => problem.message.characters.count
  }
}

fn run(terminal: system.Terminal) fails BadLine {
  const doubled = try twice(line: "4", read: read_days)
  const plain = twice(
    line: "four",
    read: fn(line) { line.characters.count },
  )
  const counted = or_zero(line: "x", read: read_days)
  terminal.print("{doubled} {plain} {counted}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    BadLine as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run loans.lid
8 8 16
```

`E` stands for the errors of the function given. `twice` called with `read_days` can fail with `BadLine` and needs `try`. Called with a function value that cannot fail, it cannot fail either, and takes no `try`. In a `match`, `E` is a pattern that covers every error it stands for, and `as` after it gives an `Error`.

This is how the standard library's `map`, `filter`, `find` and `sorted_by` are declared, which is why one `map` serves both functions that can fail and functions that cannot.

A function type without `fails` accepts only functions that cannot fail:

```text
loans.lid:15:40: strict takes a function that cannot fail, but this one can fail with BadLine
    const days = strict(line: "3", read: read_days)
                                         ^
```

## Errors the language gives back

Some errors come from operations and from the standard library, and are handled exactly like your own:

| Error | Given back by |
| --- | --- |
| `DivideByZero` | `/`, `quotient` and `remainder` with a divisor that may be zero |
| `NotANumber(text)` | `Int(text)` and `Decimal(text)` |
| `TooBig` | Making a smaller number type from a number that does not fit, and `plus`, `minus` and `times` |
| `NoSuchItem(at)` | `insert`, `remove` and `replace` on a list at a position that does not exist |
| `Type.rule` | Making or copying a value of a [type with rules](types.md#types-with-rules) |
| `NoSuchFile`, `FileError`, `NetworkError` and others | Functions that use an access |

```lidra
fn share(cents: Int, people: Int) -> Decimal fails DivideByZero {
  try cents / people
}

fn main(terminal: system.Terminal) {
  match share(cents: 1000, people: 0) {
    each => terminal.print("{each}")
    DivideByZero as problem => terminal.print(problem.message)
  }
}
```

```console
$ lidra run loans.lid
Can't divide by 0.
```

Division by zero is an error and not a bug because it usually comes from someone's input, and the check is short.

Every call to a library in another language can fail with that language's error, such as `JSError` or `PythonError`. [Access, crashes and unsafe](../interop/access-and-safety.md) covers them.

## Errors in tests

A test can call a function that can fail without `try`. If the function gives back an error the test did not expect, the test fails and shows the error's words. To assert that a call fails, write `fails` and the error after it, with or without its values:

```lidra
test read_days("12") == 12
test read_days("soon") fails BadLine("soon")
test read_days("later") fails BadLine
test read_days("never") == 0
```

```console
$ lidra test loans.lid
loans.lid:14:1: test failed
  test read_days("never") == 0
  ^
  read_days("never") gave back BadLine: Cannot read "never".
  module Loans: Tell a library what each reader owes.
```

[Tests beside the code](../testing/short-tests.md) covers the forms of `test`.

## Bugs: what should never happen

Sometimes the checker asks for an answer to a case that you know cannot arise. `bug "why"` is that answer. It says, in a sentence, why the case is impossible:

```lidra
fn last_order(orders: List<Text>) -> Text {
  orders.last() else bug "Checkout never sends an empty list."
}

fn main(terminal: system.Terminal) {
  terminal.print(last_order(["tea"]))
  terminal.print(last_order([]))
  terminal.print("never printed")
}
```

```console
$ lidra run loans.lid
tea
loans.lid:4:22: Checkout never sends an empty list.
  module Loans: Tell a library what each reader owes.
```

Like `fail`, `bug` can stand wherever a value of any type is expected. Unlike `fail`, it is not listed anywhere and cannot be handled: if it runs, the belief in its sentence was wrong, and the program reports the line, the sentence and the goal, and ends with exit code 101. The sentence is required: `this bug does not say why it should be impossible`.

A few operations are bugs by themselves: an `Int` sum too big to hold, assigning to a list position that does not exist, and recursion that goes too deep.

Inside an [action](apps.md) of an app, a bug does less damage. The action is abandoned, the state stays as it was before the action, the bug is reported, and the app carries on.

`lidra intent` lists every `bug` of a program with its line and sentence, so the assumptions a program rests on can be read in one place:

```console
$ lidra intent loans.lid
module Loans: Tell a library what each reader owes.
bug on line 4: Checkout never sends an empty list.
```

### Error or bug

| Situation | Use |
| --- | --- |
| Input may be wrong, a file may be missing, a service may be down | An `error`, listed after `fails` |
| A value should have been checked earlier, and the code relies on that | `bug "why"` |
| A `match` or `else` branch that the program's own logic rules out | `bug "why"` |

When in doubt, use an error. A bug that turns out to be reachable ends the program for its user.

## Closing things when an error leaves

A file that was opened must be closed whether the code after it fails or not. Lidra has no `finally` and no `defer`. A `with` block names what it opens and closes it on every way out, including an error passed on by `try`. [Opening and closing with with](closing-things.md) covers it.

## See also

- Next: [Apps: state and actions](apps.md), which also covers what an error or a bug does to state
- [Choosing: if and match](choosing.md), patterns and coverage
- [Operators](operators.md#else-for-a-missing-value), `else fail` and `else bug`
- [Evaluation, errors and bugs](../reference/evaluation.md), the exact run-time rules
- [Declarations](../reference/declarations.md), the grammar of `error` and `fails`
