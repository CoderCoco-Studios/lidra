---
title: Coverage and broken lines
summary: How lidra cover lists the code that no test runs, how --break finds lines whose mistakes no test would notice, and how to answer both.
---

Passing tests say that the checks in them hold. They do not say that the checks are
enough. `lidra cover` answers three questions about a program's tests, each harder than the
one before:

| Question | How Lidra knows | When |
| --- | --- | --- |
| Does every rule have a test? | From the names in the code | Every `lidra check` reports it, and `lidra test` fails on it |
| Did the tests run the code? | It counts lines and branches whenever tests run | `lidra cover` shows it |
| Would the tests notice if the code were wrong? | It breaks one line at a time and runs the tests | `lidra cover --break` |

Coverage is part of the tool. There is nothing to install or configure, and the counting is
always on.

The examples use this program, `tickets.lid`:

```lidra
module Tickets "Sell seats for one evening, and never more than there are."
  rule never_oversold "No more tickets are sold than there are seats."
  rule cheaper_young "A child pays half, rounded down to a whole cent."
  choice groups "Ten or more seats in one sale get a tenth off. A coupon lost: nobody kept them."

type Buyer = Adult | Child

error SoldOut(left: Int) "Only {left} seats are left."

const seats = 40
const full_price = 1250

fn price(buyer: Buyer) -> Int
  keeps cheaper_young
{
  match buyer {
    Adult => full_price
    Child => full_price.quotient(2)
  }
}
test cheaper_young: price(Child) == 625

fn total(buyers: List<Buyer>) -> Int
  keeps groups
{
  const sum = buyers.map(price).sum()
  if buyers.count >= 10 { sum - sum.quotient(10) } else { sum }
}
test groups: total([Adult, Child]) == 1875

fn sell(sold: Int, wanted: Int) -> Int fails SoldOut
  keeps never_oversold
{
  if sold + wanted > seats { fail SoldOut(seats - sold) }
  sold + wanted
}
test never_oversold: sell(sold: 38, wanted: 5) fails SoldOut(2)

fn shown(cents: Int) -> Text {
  const part = cents.remainder(100)
  if part < 10 {
    "{cents.quotient(100)}.0{part}"
  } else {
    "{cents.quotient(100)}.{part}"
  }
}

fn refund(cents: Int, days_before: Int) -> Int {
  if days_before >= 7 { return cents }
  const kept = cents.quotient(4)
  cents - kept
}

fn beep(terminal: system.Terminal)
  untested "Only a person can hear the bell."
{
  terminal.print("\u{7}")
}

fn run(terminal: system.Terminal) fails SoldOut {
  const sold = try sell(sold: 0, wanted: 2)
  terminal.print("{sold} sold for {shown(total([Adult, Child]))}")
  beep(terminal)
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    SoldOut as problem => system.exit(1, saying: problem.message)
  }
}
```

Every rule and choice has a test, and all three pass:

```console
$ lidra test tickets.lid
OK: 1 module, 8 functions, 3 tests (3 run)
```

## The report

```console
$ lidra cover tickets.lid
Rules     2 of 2 have a test that runs the code that keeps them
Lines     31%    6 of 19
Branches  30%    4 of 13

Never run:
  tickets.lid:23 fn total
    choice groups: Ten or more seats in one sale get a tenth off. A coupon lost: nobody kept them.
    line 27, never true: if buyers.count >= 10 { sum - sum.quotient(10) } else { sum }
  tickets.lid:31 fn sell
    rule never_oversold: No more tickets are sold than there are seats.
    line 34, never false: if sold + wanted > seats { fail SoldOut(seats - sold) }
    line 35: sold + wanted
  tickets.lid:39 fn shown
    Nothing here gives it a reason. Test it, or remove it.
  tickets.lid:48 fn refund
  tickets.lid:60 fn run
  tickets.lid:66 fn main

Untested:
  tickets.lid:54 fn beep: Only a person can hear the bell.
```

The report is a list of places. The percentages come second, and for a reason: a place
tells you what to do, and a number does not.

What was not run comes in this order:

1. **Code that keeps a rule or choice**, with the words of what it keeps. `total` keeps the
   choice `groups`, and no test ever sold ten seats, so the discount itself never ran. The
   test named `groups` passes without touching what the choice is about.
2. **Other code.** `shown`, `refund` and `main` were never run at all, so each is named
   once in place of its lines. Code that keeps nothing and that no test runs has no stated
   reason to exist, which the report says.
3. **Code marked `untested`**, with its reason.

`never true` and `never false` name a branch: the `if` on line 34 was reached, and its
condition was true every time.

### What is counted

- **Lines.** Lidra's one layout puts one statement on a line, so a line means one thing.
  Tests, tests files, goals, imports, types, errors and typings files are not counted.
- **Branches.** Each way a line can go: both sides of an `if`, with or without an `else`,
  each case of a `match`, both outcomes of `else`, `and` and `or`, and a `try` that passes
  an error on and one that does not.
- **Libraries in other languages** are not counted. The call to one is.

The report is the same whether a test ran in this run or was remembered from an earlier run,
since the lines each test reached are kept with its fingerprint. A report after a small
change is as quick as a check. A built program holds no counters.

## A rule's tests must run its code

The first line of the report joins the first two questions. A rule counts as proved only
when a test named for it runs the code that `keeps` it.

Suppose the test of `cheaper_young` were `test cheaper_young: full_price.quotient(2) ==
625`. It is named for the rule and it passes, and it never calls `price`:

```console
$ lidra check tickets.lid
OK: 1 module, 8 functions, 3 tests (3 run)
Not proved yet:
  tickets.lid:13  no test of rule cheaper_young runs fn price, which keeps it
native: yes. page: no, it has no Screen. wasm: yes.
$ lidra test tickets.lid
tickets.lid:13:4: no test of rule cheaper_young runs fn price, which keeps it
  fn price(buyer: Buyer) -> Int
     ^
  module Tickets: Sell seats for one evening, and never more than there are.
```

`lidra cover` then says `Rules 1 of 2`, and `lidra intent` says `not proved: no test of it
runs fn price` beside the rule. Where several functions keep a rule, each one that no test
of the rule runs is named.

:::why
A test with a rule's name that never reaches the rule's code is as silent a gap as having
no test, and it looks like proof. Lidra can close that gap because the links are in the
language: `keeps` says which code, the test's name says which rule, and the counters say
what ran.
:::

## Breaking code on purpose

Running a line is not the same as checking it. `lidra cover --break` asks the third
question directly. It changes one line, runs the tests that reach it, puts the line back
and goes on to the next. If the tests still pass, nobody would have noticed that mistake.
This is called mutation testing elsewhere.

```console
$ lidra cover tickets.lid --break
tickets.lid:27: the tests did not notice
  if buyers.count >= 10 { sum - sum.quotient(10) } else { sum }
  if buyers.count > 10 { sum - sum.quotient(10) } else { sum }     1 test still passes
  choice groups: Ten or more seats in one sale get a tenth off. A coupon lost: nobody kept them.

tickets.lid:34: the tests did not notice
  if sold + wanted > seats { fail SoldOut(seats - sold) }
  if sold + wanted >= seats { fail SoldOut(seats - sold) }     1 test still passes
  rule never_oversold: No more tickets are sold than there are seats.

Broke 2 lines, one at a time. The tests noticed 0 and missed 2.
```

Each entry shows the line as it is, the line as it was broken, how many tests still pass,
and the rule or choice the line keeps. Both findings here are real: with `>=` in place of
`>`, the last seat of the house could never be sold, and every test would still pass.

The change is made in a copy in memory. Your files are never written.

### Answering a break

Answer a break with a test that would fail on it. For a comparison, that is a test on each
side of the boundary:

```lidra
test groups: total([Adult, Child]) == 1875
test groups {
  const nine = [Adult, Adult, Adult, Adult, Adult, Adult, Adult, Adult, Adult]
  total(nine) == 11250
  total(nine.add(Adult)) == 11250
}
```

```lidra
test never_oversold: sell(sold: 38, wanted: 5) fails SoldOut(2)
test never_oversold: sell(sold: 38, wanted: 2) == 40
```

```console
$ lidra cover tickets.lid --break
Broke 3 lines, one at a time. The tests noticed 3.
```

:::warning
Never answer a break, or a line in `Never run`, with a test that only runs the line. A
test with a check that cannot fail raises every number and proves nothing. The question to
ask is which rule the line keeps, and what input would show that it is broken.
:::

### Which lines are broken, and how

A report full of changes that make no difference is soon ignored, so `--break` is careful
about what it tries:

- Only lines that the tests run. The others are already under `Never run`.
- One change to a line.
- Only code that keeps a rule or a choice, and lines that differ from the main branch in
  Git. `--break --all` takes all other code too.
- Never a look, a drawing's measures or the words on a screen.
- A change that the checker refuses is left out of the count. A change that makes a test
  run for ever or end in a bug counts as noticed.

The changes are small and typical of real mistakes:

| In the code | Tried in its place |
| --- | --- |
| `==`, `!=` | The other |
| `<`, `<=`, `>`, `>=` | The same comparison with or without the equal case, such as `<` for `<=` |
| `and`, `or` | The other |
| `+`, `-` | The other |
| `*`, `/` | `+` for `*`, and `*` for `/` |
| `true`, `false` | The other |
| A condition | The same with `not`, or without it |
| A call that gives nothing | Left out |
| An error given back | Not given back |

Where `<` and `<=` would pick the same value, as in `if n > most { most = n }`, the
comparison is turned round instead, so that the change is one a test can see.

With `--all`, code that keeps nothing is broken as well. Here two tests of `refund` were
added first, `refund(cents: 1000, days_before: 10) == 1000` and `refund(cents: 1000,
days_before: 1) == 750`, and neither stands on the boundary of seven days:

```console
$ lidra cover tickets.lid --break --all
tickets.lid:55: the tests did not notice
  if days_before >= 7 { return cents }
  if days_before > 7 { return cents }     2 tests still pass

Broke 5 lines, one at a time. The tests noticed 4 and missed 1.
```

When there is nothing to break, the tool says so:

```console
$ lidra cover tickets.lid --changed --break
No test runs a line that can be broken and that keeps a rule or choice. Those of other code: --all
```

`--break` runs the tests many times over, so it is a command you ask for and not part of
every check. Run it before you say that a piece of work is done.

## Code that cannot be tested

Code that no test can run says so with `untested "why"` under its first line, as `beep`
does above. It leaves the percentages, and the report lists it with its reason. A function
that keeps a rule cannot be marked this way. See
[Tests beside the code](short-tests.md#code-that-no-test-can-run).

:::why
The usual way to leave code out of coverage is a list of files in a settings file, far
from the code and with no reason given. `untested` puts the reason where the reader is, and
the report keeps showing it.
:::

## Only what changed

`lidra cover tickets.lid --changed` limits the report to lines that differ from the main
branch in Git, committed or not. It is the report to read before a merge. Here one line of
`refund` was changed on a branch:

```console
$ lidra cover tickets.lid --changed
Rules     2 of 2 have a test that runs the code that keeps them
Lines     0%     0 of 1, of what changed
Branches  0%     0 of 2, of what changed

Never run:
  tickets.lid:48 fn refund
    Nothing here gives it a reason. Test it, or remove it.
```

The main branch is the one that `origin/HEAD` points to, or else `main` or `master`. The
comparison is with the point where your branch left it, so what others did there since does
not count as your change. Outside a Git repository the option is refused:

```console
$ lidra cover tickets.lid --changed
--changed needs Git, and this folder is in no Git repository.
```

## A page and a file for other tools

`--page` also writes the report as one HTML file beside the program, with the code and what
the tests did with each line, in words as well as color:

```console
$ lidra cover tickets.lid --page
...
Wrote tickets.cover.html
```

`--lcov file` also writes the lines and branches in the LCOV format, which editors, build
servers and coverage services read:

```console
$ lidra cover tickets.lid --lcov tickets.lcov
```

```text
TN:
SF:tickets.lid
FN:15,tickets_price
FN:25,tickets_total
...
FNDA:2,tickets_price
FNDA:1,tickets_total
...
BRDA:29,0,0,0
BRDA:29,0,1,1
...
```

## A bar only when you ask

There is no required percentage. `lidra cover` always ends with exit status 0 when the
tests pass, whatever the numbers are. To hold a branch to a bar, for example before a
merge, give one to `lidra test`. This run is of the program with the tests added above:

```console
$ lidra test tickets.lid --lines 60
Tests run 52% of the lines (10 of 19), and 60% was asked for.

Never run:
  tickets.lid:45 fn shown
    Nothing here gives it a reason. Test it, or remove it.
  tickets.lid:69 fn run
  tickets.lid:75 fn main

Untested:
  tickets.lid:63 fn beep: Only a person can hear the bell.
```

That run ends with exit status 1. `--lines` takes a share of lines from 0 to 100, and
`--branches` the same for branches. Both can be given at once.

:::why
A bar on a number is easily met by tests that run code and check nothing, and an agent
told to reach 80% will write them. So the default is the list of places and the question
that `--break` asks, and a bar is something a team adds on purpose.
:::

## A way of working

1. Write the rule, the code that keeps it and a test named for it. `lidra check` as you go.
2. `lidra test file.lid`: every rule has a test that runs its code.
3. `lidra cover file.lid`: read `Never run`. Test what has a reason to exist, remove what
   has none, and mark what cannot be tested.
4. `lidra cover file.lid --break`: answer each break with a test that would fail on it.

## See also

- Next: [Race tests](race-tests.md)
- [lidra cover](../tool/cover.md), every option
- [Testing overview](overview.md)
- [Tests beside the code](short-tests.md#code-that-no-test-can-run), for `untested`
- [Intent: goals, rules and choices](../guide/intent.md)
- [lidra intent](../tool/intent.md)
