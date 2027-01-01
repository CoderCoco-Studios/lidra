---
prefix: ERR
---
# Errors

Status: approved by the owner, apart from errors of other languages, and what `main` does with an error, which waits for approval.

## Context and Design Philosophy

An error in Lidra is something a function gives back, not something it throws.
Every function says which errors it can give back, so whoever calls it, agent or
person, knows what to handle without reading its body.

## Declaring and returning an error

```
error NoSuchOrder(id: OrderId) "No order has this number."

fn average(total: Decimal, count: Int) -> Decimal fails DivideByZero {
  if count == 0 { fail DivideByZero }
  total / count
}
```

`error` declares one, with words saying what went wrong and any values that help
explain it. `DivideByZero` and `NotANumber` are built in. `fail` ends the function and gives the error back. After `fails`
comes every error the function can give back.

The list is checked both ways. Giving back an unlisted error is a checker error,
and so is listing one that can never happen, so the list stays true.

A function whose every path ends in `fail` needs no special type. A `fail` can
stand wherever a value is expected, because nothing after it runs.

## Handling an error

A call that can fail must be handled where it is made, in one of two ways:

```
const each = try average(total, count)

const each = match average(total, count) {
  value => value
  DivideByZero => 0
}
```

- `try` passes the error up. The calling function must list it too. One `try`
  covers every call in the expression after it, but none inside braces.
- `match` deals with it. Every listed error needs a branch.

Ignoring one is a checker error. `main` cannot list errors, so it handles each
one, and [`system.exit`](../access/access-design.md#how-a-program-ends) ends the program with a code.
A test may call a function that fails; an error it did not expect fails the test,
and `test average(total: 1, count: 0) fails DivideByZero` expects one. In an app, an `action` that fails leaves the state as it was.

## An error is a value

An error is data, with its values as fields and its words as `message`. In a
`match` it is written as a case:

```
match load(files) {
  orders => orders
  NoSuchOrder(id) => fail Missing(id)
  NoSuchFile | FileError as problem => fail Unreadable(problem.message)
}
```

`as` names the error, and `fail problem` gives it back as it is, counting as each
error its pattern lists. When `as` names one of several, the name has the type
`Error`, which every error fits and which has only `message`. `Error` can be a
parameter or a field, so that errors can be collected and shown. It cannot stand
after `fails`, where the list stays exact. A test can expect an error with its
values: `fails NoSuchOrder(id)`.

## Operations that can fail

| Operation | What happens |
|---|---|
| `/`, `quotient` and `remainder` with `Int` or `Decimal` | `fails DivideByZero`, unless the checker can see the divisor is not zero: a number in the code, or a value already tested against zero |
| Making a smaller number, such as `UInt8(n)` | `fails TooBig` |
| Making a named type or record that has rules | `fails` with the rule's name, as `Email.has_at` |
| Reading an item from a list or map | Gives an `Option`; nothing fails |

## Bugs

Three things can go wrong in almost any line: an `Int` or `Decimal` growing past
its limit, memory running out, and a function calling itself without end. Listing
them would put the same words on nearly every function and hide the errors that
matter. They are treated as bugs in the program, as are writing to a list
position that does not exist and `bug "why"` in the code:

- The current `action` is abandoned and the state stays as it was. The app
  reports the bug, with the line and goal, and carries on.
- In a program without an app, the program ends with that message and exit code 101.

No code can catch a bug part way, so nothing continues with half-finished work.
Where a very large number is a real possibility, `a.plus(b)`, `a.minus(b)` and
`a.times(b)` do the same sum but `fails TooBig`, and are handled like any error.

## Errors from other languages

Every call to a library in another language can fail, and always says so. Lidra
cannot see inside the library, so no import can promise otherwise.

```
import slugify from js "slugify" for Blog

fn address(title: Text) -> Text fails BadTitle {
  match slugify(title) {
    text => text
    JSError as e => fail BadTitle(e.message)
  }
}
```

**One wrapper, one kind per language.** `JSError`, `PythonError`, `JavaError`, `RustError`,
`GoError` and `CError` are kinds of `ExternalError`. A function lists the kind it
can give back, or `ExternalError` to cover several. All have the same fields:

| Field | Holds |
|---|---|
| `library` | The package, such as `slugify` |
| `name` | The library's own name for it, such as `RangeError`, if it has one |
| `code` | Its code, such as `ENOENT`, if it has one |
| `message` | Its words |
| `trace` | Where it happened inside the library, if known |

**Errors we recognize.** Where the name, code or type makes the meaning plain, an
import can turn it into one of the program's own errors:

```
import read_file from js "node:fs/promises" for Notes
  error ENOENT as NoSuchFile
```

Calls then fail with `NoSuchFile` or `JSError`. The wrapper stays on the list,
because there may always be an error nobody predicted. JavaScript can throw
anything, even plain text; a thrown value with no structure keeps its text as
the `message`.

**What each language reports.** A throw in JavaScript or Java, a returned error in
Rust or Go, a panic in Rust or Go, and a value that cannot cross exactly all
become the wrapper. C has no standard way, so its typings say which results mean
an error.

**Crashes.** A crash in a library is reported the same way, because the library
is sealed or runs in a helper program outside Lidra's own. The libraries design covers this,
and the `unsafe` import that gives it up for speed.

## Being called

A Lidra function called from another language reports its errors in that
language's way: an exception in JavaScript and Java, a `Result` in Rust, an
`error` in Go.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Reporting an error | Given back, and listed after `fails` | Thrown | A throw is invisible where it is called, so an agent misses it |
| `Result` type | None; `fails` is the only form | `Result<T, E>` with `Ok` and `Err` | Two ways to say the same thing |
| Type for "never returns" | None | Kotlin's `Nothing`, Rust's `!` | `fail` already fits anywhere, and the list says what is given back |
| Overflow | A bug | Listed on every sum; carried on with a wrong number | The first buries the useful errors; the second is wrong without saying so |
| Outside calls | Always can fail | Trust an import that says a call never fails | A library's types do not say what it throws, and a later version may differ |
| Kinds of outside error | One per language, with the same fields | One for all; a separate shape for each | The kind says where to look; the same fields mean one way to handle them |
| Division by zero | Listed | A bug | It usually comes from someone's input, and the check is short |

## Open Questions & Future Decisions

Nothing is open in this component. The
[data design](../data/data-design.md) covers a function that can fail given to
another function, such as `map`.
