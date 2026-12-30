---
title: "Intent: goals, rules and choices"
summary: How a Lidra program states what it is for, what must always hold and what was decided, and how the checker ties those reasons to code and tests.
---

Every Lidra file says why it exists before it says what it does. A `goal` states what a part of the program is for. A `rule` states something that must always hold. A `choice` states what was decided, and what lost. Together they are the program's intent, and they are part of the language: the checker reads them, links them to code and tests, and prints them in its messages.

Other languages keep this information in comments, commit messages and design documents. Nothing checks those, so they drift away from the code. Lidra has no comments. The only place to write a reason is a place where the checker can hold you to it.

This page builds one small program and shows each part of intent on it: where reasons stand, how code and tests link to them, what the tool says when a link is missing, and what it says when a rule is broken.

## A goal starts every file

The smallest Lidra file is a goal, a module that serves it, and some code.

```lidra
goal Bill "Split a bill so that nobody feels cheated."
  rule adds_up "The shares add up to the whole bill."
  choice first_pay_more "Leftover cents go to the first people. Rounding up lost: the table would overpay."

module Bill for Bill

fn shares(cents: Int, people: Int) -> List<Int> fails DivideByZero
  keeps adds_up, first_pay_more
{
  const each = try cents.quotient(people)
  const left = try cents.remainder(people)
  var out: List<Int> = []
  for at in 0 until people {
    out = out.add(if at < left { each + 1 } else { each })
  }
  out
}

fn main(terminal: Terminal) fails DivideByZero {
  for share in try shares(cents: 1000, people: 3) { terminal.print("{share}") }
}
```

The first three lines are the intent:

| Line | Form | Meaning |
| --- | --- | --- |
| `goal Bill "..."` | `goal`, a capitalized name, one sentence | What this part of the program is for |
| `rule adds_up "..."` | `rule`, a lower-case name, one sentence | Something that must hold after every change to the code. It needs a test |
| `choice first_pay_more "..."` | `choice`, a lower-case name, one or two sentences | What was picked, and the alternative that lost with the reason it lost |

Rules and choices stand under their goal, two spaces in. `module Bill for Bill` then says that the module `Bill` serves the goal `Bill`. The two names are often the same, and do not have to be.

A file without a goal is not a Lidra file:

```text
tea.lid:1:1: a file starts with a goal
  module Tea for Tea
  ^
```

:::why
An agent that opens a file can read what the code does. It cannot read what the code is for, what must never break, or which odd-looking parts are deliberate. Putting those three answers first, in a form the checker enforces, means that the reader meets them before the code and that they cannot go stale without the tool saying so.
:::

### Writing a good rule and a good choice

A rule is a promise that a test can prove: "The shares add up to the whole bill." A sentence that no test could decide, such as "The code is clean", is not a rule.

A choice records a decision that looks arbitrary without its reason. Write what was picked, then what lost and why. The losing alternative is the valuable half: it tells the next reader which "improvement" was already considered and turned down. In the example, an agent that wants to round every share up finds that idea named and rejected on line 3.

## Code links to reasons with keeps

`keeps` on a function names the rules and choices that the function upholds:

```lidra
fn shares(cents: Int, people: Int) -> List<Int> fails DivideByZero
  keeps adds_up, first_pay_more
{
```

The link works in both directions. A reader of `shares` sees which promises depend on it. A reader of the goal can ask the tool which code stands behind each promise.

`keeps` must name a rule or choice that exists:

```text
tea.lid:7:9: there is no rule or choice called fare
    keeps fare
          ^
  try: fair
  goal Tea: Price tea.
```

`keeps` can stand on a function, an action, a view and a type. On a type it goes on the first line, before the brace: `type Loan keeps named { ... }`.

## Tests prove reasons

Run the program as it stands:

```console
$ lidra run bill.lid
bill.lid:2:8: warning: rule adds_up has no test
    rule adds_up "The shares add up to the whole bill."
         ^
  goal Bill: Split a bill so that nobody feels cheated.
334
333
333
```

The program runs, and the tool warns that a rule has no proof. A rule without a test never goes quiet: `lidra check` lists it under `Not proved yet`, `lidra run` warns on every run, and `lidra test` fails.

```console
$ lidra test bill.lid
bill.lid:2:8: rule adds_up has no test
    rule adds_up "The shares add up to the whole bill."
         ^
  goal Bill: Split a bill so that nobody feels cheated.
```

A test proves a rule or a choice by naming it before a colon. Tests stand right after the code they test:

```lidra
test adds_up: shares(cents: 1000, people: 3).sum() == 1000
test first_pay_more: shares(cents: 1000, people: 3) == [334, 333, 333]
test for any cents in 0 to 100000, people in 1 to 50 {
  shares(cents, people).sum() == cents
}
```

The first two tests each prove one reason. The third has no name before a colon: it is an ordinary test that proves nothing by name. With the tests in place:

```console
$ lidra test bill.lid
OK: 1 goal, 2 functions, 3 tests (3 run)
```

The difference between the two kinds of reason is how hard the tool presses:

| Reason | Without a test |
| --- | --- |
| `rule` | `lidra check` lists it, `lidra run` warns, `lidra test` fails |
| `choice` | `lidra check` and `lidra intent` list it as not proved yet. Nothing fails |

[Tests beside the code](../testing/short-tests.md) covers every form a test can take.

### The proof has to reach the code

Naming a rule in a test is not enough. The test must run the code that keeps the rule. Here the test for `top_fee` calls a different function:

```lidra
fn fee(days: Int) -> Decimal
  keeps top_fee
{
  (0.25 * days).within(low: 0, high: 5)
}

fn other() -> Int { 5 }
test top_fee: other() == 5
```

```console
$ lidra test fees.lid
fees.lid:6:4: no test of rule top_fee runs fn fee, which keeps it
  fn fee(days: Int) -> Decimal
     ^
  goal Fees: Tell a library what each reader owes for late books.
```

The checker also refuses the escape hatch `untested` on such a function: `fee keeps the rule top_fee, so a test has to run it`.

## When a rule is broken

Suppose someone decides that rounding every share up is simpler, and changes the loop:

```lidra
  for _ in 0 until people {
    out = out.add(if left > 0 { each + 1 } else { each })
  }
```

The tests that prove the reasons fail, and each failure prints the reason it was proving:

```console
$ lidra test bill.lid
bill.lid:18:1: test failed
  test adds_up: shares(cents: 1000, people: 3).sum() == 1000
  ^
  shares(cents: 1000, people: 3).sum() gave 1002
  expected 1000
  rule adds_up: The shares add up to the whole bill.
  goal Bill: Split a bill so that nobody feels cheated.
bill.lid:19:1: test failed
  test first_pay_more: shares(cents: 1000, people: 3) == [334, 333, 333]
  ^
  shares(cents: 1000, people: 3) gave [334, 334, 334]
  expected [334, 333, 333]
  choice first_pay_more: Leftover cents go to the first people. Rounding up lost: the table would overpay.
  goal Bill: Split a bill so that nobody feels cheated.
```

Read the message from the top down: the line, what the code gave, what was expected, the rule or choice that the test proves, and the goal above it. The last two lines are the point of the design. The message does not only say that a number is wrong. It says which promise the change broke, and the choice's text says that this exact alternative already lost.

`lidra run` runs the tests first and does not start a program whose tests fail, so the same message appears there.

:::warning
When a rule's test fails, fix the code. Changing the rule, the choice or the proving test changes what the program promises, and that decision belongs to the person who owns the program.
:::

### Reasons in every message

Intent appears in problems of every kind, not only in failed tests. A problem inside a function that keeps a rule shows that rule, so a type error arrives with the reason the line exists:

```console
$ lidra check fees.lid
fees.lid:9:38: within needs a Decimal for high, but got a Text
    (0.25 * days).within(low: 0, high: "5")
                                       ^
  its goal: What one late book costs its reader.
  rule top_fee: One book never costs more than 5.
  goal Fees: Tell a library what each reader owes for late books.
```

The same lines appear when the problem is in a call to an imported function that has a goal or keeps a rule.

## Where a reason can stand

Reasons stand at the top of a file, or directly on the code they are about.

| Place | What it takes |
| --- | --- |
| The top of a file | `goal` with a name, and under it `rule` and `choice`, each with a name |
| An `fn`, `action`, `view` or `type` | One `goal` without a name, then `rule` and `choice` lines. Also `keeps`, which points at the top of the file |
| Inside a type | A `rule` with code in braces. The program runs it each time a value is made |
| A named type, such as `type Days: Int "..."` | The sentence in quotes is its goal. Then `choice` lines, and rules with code |
| A `const`, `var` or `state` | `choice` only |
| An import of a library in another language | `rule` (see [Using libraries from other languages](../interop/overview.md)) |
| A tests file | None |

### Reasons on functions, types and values

A reason that concerns one function belongs on that function, where a reader who opens only that function sees it.

```lidra
goal Fees "Tell a library what each reader owes for late books."

module Fees for Fees

const most_per_book = 5
  choice five "The fee readers accepted. Ten lost: people stopped coming."

type Days: Int "How many days late a book is."
  choice whole "Whole days. Hours lost: the desk writes only dates."
  rule not_negative "A book is never late by less than nothing." { value >= 0 }

type Loan
  goal "One book that one reader took home."
  rule has_reader "Every loan names its reader."
{
  reader: Text
  late: Days
}

fn fee(days: Int) -> Decimal
  goal "What one late book costs its reader."
  rule top_fee "One book never costs more than the most."
{
  const each = 0.25
    choice by_day "Counts whole days. Hours lost: the desk writes only dates."

  (each * days).within(low: 0, high: most_per_book)
}
test top_fee: fee(90) == 5
test has_reader: Loan(reader: "Ann", late: Days(2)).reader == "Ann"

fn main(terminal: Terminal) { terminal.print("{fee(3)}") }
```

The clauses of a function come in a fixed order after its first line: `fails`, then `goal`, then `rule` and `choice`, then `keeps`, `ends` and `untested`. When any clause other than `fails` is present, the `{` starts a line of its own. Writing them out of order is a problem: `goal, rule and choice come before keeps and ends`.

These properties follow from where the reason stands:

- **No `keeps` is needed.** A function or type keeps every rule and choice written on it.
- **The proof is the same.** A rule on a function still needs a test that names it, and `lidra test` fails without one.
- **A choice on a value needs no test.** A `choice` under a `const`, `var` or `state` records a decision and is never listed as unproved.
- **Names are unique in the file.** Two reasons cannot share a name, wherever they stand: `there is already a rule called fair`.
- **A reason on a function is private to it.** Other code cannot `keeps` it.

That last point has its own message:

```console
$ lidra check fees.lid
fees.lid:14:9: top_fee stands on fee. A reason that more than one keeps goes at the top of the file
    keeps top_fee
          ^
  rule top_fee: One book never costs more than 5.
  goal Fees: Tell a library what each reader owes for late books.
```

:::why
A reason that two functions share goes at the top of the file because a reader of the second function would otherwise have to find the first one to learn what it keeps. The top of the file is the one place every reader has already seen.
:::

### Why a value takes only a choice

A `const`, `var` or `state` accepts `choice` and nothing else. The checker explains each refusal:

```text
tea.lid:6:3: a const takes only a choice. Its name says what it is for
    goal "The tax."
    ^
```

```text
tea.lid:6:3: a const takes only a choice. A rule about a value goes in its type, which checks it wherever it is used
    rule low "The tax is low."
    ^
```

A goal on a variable would repeat its name, and nothing could check it. A rule on a variable would have to run at every assignment. A rule about a value belongs in the value's type, where the program checks it each time such a value is made. [Types](types.md#types-with-rules) shows how.

### Rules with code

A rule inside a type has a body, and is enforced by the program itself, not by a test:

```lidra
type Days: Int "How many days late a book is."
  rule not_negative "A book is never late by less than nothing." { value >= 0 }
```

Making a `Days` from a number that breaks the rule gives back the error `Days.not_negative`, whose message is the rule's sentence. Because the program checks such a rule on every value, it needs no proving test and `lidra intent` does not list it as unproved.

## Goals inside goals

A program with several files has several goals. `goal A in B` places one goal under another, so that the goals of a program form a tree.

```lidra
goal Shop "Sell tea over a counter."
  choice cents "Money is whole cents. Decimal lost: the till counts coins."

module Shop for Shop

import receipt from Receipts

fn main(terminal: Terminal) { terminal.print(receipt(250)) }
```

```lidra
goal Receipts in Shop "Print what the customer paid."
  rule shows_total "A receipt always shows the total."

module Receipts for Receipts

export fn receipt(cents: Int) -> Text
  keeps shows_total, Shop.cents
{
  "Total: {cents} cents"
}
test shows_total: receipt(250) == "Total: 250 cents"
test Shop.cents: receipt(1) == "Total: 1 cents"
```

Code can keep, and tests can prove, a reason of any goal above the file's own goal. It is written `Goal.name`, as in `keeps Shop.cents` and `test Shop.cents:`. The checker finds the goal `Shop` in another file of the same folder.

The rules for the tree:

- The goal after `in` must exist in a file of the same folder: `there is no goal called Shop in this folder`.
- Goals joined by `in` cannot form a circle, and two goals of one program cannot share a name.
- `Goal.name` reaches only goals above your own. For any other goal the checker says `Shop is not a goal above this file's own, so its rules are not kept here`.
- Every goal must be used, by a `module` or `app` line or as the parent of a goal that is. An unused goal is stale intent or forgotten code, and it is a problem: `no code uses goal Other`.

A file may hold more than one goal, for example a goal and the goal above it, as long as each is used.

## Seeing all of it: lidra intent

`lidra intent` checks the program, runs its tests, and prints the tree of goals with the code and tests behind each reason.

```console
$ lidra intent shop.lid
goal Shop: Sell tea over a counter.
  choice cents: Money is whole cents. Decimal lost: the till counts coins.
    kept by fn receipt
    proved by the test on line 12 of receipts.lid
  goal Receipts: Print what the customer paid.
    rule shows_total: A receipt always shows the total.
      kept by fn receipt
      proved by the test on line 11
```

Under each rule and choice there are two lines: who keeps it, and what proves it.

| Line | Meaning |
| --- | --- |
| `kept by fn receipt` | The functions, actions, views and types whose `keeps` names it |
| `no code says it keeps this` | Nothing names it after `keeps` |
| `proved by the test on line 11` | A test names it, runs, and passes |
| `not proved yet` | No test names it, or the only one is skipped |
| `not proved: no test of it runs fn fee` | A test names it and never runs the code that keeps it |

Reasons that stand on code are printed under the goal of their file, each with the thing it stands on:

```console
$ lidra intent fees.lid
goal Fees: Tell a library what each reader owes for late books.
  const most_per_book
    choice five: The fee readers accepted. Ten lost: people stopped coming.
  type Days
    choice whole: Whole days. Hours lost: the desk writes only dates.
      not proved yet
  type Loan: One book that one reader took home.
    rule has_reader: Every loan names its reader.
      proved by the test on line 30
  fn fee: What one late book costs its reader.
    rule top_fee: One book never costs more than the most.
      proved by the test on line 29
    const each
      choice by_day: Counts whole days. Hours lost: the desk writes only dates.
```

After the tree, `lidra intent` lists the other places where a program states a reason in words: the state and actions of an [app](apps.md), each `ends` line of a [recursive function](repeating.md#functions-that-call-themselves), each [`bug`](errors.md#bugs-what-should-never-happen) with its line and sentence, and each value shared between tasks. The command is described in full in [lidra intent](../tool/intent.md).

Use `lidra intent` before changing a program you did not write. It answers three questions in one screen: what the program is for, what must not break, and what was decided on purpose.

## No comments

Lidra has no comment syntax. `//` and `#` outside a text are problems:

```console
$ lidra check tea.lid
tea.lid:5:1: Lidra has no comments. Put the reason in a goal, where it is checked
  // the price
  ^
  goal Tea: Price tea.
```

What a comment would have said has a checked home:

| A comment that says | Becomes |
| --- | --- |
| What this file or function is for | `goal` |
| "This must stay true" | `rule`, with a test |
| "This looks odd, and is deliberate" | `choice`, naming what lost |
| "This cannot happen" | [`bug "why"`](errors.md#bugs-what-should-never-happen) |
| "This recursion stops because" | [`ends "why"`](repeating.md#functions-that-call-themselves) |

## Summary of what the checker enforces

| Requirement | What happens otherwise |
| --- | --- |
| A file starts with a goal | `a file starts with a goal` |
| A goal says why | `goal Tea does not say why` |
| A `module` or `app` names a goal of the file | `there is no goal called Coffee` |
| Every goal is used | `no code uses goal Other` |
| `keeps` and `test name:` name a real rule or choice | `there is no rule or choice called fare` |
| Reasons have unique names in a file | `there is already a rule called fair` |
| Every rule has a test | Listed by `check`, a warning from `run`, a failure from `test` |
| A rule's test runs the code that keeps it | `no test of rule top_fee runs fn fee, which keeps it` |
| A reason on a function is kept only there | `top_fee stands on fee. A reason that more than one keeps goes at the top of the file` |
| A value takes only a `choice` | `a const takes only a choice. ...` |

## See also

- Next: [Names and values](values.md)
- [Intent declarations](../reference/intent.md), the exact grammar and rules
- [lidra intent](../tool/intent.md), the command
- [Tests beside the code](../testing/short-tests.md), every form of `test`
- [Coverage and broken lines](../testing/coverage.md), finding code that keeps a rule and that no test runs
- [Types](types.md#types-with-rules), rules that the program checks itself
