---
title: Layout and naming conventions
summary: The one layout that lidra check puts every file in, the naming rules the checker enforces, and the order in which a file is written.
---

Lidra has one layout for source code, and you do not choose it or configure it. `lidra check` rewrites the files of your program into that layout before it checks them. There are no style options, no settings file, and no second formatter.

This page describes what the layout does, so that the rewritten file never surprises you, and then the conventions that the layout does not cover: how things are named and in what order a file is written. Some of those are enforced by the checker. The rest are what the standard library and the examples follow.

:::why
With one layout, a line number points at one thing, and a change in version control shows only what changed in meaning. Agents and people can write code as roughly as they like, and what is stored is always the same shape. "One way over many" is one of Lidra's tenets.
:::

## How the layout is applied

`lidra check file.lid` does three things in order: it reads the file and every file of the program it imports, writes each one back in the layout if it differs, and then checks them. It says which files it rewrote:

```console
$ lidra check fees.lid
Put fees.lid in Lidra's layout: 37 lines changed.
OK: 2 goals, 2 functions, 2 tests (2 run)
$ lidra check fees.lid
OK: 2 goals, 2 functions, 2 tests (unchanged)
```

Facts worth knowing:

- **Only `lidra check` rewrites files.** `lidra test`, `lidra run` and `lidra build` read the files as they are and leave them alone.
- **A file already in the layout is not written**, so its modification time does not change.
- **The layout changes nothing but spaces, line breaks, commas at the end of a line, and two short forms** described below. It never renames, reorders or removes anything.
- **A file that cannot be read as Lidra is left as it is.** A syntax error is reported, and the layout is applied once the file can be read. A file with other problems, such as a type error, is laid out first and then reported.
- **Packages you import are not rewritten.** Only the files of your own program are.

:::warning
After `lidra check` has run, the file on disk may differ from what your editor or agent holds. Read it again before you edit it further.
:::

## Before and after

This file is valid Lidra, written carelessly:

```lidra
goal Fees "Tell a library what each reader owes."
    rule top_fee "One book never costs more than 5."
module Fees for Fees
import Loan,Kind from Loans


const   per_day=0.25
const most = 5
type Reader {name: Text, loans: List<Loan>}
type Standing = Good | Warned(times: Int) | Blocked
error TooMany(count: Int)   "A reader has {count} books, and 3 is the most."
fn fee(loan: Loan) -> Decimal keeps top_fee {
  var rate = per_day
  if loan.kind is Kind.Film { rate = rate * 2 }
  var total = rate*loan.days_late



  total = total + 0
  if total>most { most } else { total }
}
test top_fee: fee(Loan(reader: "Ann", days_late: 90, kind: Kind.Book)) == 5
fn owed(reader: Reader, standing: Standing, today_is_a_holiday: Bool) -> Decimal fails TooMany {
  if reader.loans.count > 3 { fail TooMany(count: reader.loans.count) }
  var sum: Decimal = 0
  for loan in reader.loans { sum = sum + fee(loan: loan) }
  const names = reader.loans.filter(fn(loan) { loan.days_late > 0 }).map(fn(loan) { loan.reader }).sorted().join(", ")
  if names.is_empty() or today_is_a_holiday { return 0 }
  match standing { Good => sum
    Warned(times) => sum + times
    Blocked => sum * 2 }
}
test owed(reader: Reader(name: "Ann", loans: []), standing: Good, today_is_a_holiday: false) == 0
```

After `lidra check`:

```lidra
goal Fees "Tell a library what each reader owes."
  rule top_fee "One book never costs more than 5."

module Fees for Fees

import Loan, Kind from Loans

const per_day = 0.25
const most = 5

type Reader {
  name: Text
  loans: List<Loan>
}

type Standing = Good | Warned(times: Int) | Blocked
error TooMany(count: Int) "A reader has {count} books, and 3 is the most."

fn fee(loan: Loan) -> Decimal
  keeps top_fee
{
  var rate = per_day
  if loan.kind is Kind.Film { rate *= 2 }
  var total = rate * loan.days_late

  total += 0
  if total > most { most } else { total }
}
test top_fee: fee(Loan(reader: "Ann", days_late: 90, kind: Kind.Book)) == 5

fn owed(reader: Reader, standing: Standing, today_is_a_holiday: Bool) -> Decimal
  fails TooMany
{
  if reader.loans.count > 3 { fail TooMany(count: reader.loans.count) }
  var sum: Decimal = 0
  for loan in reader.loans { sum += fee(loan) }
  const names = reader.loans.filter(fn(loan) { loan.days_late > 0 })
    .map(fn(loan) { loan.reader })
    .sorted()
    .join(", ")
  if names.is_empty() or today_is_a_holiday { return 0 }
  match standing {
    Good => sum
    Warned(times) => sum + times
    Blocked => sum * 2
  }
}
test owed(
  reader: Reader(name: "Ann", loans: []),
  standing: Good,
  today_is_a_holiday: false,
) == 0
```

The sections below give the rule behind each change.

## Lines, spaces and indentation

- **One statement to a line.** There is no `;`.
- **Lines are at most 80 characters wide.** Only a text that is longer than that may pass it, because a text is never split.
- **Indentation is two spaces** for each level. Tabs in the source are replaced.
- **One space** stands around `=`, `->`, `=>` and every infix operator, after each comma and after each colon. None stands inside parentheses or square brackets, or before a comma or colon. One space stands inside the braces of a block on one line: `{ rate *= 2 }`.
- **Blank lines.** A blank line that you write between two statements or two declarations is kept, and several in a row become one. The layout itself puts one blank line before the `module` or `app` line, before the imports, after the last import or state, and between two declarations when either takes more than one line.

A test is the exception to the last rule. A test written directly under a function stays directly under it, with no blank line, so that the proof visibly belongs to the code. A blank line that you put before a test is kept.

## Blocks

A block is the code between `{` and `}`.

- A block with one short statement stays on the line of what it belongs to: `if total > most { most } else { total }`.
- A block with more than one statement, with another block inside, or that would pass 80 characters, goes on lines of its own, two spaces further in, with `}` on a line of its own.
- The blocks of one `if` are laid out alike. If the `else` block needs several lines, the first block is opened up as well:

```lidra
fn pick(n: Int) -> Text {
  if n > 0 {
    "more"
  } else {
    const m = 0 - n
    "{m} less"
  }
}
```

- The branches of a `match` each start a line, however short they are.
- An empty block is written `{}`.

## Function headings

The first line of a function holds its name, parameters and result. What follows depends on what else the function carries:

| The function has | Layout |
| --- | --- |
| Nothing more | `{` ends the first line |
| `fails`, and it fits on the first line | `fails` stays on the first line, and `{` ends it |
| `fails`, and it does not fit | `fails` goes on a line of its own, two spaces in |
| A `goal`, `rule` or `choice` of its own, or `keeps`, `ends` or `untested` | Each on a line of its own, two spaces in |

Whenever any such line stands under the first line, `{` stands alone on the line after them, at the left. `fee` and `owed` above show both cases. These clauses always come in the same order: `fails`, then `goal`, then `rule` and `choice`, then `keeps`, `ends` and `untested`.

The same holds for an `action` and a `view`. A `choice` under a `const`, `var` or `state` stands on the next line, two spaces further in.

## Calls, lists, maps and parameters

Anything written between brackets with commas is either all on one line, or has every value on a line of its own with a comma after the last one. There is nothing in between.

It is split in two cases:

1. It would pass 80 characters.
2. It has two or more values, and one of them is an `fn` or takes more than one line.

```lidra
test apply(
  items: [1, 2],
  work: fn(n) { n * 2 },
  times: 2,
) == [4, 8]
```

A lone value that can be split itself is the exception: it stays on the line of what holds it and is split instead. So a call with one function value opens one block, not two:

```lidra
test [1, 2].map(fn(n) {
  const twice = n * 2
  twice + 1
}) == [3, 5]
```

A record type always has each field on a line of its own. Commas between fields are accepted and removed. A choice type stays on one line while it fits, and otherwise puts each case on its own line, starting with `|`.

## Chains and long conditions

A chain of two or more calls joined by `.` that would pass 80 characters starts a new line at each call after the first, two spaces in:

```lidra
  const names = reader.loans.filter(fn(loan) { loan.days_late > 0 })
    .map(fn(loan) { loan.reader })
    .sorted()
    .join(", ")
```

Inside parentheses, a call or a list, a long row of operators, `and` or `or` can be split, and the line then ends after the operator. Outside brackets it is never split, because a new line ends a statement.

## Texts

A text is written back exactly as you wrote it. A text over several lines, between `"""` lines, moves with the code around it: its lines are indented to match, and the spaces they share at the left are not part of the text.

## Two short forms

The layout rewrites two things that are more than spacing. Both mean exactly the same before and after.

| You write | The layout writes | When |
| --- | --- | --- |
| `sum = sum + fee` | `sum += fee` | For `+`, `-` and `*`, and for `/` when the divisor is a written number other than zero |
| `fee(loan: loan)` | `fee(loan)` | A named argument whose value is a name spelled the same as the parameter |

## Naming rules that the checker enforces

The first letter of a name says what kind of thing it is, and the checker holds you to it.

| Starts with a capital | Starts with a small letter |
| --- | --- |
| Goals | Rules and choices |
| Modules and apps | Functions and actions |
| Types, and type parameters such as `T` | Parameters and fields |
| Cases of a choice type | `const`, `var` and `state` |
| Errors | Names made by a pattern, a loop or a `with` |
| Views | Names given to packed files |

```text
probe.lid:10:13: a case's name starts with a capital: book
  type kind = book | Film
              ^
  goal probe: Probe names.
probe.lid:14:7: a const's name starts with a small letter: MaxFee
  const MaxFee = 5
        ^
  goal probe: Probe names.
```

:::why
Patterns depend on this. In `match`, a name with a small letter always makes a new name, and a name with a capital always means a case or an error. Without the rule, misspelling a case would silently match everything.
:::

Four more rules about names are enforced:

- **The file is named after its module or app**, in lower case with `_` between words: `WordCount` lives in `word_count.lid`. See [Files, modules and imports](files-and-modules.md).
- **Lidra's own words cannot be names.** This catches short words such as `to`, `in`, `is` and `with`:

```text
long.lid:5:15: to is a Lidra word, so it cannot be a name
  type Parcel { to: Text, weight: Decimal, fragile: Bool }
                ^
  goal Long: Show how long things are split.
```

- **One name means one thing.** A name inside a function cannot repeat a function, constant, import or state that is usable there.
- **Every name is used.** A parameter, `const`, `var` or import that nothing uses is an error. Write `_` for a value that you do not need.

[Keywords and operators](../reference/keywords.md) lists the reserved words.

## Naming conventions

These are not enforced. They are what the standard library and the examples do, and following them makes your code read like the rest.

**Words in a name.** Names that start with a small letter join their words with `_`: `days_late`, `read_text`, `never_negative`. Names that start with a capital join them with capitals: `WordCount`, `NoSuchFile`. Lidra accepts `daysLate`, and nothing in the library is written that way.

**Functions are named for what they give.** A function that gives back a changed copy is named with a past participle, not a command, because nothing is changed in place: `sorted`, `trimmed`, `reversed`, `shuffled`, `joined`. A function that answers yes or no starts with `is_` or reads as a statement: `is_empty`, `contains`, `starts_with`. A conversion starts with `to_`: `to_text`.

**Actions are named as commands**, since they do change something: `add`, `clear`, `take`.

**Errors say what is wrong**, not that something is an error: `NoSuchFile`, `NotANumber`, `TooSlow`, `AlreadyThere`. The suffix `Error` is kept for errors that wrap many causes and carry a `why`, such as `FileError` and `NetworkError`.

**Rules and choices are named for what holds or what was picked**: `never_negative`, `adds_up`, `top_fee`, `whole_days`. The name appears after `keeps` and `test`, so it should read well there.

**Parameters carry the meaning at the call.** With two or more arguments, each is written with its parameter's name, so choose names that read as a phrase: `files.write_text(name:, text:)`, `within(low: 0, high: 5)`, `Pool.place(item:, into:)`. A local variable with the same name as the parameter can then stand alone: `fee(loan)`.

**Types are singular nouns**: `Order`, `Line`, `Payment`. A module is often the plural of its main type: `Orders` holds `Order`.

**Related files share a stem.** Long tests for `tea.lid` are in `tea.tests.lid`, and the typings of a library are in `typings/` with the ending `.types.lid`.

## The order of a file

The top of a file has a fixed order, which the reader enforces:

1. The goals, each followed by its rules and choices, indented two spaces.
2. The `module` line, or the `app` line followed by its `state` lines, indented two spaces.
3. The imports.

After that, declarations can stand in any order, and a function can use one that is declared further down. The layout never moves them. The examples and the standard library use this order, from what a reader needs first to what they need last:

1. Types.
2. Errors.
3. Constants.
4. Functions and actions, each followed directly by the tests that prove it.
5. `main`.
6. Tests of the whole program: `after`, `typing`, `asking` and `doing` tests, and tests that prove a rule through several functions.

Within the functions, the examples put a function before the ones it calls where that reads well, and keep helpers next to their only caller.

A test goes directly under the function it tests, without a blank line. `lidra intent` and failure messages name tests by line, and a reader who opens a function sees its proof at once.

## There are no comments

Lidra has no comment syntax. A note about why code is the way it is goes in a `goal`, `rule` or `choice`, where the checker keeps it linked to the code and `lidra intent` shows it. [Intent: goals, rules and choices](intent.md) explains them.

## See also

- [lidra check](../tool/check.md), the command that applies the layout
- [Lexical structure](../reference/lexical-structure.md) in the language reference, for what a name can contain
- [Source files](../reference/source-files.md), for the required order of a file
- [Files, modules and imports](files-and-modules.md), for file names and imports
- [Intent: goals, rules and choices](intent.md), for where the reasons for code go
- [A one-page guide for agents](../agents/writing-lidra.md), which starts from the same conventions
