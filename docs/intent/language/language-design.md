---
prefix: LANG
---
# Language

Status: approved by the owner, except for the sections Files and Intent, which wait for approval.

## Context and Design Philosophy

This component defines what every Lidra file shares: files, names, intent,
functions and tests, as far as hello world needs them. The
[apps design](../apps/apps-design.md) adds programs that remember. Seven designs
hold the rest of the language as one set:
[expressions](../expressions/expressions-design.md),
[control flow](../flow/flow-design.md), [data](../data/data-design.md),
[doing things at once](../together/together-design.md),
[structure](../structure/structure-design.md),
[memory](../memory/memory-design.md) and
[screens](../screens/screens-design.md). Whatever none of them defines is an
error, never ignored.

## A whole program

```
module Hello "Greet someone. The smallest useful program."

fn greeting(name: Text) -> Text { "Hello, {name}!" }
test greeting("world") == "Hello, world!"

fn main(terminal: Terminal) { terminal.print(greeting("world")) }
```

## Files

A Lidra file is UTF-8 and ends in `.lid`. It starts with one
`module` or `app` line, which says what the file is for, and the rules and choices
under it. Everything else follows in any order. A function may be used
above the place it is defined. The structure design says how several files make
one program.

Names are unaccented letters, digits and `_`. Modules, apps, types, cases,
errors and views start with a capital; every other name starts with a small letter. A
line break ends a statement, with the few exceptions the expressions design
lists. Lidra's own words cannot be names:

```
goal rule choice module app state action fn type error const var test
import export keeps fails fail try match if else for in while break
continue return with together bug and or not is to until as true false
recursive ends view keyed
```

## Intent

`module Name "why"` names a file and states its goal, which everything in the file
serves. `module Name in Other` says that the file serves the goal of another
module, and `module Name in Other "why"` that its own goal is a part of the
other's. A file with neither is an error, and so are an empty goal and an `in` that
leads nowhere, because a broken link is the failure Lidra exists to prevent. The
[structure design](../structure/structure-design.md) says how files join up. An
`app` line has the same form.

`goal "why"`, with no name, stands on one function, action, view or type.

There are no comments. A note for the next reader belongs in a reason, where it is
attached to the code and checked.

## Types

Hello world needs two. The [types design](../types/types-design.md) holds the
full set.

| Type | Values |
|---|---|
| `Text` | Unicode text, written `"like this"` |
| `Terminal` | The right to print. Only `main` is given one |

Inside quotes, `{name}` inserts a value. The expressions design has the rules and
the escapes.

## Functions

`fn name(param: Type) -> Type { body }`. The body is one or more expressions, one
per line, and the last is the result. A function without `-> Type` gives nothing
back, and its last expression must give nothing too. An earlier expression that
gives a value is an error, since that value would be lost. `fails`, `goal`,
`rule`, `choice` and `keeps` may stand on indented lines of their own before the `{`.

`terminal.print(text)` prints the text and a line break. Values given to a call
are worked out from left to right, so printing always happens in the order it is
read.

A program that runs has one `fn main`, whose parameters are the access it needs:
`fn main(terminal: Terminal)`. A file without `main` can still be checked. Code
cannot create access, so a function that prints shows it in its parameters.

The flow design says when a function may call itself.

## Layout

There is one layout, so that a line number points at one thing. `lidra check` puts
the program's files into it before anything else and says so.

- One statement to a line, at most 80 characters wide. Only a long text may pass that.
- A call, list, map or function's first line is either on one line or has every
  value on its own line, with a comma after the last. It is split when it would not
  fit, and whenever it has two or more values and one is an `fn`. A lone value that
  can be split itself stays: `Set([` and `send(fn(text) {` open one block, not two.
- A chain of calls that does not fit starts a line at each `.` after the first call.
- A block with several statements, or with another block inside, starts a new line
  after `{`. A block with one short statement stays on its line.
- `{` ends the line of what it belongs to, except after lines that start with `fails`,
  `goal`, `rule`, `choice`, `keeps`, `ends` or `untested`, where it stands alone. Each block is two spaces further in.

```
terminal.run(
  read,
  show,
  start: saved,
  save: fn(todo) { try save(files, todo) },
)
```

## Values that stay and values that change

Two words name a value:

```
const vat = 0.2

fn total(prices: List<Decimal>) -> Decimal {
  var sum = 0.0
  for price in prices { sum = sum + price }
  sum * (1 + vat)
}
```

`const` never changes, all the way down: a `const` list cannot gain or lose an
item. `var` may change, and exists only inside the function that made it. A
`var` that never changes is an error that suggests `const`. Parameters are
`const`. An app's `state` changes only in an `action`.

A value given to a function or another name is a separate value, so changing one
never changes the other. The compiler skips the copying whenever nobody could
tell.

A `const` outside a function is worked out while building and stored in the
program. It may call Lidra functions, but not a library in another language.
Inside a function, the compiler does the same when everything needed is already
known. No word is needed to ask for it, because a Lidra function given the same
values always gives the same result.

## Tests

`test` and a condition, such as `test left == right`, passes when the condition
holds. A test has no parameters and is given no access, so it cannot print. The
structure design lists the other kinds of test.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Comments | None | `//` comments | Nothing checks a comment, so it drifts. The error points to `goal`, `rule` and `choice` instead |
| Where a file's goal stands | On the `module` or `app` line | A named `goal` block, and `module Name for Goal` | The name would be written twice, and one name could mean a goal and a module |
| | | One module over a folder of files | A file would no longer state its own reason and everything it uses |
| A module with no code, and none in it | Error | Warning | It is stale intent, or code that was forgotten |
| Result of a function | Last expression; `return` only to leave early | `return` everywhere | One way to write each ending. The flow design has the rule |
| Letters in names | A to Z without accents | Any alphabet | Letters from different alphabets can look the same, and some alphabets have no capitals. A text can hold anything |
| Unused value | Error | Ignore it | It is nearly always a mistake |
| Fixed and changeable | `const` and `var` | `let` for one of them; a third word for build-time values | `let` means changeable in JavaScript and fixed in Rust and Swift, so it would mislead. Build-time values need no word: the compiler can tell |
| Where `var` may live | Inside one function | Whole file | A changeable value others can reach is hidden state |
| Name for terminal access | `Terminal` | `Console` | One word for one thing across all examples |

## Open Questions & Future Decisions

Nothing is open in this component. The seven designs named at the top carry their
own lists.
