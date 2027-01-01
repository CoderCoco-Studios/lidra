---
title: A one-page guide for agents
summary: Everything an AI agent needs to write correct Lidra at once: the shape of a file, the rules that matter, the check-and-fix loop, and the first mistakes.
---

This page is written to be handed to an AI agent, whole. It assumes that you know other languages and have never seen Lidra. Every block of code on it passed `lidra check` and `lidra test` with Lidra 0.2.0, and every message is the checker's own.

Lidra is a small typed language in which the reason for the code is part of the code. Its checker teaches: each message says what is wrong, where, and usually what to write. Trust this page and the checker, not habit.

## The loop

Work in this order. Each command takes the file.

| Step | Command | What it does |
|---|---|---|
| 1 | `lidra guide` | Prints the language on one page. `lidra guide List`, `lidra guide while`, `lidra guide word_count` look up a type, a word or a whole example |
| 2 | `lidra intent file.lid` | Shows the goals, rules and choices of a program that exists, and the code and tests behind each. Read it before you change anything |
| 3 | `lidra check file.lid` | Checks the file and runs the tests that the change could affect. Prints `OK`, or each problem. Exit status 0 or 1 |
| 4 | `lidra test file.lid` | The same checks, and it fails if a rule has no test. Finish every change with it |
| 5 | `lidra cover file.lid --break` | Breaks one line at a time in a copy and lists each break that no test notices. Answer each with a test that would fail on it |
| 6 | `lidra run file.lid words` | Runs the tests, then the program, which is given the words |

Three facts about the loop that cost agents time:

- **`lidra check` rewrites the file** in Lidra's one layout, also when it reports problems. Read the file again before you edit it by exact text. `test` and `run` do not rewrite.
- **Fix every message, then check again.** When a name is not there, look it up with `lidra guide` and the type's name. Do not guess twice.
- **Never delete or weaken a goal, rule, choice or test to get past a message.** If the request goes against a rule, stop and say so. Only the owner changes intent.

A real first round. The file below was checked with one line written out of habit, `most(wanted - tea.left, 0)`:

```text
stock.lid:22:19: most takes 2 values, so each needs its name
    const missing = most(wanted - tea.left, 0)
                    ^
  try: most(a: wanted - tea.left, b: 0)
  choice round_up: A part of a box is ordered as a whole one. Rounding down lost: the shelf would run empty.
  rule never_negative: An order is never for fewer than 0 boxes.
  rule full_boxes: Tea is ordered in whole boxes of 12.
  module Stock: Tell a tea shop what to order again, so that no shelf stays empty.
```

The message has the place (`file:line:column`), the line with a mark under the spot, a `try:` line with what to write, and the intent that the code serves: the choice and rules of the function, and the goal of the file. With the `try:` line pasted in, the next round is clean:

```console
$ lidra check stock.lid
OK: 1 module, 5 functions, 6 tests (6 run)
native: yes. page: no, it has no Screen. wasm: yes.
$ lidra test stock.lid
OK: 1 module, 4 functions, 6 tests (unchanged)
$ lidra run stock.lid
Assam: 3
Mint: 1
$ lidra run stock.lid none.csv
There is no file called none.csv.
```

The last run ends with exit status 1: an error that leaves `main` prints its words to standard error.

## The shape of a file

This is the whole file `stock.lid`. The name of the file is the name of its module in lower case with underscores: `module LateFees` lives in `late_fees.lid`.

```lidra
module Stock "Tell a tea shop what to order again, so that no shelf stays empty."
  rule never_negative "An order is never for fewer than 0 boxes."
  rule full_boxes "Tea is ordered in whole boxes of 12."

type Tea {
  name: Text
  left: Int
  kind: Kind
}

type Kind = Loose | Bags(in_a_pack: Int)

error BadLine(line: Text) "Cannot read \"{line}\"."

const box = 12
const wanted = 30

fn boxes(tea: Tea) -> Int
  choice round_up "A part of a box is ordered as a whole one. Rounding down lost: the shelf would run empty."
  keeps never_negative, full_boxes
{
  const missing = most(a: wanted - tea.left, b: 0)
  (missing + box - 1).quotient(box)
}
test never_negative: boxes(Tea(name: "Assam", left: 90, kind: Loose)) == 0
test full_boxes: boxes(Tea(name: "Assam", left: 29, kind: Loose)) == 1
test round_up: boxes(Tea(name: "Assam", left: 5, kind: Bags(20))) == 3

fn read_tea(line: Text) -> Tea fails BadLine {
  match line.split(",") {
    [name, left] => match Int(left.trimmed()) {
      count => Tea(name: name.trimmed(), left: count, kind: Loose)
      NotANumber => fail BadLine(line)
    }
    _ => fail BadLine(line)
  }
}
test read_tea("Assam, 5") == Tea(name: "Assam", left: 5, kind: Loose)
test read_tea("Assam") fails BadLine("Assam")

fn orders(files: system.Files, name: Text) -> List<Text>
  fails BadLine, NoSuchFile, FileError
{
  const text = try files.read_text(name)
  const teas = try text.lines().map(read_tea)
  teas.filter(fn(tea) { boxes(tea) > 0 })
    .map(fn(tea) { "{tea.name}: {boxes(tea)}" })
}
test {
  const files = system.Files.mock(["shelf.csv": "Assam, 5\nSencha, 40"])
  orders(files, name: "shelf.csv") == ["Assam: 3"]
}

fn run(
  terminal: system.Terminal,
  files: system.Files,
  settings: system.Settings,
)
  fails BadLine, NoSuchFile, FileError
{
  const name = settings.words.first() else "shelf.csv"
  for line in try orders(files, name) { terminal.print(line) }
}

fn main(
  terminal: system.Terminal,
  files: system.Files,
  settings: system.Settings,
)
  exits 1
{
  match run(terminal, files, settings) {
    BadLine | NoSuchFile | FileError as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
```

Read from the top, a file holds:

| Part | Form | Rule |
|---|---|---|
| The module line | `module Name "Why this exists."`, or `app Name "Why this exists."` when the program remembers something | The first line of a file, and the only one of its kind. No comments exist: a reason goes into the goal on this line, a rule or a choice |
| Rules | `rule name "What must always hold."`, indented under the module line | Every rule needs a test named for it, and that test must run the code that `keeps` it |
| A part of a larger module | `module Prices in Shop`, or `module Prices in Shop "Why this exists."` | The code can keep the rules of `Shop`, as `keeps Shop.fair` |
| Types | `type Tea { ... }` with one field on each line, `type Kind = Loose \| Bags(in_a_pack: Int)` | A type's name starts with a capital letter |
| Errors | `error BadLine(line: Text) "Cannot read \"{line}\"."` | All on one line, with the words a person will read |
| Constants | `const box = 12` | A `var` exists only inside a function |
| Functions | `fn name(input: Type) -> Type fails Error { ... }` | The last expression is the result. `return` only leaves early |
| Clauses | `choice`, `keeps`, `ends` and `untested` on lines of their own between the first line and `{`. `fails` may stand on the first line | `keeps` links the code to rules and choices. A `choice` says what was decided and what lost |
| Tests | `test ...` right under the function they test | `test rule_name: ...` proves that rule |
| `main` | `fn main(terminal: system.Terminal, files: system.Files, settings: system.Settings)` | It asks for each access by its type. Tests cannot call `main`, so keep it short |

## Rules that differ from other languages

Each block below is a fragment of one checked file, `idioms.lid`. The line under a function is its test.

**Calls name their values.** With two or more inputs, each value has its name, in the declared order. A value that is a name spelled like its input stands alone. A call with one input needs no name.

```lidra
fn price(cost: Decimal, count: Int) -> Decimal { cost * count }
test price(cost: 2.50, count: 2) == 5

fn doubled(count: Int) -> Int { count * 2 }
test doubled(4) == 8
```

**Nothing there is `None`.** `list[0]` and `map[key]` give an `Option`. Use `else`, `match`, or `if ... is Some(name)`.

```lidra
fn first_or(names: List<Text>, other: Text) -> Text { names[0] else other }
test first_or(names: [], other: "nobody") == "nobody"

fn longest(names: List<Text>) -> Int {
  if names[0] is Some(first) and first.characters.count > 3 {
    return first.characters.count
  }
  0
}
test longest(["Anna"]) == 4
```

**Values do not change.** `names.add(x)` gives a new list. A `var` inside a function can be given a new value, and `+=` works on it. To change a map entry, assign to it.

```lidra
fn with_ann(names: List<Text>) -> List<Text> { names.add("Ann") }
test with_ann(["Bo"]) == ["Bo", "Ann"]

fn total(all: List<Int>) -> Int {
  var sum = 0
  for n in all { sum += n }
  sum
}
test total([1, 2, 3]) == 6

fn tally(words: List<Text>) -> Map<Text, Int> {
  var seen: Map<Text, Int> = [:]
  for word in words { seen[word] = (seen[word] else 0) + 1 }
  seen
}
test tally(["a", "b", "a"]) == ["a": 2, "b": 1]
```

**Numbers.** `Int` is a whole number and `Decimal` is exact, with 34 digits. `2.50` is a `Decimal`. `/` gives a `Decimal`. For whole division use `quotient` and `remainder`. `1 to 4` includes 4, and `0 until 4` does not.

```lidra
fn halves(count: Int) -> Int { count.quotient(2) }
test halves(7) == 3

fn share(count: Int) -> Decimal { count / 2 }
test share(7) == 3.5

fn up_to(last: Int) -> Int {
  var sum = 0
  for n in 1 to last { sum += n }
  sum
}
test up_to(4) == 10
```

**Errors are given back, not thrown.** A function lists every error it can give after `fails`. `fail` gives one back. A call that can fail needs `try`, which passes the error on, or `match`, which has one branch for the result and one for each error. One `try` at the start covers its whole line. A test proves a failure with `fails`.

```lidra
fn sell(seat: Int, day: Text) -> Int fails Sold, Closed {
  if day == "Sunday" { fail Closed(day) }
  if seat == 1 { fail Sold }
  seat * 10
}
test sell(seat: 2, day: "Monday") == 20
test sell(seat: 1, day: "Monday") fails Sold
test sell(seat: 2, day: "Sunday") fails Closed("Sunday")

fn sell_two(day: Text) -> Int fails Sold, Closed {
  try sell(seat: 2, day) + sell(seat: 3, day)
}
test sell_two("Monday") == 50

fn cost_or_zero(seat: Int, day: Text) -> Int {
  match sell(seat, day) {
    cost => cost
    Sold => 0
    Closed(_) => 0
  }
}
test cost_or_zero(seat: 1, day: "Monday") == 0

fn told(seat: Int, day: Text) -> Text {
  match sell(seat, day) {
    cost => "It costs {cost}."
    Sold as problem => problem.message
    Closed as problem => problem.message
  }
}
test told(seat: 2, day: "Sunday") == "The shop is closed on Sunday."
```

**Choosing.** `if` is an expression, and so is `match`. A `match` covers every case. A text pattern takes a line apart, which replaces most uses of regular expressions.

```lidra
fn bigger(a: Int, b: Int) -> Int {
  if a > b { a } else { b }
}
test bigger(a: 2, b: 5) == 5

fn surcharge(size: Size) -> Int {
  match size {
    Small => 0
    Large(extra) => extra
  }
}
test surcharge(Large(3)) == 3

fn command(line: Text) -> Text {
  match line {
    "add {title}" => "adding {title}"
    "move {from} to {place}" => "{from} goes to {place}"
    _ => "unknown"
  }
}
test command("move tea to shelf") == "tea goes to shelf"
```

**`and` with `or` needs parentheses.** Texts are joined inside one text with braces, and a plain brace is written `\{`.

```lidra
fn fits(a: Bool, b: Bool, c: Bool) -> Bool { (a and b) or c }
test fits(a: true, b: false, c: true)

fn body(count: Int) -> Text { "\{\"tea\": {count}\}" }
test body(1) == "\{\"tea\": 1\}"
```

**A function may change its caller's `var`** only when both say `shared`.

```lidra
fn add_line(shared basket: List<Text>, line: Text) { basket = basket.add(line) }
test {
  var basket = ["tea"]
  add_line(shared basket, line: "milk")
  basket == ["tea", "milk"]
}
```

**A function that calls itself** is marked `recursive` and says why it stops. Most loops are `for` and `while`.

```lidra
recursive fn depth(size: Size) -> Int
  ends "Each call is given a smaller extra."
{
  match size {
    Small => 0
    Large(extra) => if extra <= 0 { 0 } else { 1 + depth(Large(extra - 1)) }
  }
}
test depth(Large(2)) == 2
```

**Access is an input.** Files, network, clock, chance and the terminal reach a function only as inputs that `main` was handed. A test hands in a stand-in: `system.Files.mock([...])`, `system.Clock.mock()`. A test can also try made-up values with `for any`.

```lidra
fn stamp(clock: system.Clock) -> Date { clock.today() }
test stamp(system.Clock.mock()) == Date(year: 2000, month: 1, day: 1)

test for any n: Int { bigger(a: n, b: n) == n }
```

## A program that remembers

A program with state is an `app`. Only an `action` changes `state`, and an action that fails changes nothing. `terminal.run(read, show)` runs the app for a person: `read` turns a typed line into an action, `show` turns the app into text.

```lidra
app Piggy "Keep count of pocket money."
  rule no_debt "Taking out more than there is changes nothing."
  state saved: Decimal = 0

error NotEnough(saved: Decimal) "There is only {saved}."
error NotUnderstood "Type: put <amount> or take <amount>."

action put(amount: Decimal) { saved += amount }

action take(amount: Decimal) fails NotEnough
  keeps no_debt
{
  if amount > saved { fail NotEnough(saved) }
  saved -= amount
}

fn read(line: Text) -> Action fails NotUnderstood {
  match line {
    "put {amount}" => put(try number(amount))
    "take {amount}" => take(try number(amount))
    _ => fail NotUnderstood
  }
}

fn number(text: Text) -> Decimal fails NotUnderstood {
  match Decimal(text) {
    amount => amount
    NotANumber => fail NotUnderstood
  }
}

fn show(piggy: Piggy) -> Text { "Saved: {piggy.saved}" }

fn main(terminal: system.Terminal) { terminal.run(read, show) }

test after [put(5), take(2)] saved == 3
test no_debt: typing ["put 5", "take 9"] shows ["Saved: 5", "There is only 5."]
```

`test after [actions] condition` runs the actions and looks at the state. `test typing [lines] shows [lines]` runs the whole program with those typed lines and has one entry in `shows` for each line typed.

For a program with buttons and pages, read `lidra guide screens` before you write a view. For long tests and mocks of services, read `lidra guide tests`.

## Several files

A name that other files use is marked `export`. A file imports it from the module, which is the file beside it.

```lidra
module Orders "Add up what a customer ordered."

export type Line {
  name: Text
  cost: Decimal
}

export fn total(lines: List<Line>) -> Decimal {
  var sum: Decimal = 0
  for line in lines { sum += line.cost }
  sum
}
test total([Line(name: "tea", cost: 2.50), Line(name: "milk", cost: 1)]) == 3.50
```

```lidra
module Bill "Print what a customer owes."

import total, Line from Orders

fn owed(lines: List<Line>) -> Text {
  "You owe {total(lines).to_text(places: 2)}."
}
test owed([Line(name: "tea", cost: 2.50)]) == "You owe 2.50."

fn main(terminal: system.Terminal) {
  terminal.print(owed([Line(name: "tea", cost: 2.50)]))
}
```

Import a type to use its cases and to name it. Libraries of other languages and packages have pages of their own: `lidra guide libraries` and `lidra guide packages`.

## The mistakes models make first

Each row is a real refusal. The middle column is the first line of the checker's message.

| Habit | The checker says | Write |
|---|---|---|
| `price(2.50, 2)` | `price takes 2 values, so each needs its name` | `price(cost: 2.50, count: 2)` |
| `price(count: 2, cost: 2.50)` | `cost comes before count in price` | The declared order |
| `sell(seat) * 2` | `sell(seat) can fail with Sold, so it needs try or match` | `try sell(seat) * 2`, or a `match` |
| `try a() + try b()` | `try goes at the start of a value, or in parentheses` | `try a() + b()` |
| `try sell(seat)` in a function without `fails` | `sell(seat) can fail with Sold, and twice does not list it` | `fails Sold` after the result type |
| `sell(seat) else 0` | `else gives what to use for None, but sell(seat) is an Int, which is always there` | `match` with a branch for `Sold`. `else` is for an `Option` |
| `sell(seat) is Sold` | `an Int has no case called Sold` | `match`, or `test sell(1) fails Sold` |
| A `match` on a failing call with a branch missing | `this match has no branch for Closed` | A branch for each error |
| `names[0]` used as the item | `first should give a Text, but its last line gives an Option<Text>` | `names[0] else other` |
| `names.add("Ann")` on a line alone | `names.add("Ann") gives a new List<Text>, and nothing keeps it` | `names = names.add("Ann")` on a `var`, or use the result |
| `names.push("Ann")` | `a List<Text> cannot push` | `names.add("Ann")` |
| `names.length` | `a List<Text> has no length` | `names.count` |
| `total += n` on a `const` | `total is a const, so it never changes` | `var total = 0` |
| `var sold = 0` at the top of a file | `a var lives inside one function. Outside, use const, or a state in an app` | A `const`, or `state` in an app |
| Changing `state` in a `fn` | `only an action can change sold` | An `action` |
| `"Hello, " + name` | `+ adds numbers, but got a Text. To join texts, put them in braces` | `"Hello, {name}"` |
| `"{"tea": 1}"` | `braces in a text hold a value, without quotes. For a plain brace, write \{ or \}` | `"\{\"tea\": 1\}"` |
| `count / 2` where an `Int` is wanted | `half should give an Int, but its last line gives a Decimal` | `count.quotient(2)` |
| `a and b or c` | `and and or do not mix. Put parentheses around one of them` | `(a and b) or c` |
| `a && b`, `!done` | `Lidra writes && as and` | `a and b`, `not done` |
| `a > b ? a : b` | `Lidra writes a ? b : c as if a { b } else { c }` | `if a > b { a } else { b }` |
| `all.map(x => x * 2)` | `expected , or ), but found =>` | `all.map(fn(x) { x * 2 })` |
| `for n in 0..10` | `expected {, but found ..` | `for n in 0 until 10` |
| `m++` | `Lidra writes n++ as n += 1` | `m += 1` |
| `null` | `nothing here is called null` | `None`, in an `Option` |
| `// a comment` | `Lidra has no comments. Put the reason in a goal, rule or choice, where it is checked` | A `goal`, `rule` or `choice` |
| `const a = 1; a` | `Lidra does not use ;` | A line break |
| `'Ann'` | `Lidra does not use '` | `"Ann"` |
| `fn one() { 1 }` | `one gives an Int, but does not say so` | `fn one() -> Int { 1 }` |
| An `if` without `else` as a result | `size should give a Text, but its last line gives nothing` | Both branches, or `return` early |
| A function that calls itself | `count_down calls itself. Use a loop, or mark it recursive if its data is nested` | A loop, or `recursive fn` with `ends "why it stops"` |
| A parameter or field called `to` or `with` | `to is a Lidra word, so it cannot be a name` | Another name, such as `place` |
| A pattern name that is already a function | `extra is already a function on line 5, and one name means one thing` | A name of its own |
| `test main(...)` | `only Lidra itself calls main` | Test the function that `main` calls |
| `Clock.now()` without a clock | `Clock has nothing called now` | `fn stamp(clock: system.Clock)`, handed down from `main` |
| A rule with no test, on `lidra test` | `rule never_free has no test` | `test never_free: ...` that runs the code which `keeps` it |
| `module Other` in `shop.lid` | `this file holds Other, so its name should be other.lid` | Name the file after its module |
| `module Shop` with nothing after it | `Shop says neither what it is for nor which module it is in` | `module Shop "What it is for."` |
| A named goal on a line of its own, `goal Shop "..."` | `a file starts with its module or app line, which holds its goal` | `module Shop "..."` |

Habits that get only a general message, because the word means nothing in Lidra: `class Tea { ... }`, `throw Sold`, `let a = 1`, `a === b`. Write `type` with functions, `fail Sold`, `const a = 1` and `a == b`.

Two more that the checker cannot name for you:

- **`text.words()` drops punctuation**, so `"-5"` becomes `5`. `split(" ")` does not.
- **A test with made-up values finds the edges.** `test for any n: Int { doubled(n).remainder(2) == 0 }` stopped with `n = 4611686018427387904` and `count * 2 is too big for an Int`. Going past what an `Int` holds stops the program. That is a finding, not a fault of the test.

## Before you say you are done

1. `lidra test file.lid` prints `OK`, with nothing under it that you added and left unproved.
2. Every rule you added has a test named for it. Every decision that somebody could later take for a mistake has a `choice`.
3. `lidra cover file.lid --break` lists no line that your change touched.
4. You ran the program once as its user would.
5. Your report says what changed, which goal it serves, and gives the last line of `lidra test`.

## See also

- [The agent kit](kit.md): `lidra guide`, its pages and the agent file
- [The lidra MCP server](mcp.md): the same loop as tools
- [Intent: goals, rules and choices](../guide/intent.md)
- [Errors](../guide/errors.md)
- [Coming from another language](../start/coming-from.md)
- [Messages from the checker](../tool/messages.md)
