---
prefix: STR
---
# Structure

Status: approved by the owner, except for the sections Files and Reasons across files, which wait for approval.

## Context and Design Philosophy

This covers how a program is split into files, what one file shows another, what a
program may touch, and how reasons join up. An agent should know from a file's
first lines what it is for and what it uses.

## Files

A program is the file that holds `main` and every file it imports, directly or
through others, all in one folder. Each file holds one `module`, or the one `app`,
and is named after it: `word_count.lid` holds `WordCount`. A file has its `module` or `app` line with the
rules and choices under it, then its imports, then everything else in any order.

```
module Receipts in Shop "Every customer can prove what they paid."
  rule adds_up "A receipt always shows the total that was charged."

import Order, total from Orders
import slugify from js "slugify"

export fn receipt(order: Order) -> Text { ... }
```

A function, view, type, error or `const` is private to its file unless `export`
stands before it. Another file imports what it needs by name, so a reader sees
where each comes from. Importing a type brings its cases and fields. `from file
"logo.png"` packs a file ([looks](../looks/looks-design.md)). Two imported things
with one name are told apart by `as`: `import total as order_total from Orders`.
An import nothing uses is an error. Files cannot import each other in a circle.

**One name, one meaning.** A name made inside a function (a parameter, `const`,
`var`, or a name from a pattern or loop) cannot repeat any name already usable
there: another of those, a function, a `const` of the file, an import or a state.
A name that is never used is an error; `_` takes a value that is not needed.

## Reasons across files

`in Shop` puts a module under the module `Shop`, in `shop.lid` of the same folder:

| First line | The file serves |
|---|---|
| `module Shop "Sell tea over a counter."` | A goal of its own |
| `module Prices in Shop` | The goal of `Shop`, and nothing more needs saying |
| `module Receipts in Shop "Print what was paid."` | A goal of its own, which is a part of `Shop`'s |

So the modules of a folder form one or more trees, which `lidra intent` prints.
`in` is about reasons only. It gives a file nothing to use, which an import does, and
a module can be `in` the app.

`keeps` and `test` name a rule or choice of the file itself, or one of a module above
as `Shop.every_sale`. An imported function brings its reason along, so a message
about misusing it shows the rule it keeps.

**A goal over several modules** may need no code of its own. Its file then holds only the
`module` line and its rules and choices. Their tests stand in the modules below, so
checking or testing this file takes in every module of the folder that is under it.

## Reasons beside the code

A reason that belongs to one thing stands right on it, on lines of its own:

```
const most_per_book = 5
  choice five "The fee readers accepted. Ten lost: people stopped coming."

fn fee(days: Int) -> Decimal
  goal "What one late book costs its reader."
  rule top_fee "One book never costs more than the most."
{
  const each = 0.25
    choice by_day "Counts whole days. Hours lost: the desk writes only dates."
  (each * days).within(low: 0, high: most_per_book)
}
test top_fee: fee(90) == 5
```

| On | It can have |
|---|---|
| `fn`, `action`, `view`, `type` | One `goal`, which has no name, then any `rule` and `choice` |
| `const`, `var`, `state` | `choice` |

- **It belongs there without `keeps`.** What stands on a function counts as kept by it, in messages,
  `lidra intent`, `lidra cover` and what an agent is told. No other code can keep it: a reason that several
  share stands at the top of the file.
- **Its name is one of the file's.** A test proves it by that name, and no two reasons of a file share one.
- **A rule still needs a test.** A choice on a value needs none, since it promises nothing.
- **They come after `fails` and before `keeps`, `ends` and `untested`**, and the `{` or `=` that follows starts a line.
- **On an app**, the rules and choices of the `app` line come before the first `state`. A `choice` after a `state` is that state's.
- **A type made of another**, such as `type Cents: Int "Money in cents."`, has its reason after the type already, so it takes
  only `choice` lines. The `rule` lines under it check its value.
- **A tests file has none.** Its reasons are those of the program's file.

## Fixed values

A `const` can stand outside a function, `const vat = 0.2`. It holds only data and
is worked out while building. One that needs more than ten million loop turns and
calls is an error, so a build never hangs. There is no `var` outside a function.

## The app

A program has at most one app, and other files cannot import it. What it remembers
is in one place; a [view](../screens/screens-design.md) keeps only what it alone
shows. An app that grows moves its parts into modules: a type for that part's
data, and functions that take the old and give the new.

```
action add_line(line: Line) fails BasketFull { basket = try with_line(basket, line) }
```

The app's name is the type of its whole state. `Todo()` is the starting
state, and `Todo(tasks: saved)` one with a state given. `todo.after(action)` gives
the state after an action, or fails with any error the app's actions list. So a
program can run one action and end:

```
const changed = try saved.after(read(line, today))
```

`terminal.run` is built on it, and takes two more values for an app that keeps its
state somewhere:

```
terminal.run(
  read,
  show,
  start: try load(files),
  save: fn(todo) { try save(files, todo) },
)
```

`start` is the state to begin with. `save` is called with the new state after each
action that worked. If it fails, its words are shown and the state stays as it was
before the action, so what is shown is what was saved.

Two apps are two programs, and talk over the network or through files.

## What a program may touch

| Access | For |
|---|---|
| `Terminal` | Printing and reading lines |
| `Screen` | Showing views and taking presses |
| `Files` | Reading and writing files |
| `Network` | Other machines |
| `Clock` | The time, and waiting |
| `Random` | Numbers nobody can predict |
| `Settings` | Environment variables and command-line words |
| `Programs` | Starting other programs |

`main` asks for what it needs, `fn main(terminal: Terminal, files: Files)`, so one
line says all the program can reach through Lidra. Only `main` receives access,
and hands it on. It can hand on less: `files.inside("reports")` reaches only that
folder, and `net.only("api.example.com")` only that address.

`main` may list errors after `fails`. When it gives one back, the program writes
its words to standard error and ends with exit code 1.

**What a signature tells.** A function whose parameters are all data cannot tell
the time, roll dice or read a file. It gives the same answer for the same values,
which lets Lidra skip tests that nothing has changed. A function given access, a
function value or a record of functions can do whatever those can: a function
value keeps the access it was made with, and its type does not show it. Two things
lie outside the promise: an imported library ([high-level
design](../../high-level-design.md)) and a queue shared between tasks ([together
design](../together/together-design.md)).

## Proof

| Test | Passes when |
|---|---|
| `test total(order) == 12` | The condition holds. A comparison shows both sides when it fails |
| `test read("x") fails NotUnderstood` | The call gives back that error. It may be written with its values |
| `test after [add(2)] total == 2` | The condition on the state holds after the actions |
| `test typing ["2"] shows ["2"]` | The program answers each typed line as shown |
| `test asking [add("Tea")] shows ["1 open: Tea"]` | The program answers each call of an [agent](../agents/agents-design.md) as shown |
| `test doing [Press("=")] shows ["5"]` | The [screen](../screens/screens-design.md) shows each line after the steps |
| `test { ... }` | Its last line is true |
| `test for any order: Order { ... }` | Its last line is true for every value tried |

Any test may start with the name of the rule or choice it proves. A test needs no
`try`: an error it did not expect fails it.

Tests make their own access: `Files.mock(["a.txt": "hello"])`,
`Clock.mock()`, `Terminal.mock(typed: ["2"])`. A `typing` test runs `main`
with mock access to everything: no files, no other machines, a fixed time.

`for any` tries 100 values. It makes them from the type, always with awkward ones
such as an empty list, 0 and the largest number, keeping every rule of a named
type or record. `for any n in 1 to 100` picks from a range or list instead.
The same test always tries the same values, and shows the simplest that fails.

## Left out

There are no macros, decorators, code that inspects code, or code built on one
system and not another. Each lets a line mean what reading it cannot show. A
program that must differ by system asks `Settings` while it runs.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Public or private | Private unless `export` | A capital letter; `private` | Forgetting a word should show too little, not too much |
| `in` a module | Only says whose goal is served | Shares names as well, like a folder | The imports would no longer show everything a file uses |
| A file that serves another's goal | `in Shop`, with no words of its own | Every file states a goal | Small files would repeat the same sentence in other words |
| Imports | Every name listed | The whole module | The first lines show exactly what is used |
| A rule on a variable | Not allowed | Checked at each change | It would slow loops down. A rule about a value goes in its type, and is checked wherever that is used |
| A goal on a variable | Not allowed | Allowed | Its name says what it is for, and nothing could check the goal |
| A reason on a function | Belongs to it alone | Others may `keep` it | A reader of the other function would have to find this one first |
| Reusing a name | Error | An inner name hides the outer | A function's name alone is a value, so a hidden name changes what a line means |
| Apps in a program | One | Several that send each other messages | State spread over several apps can disagree with itself |
| Keeping state | `start` and `save` where the app is run | A word on the `state` line | Saving needs `Files`, which only `main` can hand over |
| When saving fails | The action is undone | Keep the change and show the error | The screen would show what the file does not hold |
| Errors from `main` | Listed; exit code 1 | None allowed | A command-line tool must be able to end badly, and the first line then says how |
| Access | Given to `main` and handed on | Reached from anywhere | The parameters show what a function can do |
| Access held by a function value | Not shown in its type | A mark on every such type | A record of functions could then not stand in for the real thing in a test |

## Open Questions & Future Decisions

### Deferred
1. Using a Lidra package from someone else, and its versions: phase 6, beside
   libraries in other languages.
2. How each access works, and which of the standard library's names need an
   import: the standard library design.
3. Values for `for any` when a type's rules are rarely kept by chance.
