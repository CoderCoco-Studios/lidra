---
title: Intent declarations
summary: The exact form of a goal, rule, choice and keeps, where each may stand, and what the checker requires of them.
---

Intent is the part of a Lidra program that says why the code exists. It is written as goals, rules and choices, and referred to by `keeps` clauses and by tests. Together these are called reasons. The checker reads them, the tool reports them, and every checker message quotes the ones that apply.

This page defines their syntax and static rules. [Intent: goals, rules and choices](../guide/intent.md) explains how to write good ones.

| Reason | Says | Needs |
| --- | --- | --- |
| A goal | What a file, function or type is for | Nothing |
| `rule` | Something that must always hold | A test that proves it |
| `choice` | What was picked, and what lost | Nothing |

Reasons have no effect on what a program computes. A program with its reasons changed runs the same. They affect what the checker accepts, what its messages say, which tests the tool demands, and what `lidra intent` and `lidra cover` report.

## Goals

```grammar
Reason = ( "rule" | "choice" ) lower_name plain_text newline .
```

The goal of a file is the text on its `module` or `app` line, which is the first line of the file. Any number of rules and choices stand under it. [The module line](source-files.md#the-module-line) gives the grammar of the line.

```lidra
module Fees "Tell a library what each reader owes."
  rule top_fee "One book never costs more than 5."
  choice whole_days "Counts whole days. Hours lost: the desk writes down only dates."
```

Static rules:

- A file has one goal, and the goal has no name of its own. It is known by the name of the module or app (`LANG-010`).
- The goal is a `plain_text` that is not empty and not only spaces. It holds no value in braces (`LANG-012`).
- A module or app without a goal is written `in` a larger one, whose goal it serves (`LANG-010`).
- Each rule and choice stands on a line of its own. They follow the `module` or `app` line directly. The standard layout indents them by two spaces, but the indentation is not required.

```console
$ lidra check unsaid.lid
unsaid.lid:1:1: Unsaid says neither what it is for nor which module it is in
  module Unsaid
  ^
  try: module Unsaid "What it is for."
```

A `goal` with a name is refused, with the line to write in its place:

```console
$ lidra check named.lid
named.lid:1:1: a file starts with its module or app line, which holds its goal
  goal Labels "Print labels."
  ^
  try: module Named "Print labels."
```

### Modules in a larger one

`module Receipts in Shop "Print what was paid."` says that the goal of `Receipts` serves the larger goal of `Shop`. `module Prices in Shop` has no goal of its own: it serves that of `Shop`. `Shop` is then above both, and so is every module or app that `Shop` is in.

Static rules:

- The name after `in` is the module or app of a file in the same folder (`STR-020`). That file does not have to be imported.
- Modules do not form a circle: none is above itself (`STR-020`).
- A file that only holds a goal for others, with no declarations, needs at least one module that is `in` it (`LANG-011`). See [A goal above several files](#a-goal-above-several-files).

```console
$ lidra check inside.lid
inside.lid:1:18: there is no module or app called Outside in this folder
  module Inside in Outside "Show a goal under one that does not exist."
                   ^
  module Inside: Show a goal under one that does not exist.
```

Code in a file can keep the rules and choices of the modules above its own, and its tests can prove them. See [Naming a reason](#naming-a-reason).

### A goal above several files

A goal that several files share, and that no one file carries out, is a file of its own without declarations:

```lidra
module Library "People can borrow books without a librarian."
  rule one_reader "A book is lent to one reader at a time."
```

The modules under it are written `in` it. Checking such a file, testing it or showing its intent takes in every module of its folder that is under it (`STR-025`). At most one of those modules holds `main` (`STR-011`).

```console
$ lidra intent library.lid
module Library: People can borrow books without a librarian.
  rule one_reader: A book is lent to one reader at a time.
    kept by fn can_lend
    proved by the test on line 8 of shelf.lid
  module Loans: Say when a book is due.
    choice three_weeks: Two lost: slow readers brought books back unread.
      no code says it keeps this
      not proved yet
  module Shelf
```

A file without declarations that no module is `in` says nothing about any code, and is refused:

```console
$ lidra check library.lid
library.lid:1:8: Library holds no code, and no other module is in it
  module Library "People can borrow books without a librarian."
         ^
  module Library: People can borrow books without a librarian.
```

## Rules and choices

A `rule` is a promise about the program: something that must hold whatever else changes. A `choice` records a decision: what was picked, and what was considered and lost. Each has a name and a reason.

Static rules:

- The name starts with a small letter (`LANG-004`).
- No two reasons of one file share a name, wherever they stand: under the `module` or `app` line, on a function, on a type or on a value. A rule and a choice cannot share a name either (`STR-084`).
- The reason is a `plain_text` that is not empty.

```console
$ lidra check same_name.lid
same_name.lid:5:10: there is already a rule called capped
    choice capped "Five is the top. Ten lost: readers stopped coming."
           ^
  module SameName: Show two reasons with one name.
```

```console
$ lidra check silent.lid
silent.lid:2:21: choice whole_days does not say why
    choice whole_days ""
                      ^
  module Silent: Show a reason that says nothing.
```

### A rule needs a test

A rule is proved by a test that names it: `test top_fee: fee(90) == 5`. [Test declarations](tests.md) defines that form.

- `lidra check` accepts a program with a rule that no test proves, and lists the rule under `Not proved yet` each time.
- `lidra run` runs the program, and first prints `warning: rule never_negative has no test` for each such rule.
- `lidra test` refuses the program.

```console
$ lidra check unproved.lid
OK: 1 module, 1 function, 1 test (1 run)
Not proved yet:
  rule never_negative: A fee is never below zero.
  choice whole_days: Counts whole days. Hours lost: the desk writes only dates.
```

```console
$ lidra test unproved.lid
unproved.lid:2:8: rule never_negative has no test
    rule never_negative "A fee is never below zero."
         ^
  module Unproved: Show a rule that no test proves.
```

A choice can be proved by a test in the same way, and is listed under `Not proved yet` until one does, but `lidra test` never fails for a choice. A choice that stands on a `const`, `var` or `state` is never listed (`STR-086`).

:::why
A rule that is only written down is a comment. Tying each rule to a test by name means that the sentence and its proof cannot drift apart silently: delete the test and the rule is reported, change the rule's name and the test no longer checks.
:::

## Where a reason may stand

A reason stands at the top of a file, or on the declaration that it is about.

| Place | What it takes |
| --- | --- |
| The `module` or `app` line | The goal, as the text that ends the line, and under it `rule` and `choice` |
| A `fn`, `action` or `view` | One `goal`, then `rule` and `choice` lines |
| A record or choice `type` | One `goal`, then `rule` and `choice` lines |
| A `type` made of one other type | Its reason in quotes on the first line, then `choice` lines |
| Inside a `type` | `rule` with a block of code. See [Rules of a type](declarations.md#rules-of-a-type) |
| A `const`, `var` or `state` | `choice` lines |
| An import from a library | `rule` lines. See [Lines under an import](source-files.md#lines-under-an-import) |
| A tests file | Nothing |

### Reasons on a function or a type

```grammar
Reasons = [ "goal" plain_text newline ] { Reason } .
```

Reasons on a function, action, view or type stand on lines of their own after its first line and before its `{`. A reason that stands on a declaration belongs to it: the declaration keeps each rule and choice written on it, with no `keeps` clause (`STR-080`, `STR-082`).

```lidra
const each = 0.25
  choice quarter "The desk has only quarters."

export fn fee(days: Int) -> Decimal
  goal "What one late book costs its reader."
  rule never_negative "A fee is never below zero."
  keeps top_fee, whole_days
{
  (each * days).within(low: 0, high: 5)
}
test top_fee: fee(90) == 5
test never_negative: fee(-3) == 0
```

Static rules:

- Each reason starts a line of its own.
- A declaration has at most one `goal`. The goal has a reason and no name, since the declaration's name is its name.
- The `goal` comes first, then `rule` and `choice` lines in any order.
- On a function, reasons come after `fails` and before `keeps`, `ends` and `untested`. [Clauses](declarations.md#clauses) gives the whole order.
- A rule that stands on a declaration needs a test, like a rule at the top of the file (`STR-085`).
- Only the declaration that a reason stands on keeps it. Another declaration that names it in `keeps` is refused: a reason that several declarations keep stands at the top of the file, under the `module` or `app` line (`STR-083`).

```console
$ lidra check named_goal.lid
named_goal.lid:4:8: a goal on a function has only its reason, and no name
    goal Fee "What a late book costs."
         ^
  module NamedGoal: Show a goal with a name on a function.
```

```console
$ lidra check order.lid
order.lid:6:3: goal, rule and choice come before keeps and ends
    choice whole_days "Counts whole days."
    ^
  module Order: Show reasons after keeps.
```

```console
$ lidra check borrowed.lid
borrowed.lid:11:9: top_fee stands on fee. A reason that more than one keeps goes at the top of the file
    keeps top_fee
          ^
  rule top_fee: One book never costs more than 5.
  module Borrowed: Show keeps of a reason that stands on another function.
```

The reasons of a type follow the same form. A type made of one other type has its goal on its first line, as the text after the type it is made of, and takes `choice` lines after that:

```lidra
type Trip
  goal "One journey of one traveller."
  choice whole_days "Days are whole numbers. Hours lost: tickets carry only dates."
{
  from_day: Int
  to_day: Int
  rule in_order "A trip never ends before it starts." { from_day <= to_day }
}

type Percent: Int "A share of 100."
  choice whole "Whole percents only. Fractions lost: nobody reads them."
  rule in_range "From 0 to 100." { value >= 0 and value <= 100 }
```

The rules `in_order` and `in_range` have a block of code. They are rules of the type: the program runs them each time a value of the type is made, so they need no test and are not reasons in the sense of this page. [Rules of a type](declarations.md#rules-of-a-type) defines them.

### Choices on a value

```grammar
ChoiceLine = "choice" lower_name plain_text newline .
Choices    = { ChoiceLine } .
```

A `const`, a `var` and a `state` take `choice` lines on the lines after them. They take no `goal` and no `rule` (`STR-081`).

```console
$ lidra check on_const.lid
on_const.lid:4:3: a const takes only a choice. A rule about a value goes in its type, which checks it wherever it is used
    rule top "Never more than five."
    ^
  module OnConst: Show a rule on a const.
```

:::why
A value needs no goal, because its name says what it is for and nothing could check a sentence there. It takes no rule, because a rule about a value belongs in the value's type, where the program checks it for every value of that type and not for one name.
:::

## Keeping a reason

```grammar
KeepsClause = "keeps" ReasonName { "," ReasonName } .
ReasonName  = [ upper_name "." ] lower_name .
```

A `keeps` clause on a function, action, view or type names rules and choices that stand under the `module` or `app` line. It says that this code is where the reason is upheld.

On a function, action or view, `keeps` is one of the clauses before the block. On a type it stands after the type's name and generics, on the first line or after the type's own reasons:

```lidra
type Pet keeps apart {
  name: Text
  born: Int
  city: Text
}
```

Static rules:

- Each name is a rule or a choice that the file can name (`APP-022`). See [Naming a reason](#naming-a-reason).
- A name that stands on another declaration is refused (`STR-083`).

```console
$ lidra check unknown.lid
unknown.lid:5:9: there is no rule or choice called top_fe
    keeps top_fe
          ^
  try: top_fee
  module Unknown: Show keeps with a name that is not there.
```

What `keeps` does:

- Every checker message about the declaration, and about a call to it from another file, shows the reasons it keeps (`STR-023`).
- `lidra intent` lists the declaration under each reason it keeps.
- `lidra cover` reports code that keeps a rule first, and `lidra cover --break` tries each line of it.
- A function that keeps a rule cannot be marked `untested`. See [The untested clause](declarations.md#the-untested-clause).
- A record type that keeps a choice is left out of the warning about records with the same fields. See [Records that look alike](declarations.md#records-that-look-alike).

The checker does not verify that the code does what the rule says. The test that names the rule does that.

### Naming a reason

A `ReasonName` is used after `keeps` and at the start of a test that proves a reason.

| Form | Names |
| --- | --- |
| `top_fee` | A rule or choice of this file: under its `module` or `app` line, or on one of its declarations |
| `Shop.fair` | The rule or choice `fair` of the module or app `Shop`, where `Shop` is above this file's own |

A dotted name is accepted only for a module or app above the file's own. Naming a reason of any other is refused (`STR-022`).

```lidra
module Receipts in Shop "Print what was paid."
  rule adds_up "Lines add up to the total."

import base from Shop

fn total(count: Int) -> Decimal
  keeps Shop.fair, adds_up
{
  base() * count
}
test Shop.fair: total(2) == 4
test adds_up: total(3) == 6
```

```console
$ lidra intent receipts.lid
module Shop: Sell tea.
  rule fair: Every customer pays the same price.
    kept by fn total
    proved by the tests on lines 11 of receipts.lid and 5
  module Receipts: Print what was paid.
    rule adds_up: Lines add up to the total.
      kept by fn total
      proved by the test on line 12
```

```console
$ lidra check not_above.lid
not_above.lid:6:9: this file is not in Shop, so its rules are not kept here
    keeps Shop.fair
          ^
  module NotAbove: Show keeps of a module that this one is not in.
```

## Seeing the intent of a program

`lidra intent` prints every module and app of a program with its goal, its rules and choices, the code that keeps each one, and the tests that prove it. Modules that are `in` another are printed under it, across files (`STR-024`). Declarations with reasons of their own are printed under their file's module or app (`STR-086`).

```console
$ lidra intent fees.lid
module Fees: Tell a library what each reader owes.
  rule top_fee: One book never costs more than 5.
    kept by fn fee
    proved by the test on line 15
  choice whole_days: Counts whole days. Hours lost: the desk writes down only dates.
    kept by fn fee
    not proved yet
  const each
    choice quarter: The desk has only quarters.
  fn fee: What one late book costs its reader.
    rule never_negative: A fee is never below zero.
      proved by the test on line 16
```

[lidra intent](../tool/intent.md) describes the command.

## Tests files

A tests file has no reasons: no `goal`, `rule` or `choice`, at its top or on anything it declares (`STR-088`). Its tests prove the reasons of its program file, by the names that file can use.

## See also

- [Intent: goals, rules and choices](../guide/intent.md): the guide to this page
- [Declarations](declarations.md#clauses): where clauses and reasons stand on a function
- [Test declarations](tests.md): the test that proves a rule
- [Source files](source-files.md)
- [lidra intent](../tool/intent.md)
- [Coverage and broken lines](../testing/coverage.md)
