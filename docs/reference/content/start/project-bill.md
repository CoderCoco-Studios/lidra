---
title: "Worked project: split a bill in the terminal"
summary: Build a complete terminal program step by step, a bill splitter with arguments, typed input and files, with intent, errors and tests from the first step.
---

This page builds one program from an empty file to something you could hand to a friend: `bill`, which splits a restaurant bill between people to the cent. It takes the amount and the names as arguments, asks for them when given none, and can read a receipt from a file.

Along the way it uses most of what a terminal program needs: a goal with rules and choices, functions with tests beside them, errors that are given back, access to the terminal, the command line and files, and stand-ins for all three in tests. Each step shows the commands and their real output. You need `lidra` installed and should have read [Your first program](hello.md).

The finished program is about 150 lines. Every step leaves a program that checks, tests and runs.

## Step 1: the core, with its reasons

Start with the one thing the program is for. Splitting 10.00 three ways gives 3.33 each, and one cent is left over. Somebody has to pay it, and that is a decision. Write the decision down before the code.

Save this as `bill.lid`:

```lidra
module Bill "Split a bill so that nobody feels cheated."
  rule adds_up "The shares add up to the whole bill."
  choice first_pay_more "Leftover cents go to the first people. Rounding up lost: the table would overpay."

error NobodyPays "A bill needs at least one person."

fn split(cents: Int, people: Int) -> List<Int> fails NobodyPays
  keeps adds_up, first_pay_more
{
  if people < 1 { fail NobodyPays }
  const each = cents.quotient(people)
  const extra = cents.remainder(people)
  var shares: List<Int> = []
  for person in 1 to people {
    shares = shares.add(if person <= extra { each + 1 } else { each })
  }
  shares
}
test adds_up: split(cents: 1000, people: 3) == [334, 333, 333]
test first_pay_more: split(cents: 5, people: 2) == [3, 2]
test split(cents: 1000, people: 0) fails NobodyPays

fn run(terminal: system.Terminal) fails NobodyPays {
  for share in try split(cents: 1000, people: 3) { terminal.print("{share}") }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NobodyPays as problem => system.exit(1, saying: problem.message)
  }
}
```

Money is counted in whole cents, as an `Int`, so that no fraction of a cent can appear.

The first three lines are the program's intent:

- The **goal** says what the file is for.
- The **rule** `adds_up` states what must always hold. If it broke, somebody would pay too much or the restaurant too little.
- The **choice** `first_pay_more` records a decision and names what lost. Without it, a later reader could take the uneven shares for a mistake and "fix" them.

`split` says with `keeps` that it upholds both. It gives back an error for an empty table: `error NobodyPays` declares the error and its message, `fails NobodyPays` lists it on the function, and `fail` gives it back. `run` calls `split` with `try`, which passes the error on, so `run` lists it too. `main` handles it: it ends the program with the error's message and exit code 1.

Three tests stand under the function. The first two start with a name and a colon: they are the proofs of the rule and of the choice. The third expects the error.

```console
$ lidra test bill.lid
OK: 1 module, 3 functions, 3 tests (3 run)
```

```console
$ lidra run bill.lid
334
333
333
```

### Break the rule

To see what intent buys, make the mistake a hurried change would make. Change `person <= extra` to `person < extra`:

```console
$ lidra test bill.lid
bill.lid:19:1: test failed
  test adds_up: split(cents: 1000, people: 3) == [334, 333, 333]
  ^
  split(cents: 1000, people: 3) gave [333, 333, 333]
  expected [334, 333, 333]
  rule adds_up: The shares add up to the whole bill.
  module Bill: Split a bill so that nobody feels cheated.
bill.lid:20:1: test failed
  test first_pay_more: split(cents: 5, people: 2) == [3, 2]
  ^
  split(cents: 5, people: 2) gave [2, 2]
  expected [3, 2]
  choice first_pay_more: Leftover cents go to the first people. Rounding up lost: the table would overpay.
  module Bill: Split a bill so that nobody feels cheated.
```

Each failure prints the sentence of the rule or choice that the test proves, and the goal of the file. The message says what broke in the program's own terms. Put `<=` back.

## Step 2: reading money

People type `45.80`, not `4580`. The program needs a function from a typed text to cents, and one back for printing. Typed text can be wrong, so reading it can fail, and what counts as wrong is worth a rule.

Add a rule under the module line and an error under `NobodyPays`:

```lidra
  rule whole_cents "An amount is in whole cents and is not negative."
```

```lidra
error BadAmount(typed: Text) "\"{typed}\" is not an amount of money, such as 12.50."
```

An error can carry values. Its message uses them in braces, so the person sees what they typed.

Then add the two functions under `split` and its tests:

```lidra
fn read_cents(typed: Text) -> Int fails BadAmount
  keeps whole_cents
{
  const amount = match Decimal(typed) {
    number => number * 100
    NotANumber => fail BadAmount(typed)
  }
  if amount < 0 or amount != amount.floor() { fail BadAmount(typed) }
  match amount.whole() {
    whole => whole
    TooBig => fail BadAmount(typed)
  }
}
test read_cents("12.50") == 1250
test read_cents("7") == 700
test whole_cents: read_cents("0.125") fails BadAmount("0.125")
test whole_cents: read_cents("-3") fails BadAmount("-3")
test read_cents("lots") fails BadAmount("lots")

fn money(cents: Int) -> Text { (cents / 100).to_text(places: 2) }
test money(1250) == "12.50"
test money(5) == "0.05"
```

`Decimal(typed)` reads a number from a text. It can fail with `NotANumber`, and the `match` has a branch for the number and one for that error. A `match` gives a value, so `amount` is the number times 100, or the function has already failed. `Decimal` is exact: `"12.50"` times 100 is exactly 1250.

The `if` refuses a negative amount and one that is not a whole number of cents. `amount.whole()` then gives the `Int`. It can fail with `TooBig` for a number no `Int` holds, and the checker insists on a branch for that too.

`money` goes the other way. `cents / 100` is a `Decimal`, because `/` always gives one, and `to_text(places: 2)` writes it with two digits.

Change `main` to use both:

```lidra
fn run(terminal: system.Terminal) fails NobodyPays, BadAmount {
  const total = try read_cents("45.80")
  for share in try split(cents: total, people: 3) {
    terminal.print(money(share))
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NobodyPays | BadAmount as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run bill.lid
15.27
15.27
15.26
```

### What the checker will not let you skip

Suppose you wrote the first lines of `read_cents` the way many languages allow:

```lidra
  const amount = Decimal(typed) * 100
```

```console
$ lidra check bill.lid
bill.lid:28:18: Decimal(typed) can fail with NotANumber, and read_cents does not list it
    const amount = Decimal(typed) * 100
                   ^
  rule whole_cents: An amount is in whole cents and is not negative.
  module Bill: Split a bill so that nobody feels cheated.
```

A call that can fail must be dealt with. You could add `try` and list `NotANumber` after `fails`. Here the `match` is better, because it turns the library's error into one that speaks about money.

And suppose you left out the two tests named `whole_cents`. `lidra check` passes and reminds you:

```console
$ lidra check bill.lid
OK: 1 module, 5 functions, 8 tests (8 run)
Not proved yet:
  rule whole_cents: An amount is in whole cents and is not negative.
native: yes. page: no, it has no Screen. wasm: yes.
```

`lidra test` fails:

```console
$ lidra test bill.lid
bill.lid:3:8: rule whole_cents has no test
    rule whole_cents "An amount is in whole cents and is not negative."
         ^
  module Bill: Split a bill so that nobody feels cheated.
```

A rule can be written before its proof, and it cannot be finished without one.

## Step 3: names and arguments

A list of numbers does not say who pays what. Give each share a name, and take the amount and the names from the command line.

Add a record above the errors:

```lidra
type Share {
  name: Text
  cents: Int
}
```

Add two functions under `money`:

```lidra
fn divided(cents: Int, names: List<Text>) -> List<Share> fails NobodyPays {
  const parts = try split(cents, people: names.count)
  names.paired(with: parts)
    .map(fn(pair) { Share(name: pair.left, cents: pair.right) })
}
test divided(cents: 1000, names: ["Ann", "Bo", "Cy"]) == [
  Share(name: "Ann", cents: 334),
  Share(name: "Bo", cents: 333),
  Share(name: "Cy", cents: 333),
]

fn report(cents: Int, names: List<Text>) -> List<Text> fails NobodyPays {
  const lines = try divided(cents, names)
  lines.map(fn(share) { "{share.name} pays {money(share.cents)}" })
}
```

`paired` joins two lists of the same length into a list of `Pair` records with a `left` and a `right`. `split` gives exactly one share for each person, so the lengths agree. `fn(pair) { ... }` is a function value written in place.

`report` turns the shares into lines of text. It gives back the lines and prints nothing, which is why tests can reach it.

Now `main` asks for a second access, `system.Settings`. `settings.words` holds the words that follow the program's name:

```lidra
fn run(terminal: system.Terminal, settings: system.Settings)
  fails NobodyPays, BadAmount
{
  const lines = match settings.words {
    [] => fail NobodyPays
    [amount, ..names] => try report(cents: read_cents(amount), names)
  }
  for line in lines { terminal.print(line) }
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    NobodyPays | BadAmount as problem => system.exit(1, saying: problem.message)
  }
}
```

The `match` takes the list apart. `[]` fits an empty list. `[amount, ..names]` fits a list of at least one item, and names the first `amount` and the list of the others `names`. Calling `report` with `names` and no label works because the variable is spelled like the parameter.

One `try` covers the whole expression: `read_cents(amount)` inside the call can fail, and so can `report`. A second `try` in front of `read_cents` is refused with `the try before this one already covers it`.

```console
$ lidra run bill.lid 45.80 Ann Bo Cy
Ann pays 15.27
Bo pays 15.27
Cy pays 15.26
```

### Errors that leave main

`run` lists two errors after `fails`. `main` handles both in one branch, which prints the message to standard error and ends the program with exit code 1:

```console
$ lidra run bill.lid 45.8o Ann
"45.8o" is not an amount of money, such as 12.50.
```

```console
$ lidra run bill.lid 20
A bill needs at least one person.
```

That is the whole of this program's error handling for the command line: each error was declared with a message a person can act on, and `main` ends the program with it. A script can test the exit code.

The list after `fails` is exact. Leave `BadAmount` out of `run` and the checker points at the call that gives it:

```console
$ lidra check bill.lid
bill.lid:72:44: read_cents(amount) can fail with BadAmount, and run does not list it
      [amount, ..names] => try report(cents: read_cents(amount), names)
                                             ^
  module Bill: Split a bill so that nobody feels cheated.
```

## Step 4: asking when given nothing

Run with no words, the program so far says `A bill needs at least one person.` and stops. It could ask instead. This is again a decision, with a loser, so it becomes a choice:

```lidra
  choice asks_when_bare "With no words after its name the program asks. Printing help lost: at a table, people answer questions faster than they read."
```

Add an error for input that ends early, and two functions above `main`:

```lidra
error NoAnswer "The input ended before the question was answered."
```

```lidra
fn asked(terminal: system.Terminal, question: Text) -> Text fails NoAnswer {
  terminal.ask(question) else fail NoAnswer
}

fn from_questions(terminal: system.Terminal) -> List<Text>
  fails NobodyPays, BadAmount, NoAnswer
  keeps asks_when_bare
{
  const total = try read_cents(asked(terminal, question: "Total? "))
  const names = try asked(terminal, question: "Who pays? ")
  try report(cents: total, names: names.words())
}
test asks_when_bare {
  const terminal = system.Terminal.mock(typed: ["45.80", "Ann Bo Cy"])
  from_questions(terminal) == [
    "Ann pays 15.27",
    "Bo pays 15.27",
    "Cy pays 15.26",
  ]
}
test from_questions(system.Terminal.mock(typed: ["45.80"])) fails NoAnswer
```

`terminal.ask` prints a question and gives the next typed line as an `Option<Text>`: `None` when the input has ended. `else fail NoAnswer` turns the missing answer into an error.

Both functions take the `system.Terminal` as a parameter. Only `main` is given access by the system, and it hands the terminal on to the code that needs it.

That is also what makes the functions testable. `system.Terminal.mock(typed: [...])` is a stand-in terminal that answers with the lines you give it. The test named `asks_when_bare` proves the choice with one, and the test under it checks what happens when the second answer never comes.

`main` gets the new branch and the new error:

```lidra
fn run(terminal: system.Terminal, settings: system.Settings)
  fails NobodyPays, BadAmount, NoAnswer
{
  const lines = match settings.words {
    [] => try from_questions(terminal)
    [amount, ..names] => try report(cents: read_cents(amount), names)
  }
  for line in lines { terminal.print(line) }
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    NobodyPays | BadAmount | NoAnswer as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
```

Lines typed into a real terminal appear after each question. Here they are piped in, so the two questions run together on one line:

```console
$ printf '45.80\nAnn Bo Cy\n' | lidra run bill.lid
Total? Who pays? Ann pays 15.27
Bo pays 15.27
Cy pays 15.26
```

```console
$ printf '45.80\n' | lidra run bill.lid
Total? Who pays? The input ended before the question was answered.
```

Arguments still work:

```console
$ lidra run bill.lid 9 Ann Bo
Ann pays 4.50
Bo pays 4.50
```

## Step 5: a receipt from a file

Adding up a long receipt by hand invites mistakes. Let the program read one: a text file with one item to a line and its price as the last word.

```text
pizza 18.50
pasta 14

water 2.30
tiramisu 11
```

`bill from dinner.txt Ann Bo Cy` should add the prices, split the sum, print the shares and also write them to `shares.txt`.

A receipt with one unreadable line must not produce shares for the rest of it. Add the rule and an error:

```lidra
  rule receipt_or_nothing "A receipt with a line that cannot be read gives no shares at all."
```

```lidra
error BadLine(number: Int, line: Text) "Line {number} of the receipt has no price: \"{line}\"."
```

Add the function that reads a receipt's text under `report`:

```lidra
fn receipt_total(text: Text) -> Int fails BadLine
  keeps receipt_or_nothing
{
  var sum = 0
  for place, line in text.lines() {
    if line.trimmed().is_empty() { continue }
    const price = line.trimmed().split(" ").last() else ""
    match read_cents(price) {
      amount => sum += amount
      BadAmount => fail BadLine(number: place + 1, line)
    }
  }
  sum
}
test receipt_total("pizza 18.50\n\nwater 2\n") == 2050
test receipt_or_nothing: receipt_total("pizza 18.50\nwine") fails BadLine(
  number: 2,
  line: "wine",
)
```

`receipt_total` takes the text, not a file. It needs no access at all, and its tests need no stand-in. `for place, line in text.lines()` gives each line with its position, counted from 0. `continue` skips an empty line. `fail` leaves the function at the first bad line, so no partial sum escapes.

### A test catches a wrong guess

The first version of this function took the price with `line.words().last()`. The tests failed:

```console
$ lidra check bill.lid
bill.lid:90:1: test failed
  test receipt_total("pizza 18.50\n\nwater 2\n") == 2050
  ^
  receipt_total("pizza 18.50\n\nwater 2\n") gave 5200
  expected 2050
  module Bill: Split a bill so that nobody feels cheated.
...
```

`words()` gives the words of a sentence without punctuation, so `18.50` became `18` and `50`, and the price was read as 50. `split(" ")` cuts at spaces and keeps every character. The test cost one line and found the mistake before any receipt did.

### The file

Add the function that works with files above `main`:

```lidra
fn from_receipt(
  files: system.Files,
  name: Text,
  names: List<Text>,
) -> List<Text>
  fails NobodyPays, BadLine, NoSuchFile, FileError
{
  const total = try receipt_total(files.read_text(name))
  const lines = try report(cents: total, names)
  try files.write_text(name: "shares.txt", text: lines.join("\n"))
  lines
}
test {
  const files = system.Files.mock(["dinner.txt": "pizza 18.50\nwater 2"])
  const lines = from_receipt(files, name: "dinner.txt", names: ["Ann", "Bo"])
  lines == ["Ann pays 10.25", "Bo pays 10.25"]
  files.read_text("shares.txt") == "Ann pays 10.25\nBo pays 10.25"
}
test from_receipt(
  files: system.Files.mock([:]),
  name: "dinner.txt",
  names: ["Ann"],
) fails NoSuchFile("dinner.txt")
```

`system.Files` is the access to the file system. `read_text` can fail with `NoSuchFile` or `FileError`, and `write_text` with `FileError`, so `from_receipt` lists both and passes them on with `try`. The order of the lines keeps the rule: nothing is written until the whole receipt has been read and split.

`system.Files.mock([...])` is a stand-in that holds the files you give it, by name, in memory. The first test hands in a receipt, then reads back the file the function wrote. A block test may hold several conditions, and passes when all are true. The second test hands in no files and expects `NoSuchFile`.

`main` asks for `system.Files` and gets its last branch:

```lidra
fn run(
  terminal: system.Terminal,
  settings: system.Settings,
  files: system.Files,
)
  fails NobodyPays, BadAmount, BadLine, NoAnswer, NoSuchFile, FileError
{
  const lines = match settings.words {
    [] => try from_questions(terminal)
    ["from", name, ..names] => try from_receipt(
      files: files.inside("."),
      name,
      names,
    )
    [amount, ..names] => try report(cents: read_cents(amount), names)
  }
  for line in lines { terminal.print(line) }
}

fn main(
  terminal: system.Terminal,
  settings: system.Settings,
  files: system.Files,
)
  exits 1
{
  match run(terminal, settings, files) {
    NobodyPays | BadAmount | BadLine | NoAnswer | NoSuchFile | FileError as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
```

`files.inside(".")` hands on less than `main` was given: a `system.Files` that reaches only the folder the program was started in and what is under it. `from_receipt` cannot read or write anywhere else, whatever name it is given.

The order of the branches matters. `["from", name, ..names]` stands before `[amount, ..names]`, which would fit the same words.

```console
$ lidra run bill.lid from dinner.txt Ann Bo Cy
Ann pays 15.27
Bo pays 15.27
Cy pays 15.26
```

```console
$ cat shares.txt
Ann pays 15.27
Bo pays 15.27
Cy pays 15.26
```

The errors read as they were declared, or as the library declares them:

```console
$ lidra run bill.lid from lunch.txt Ann
There is no file called lunch.txt.
```

```console
$ lidra run bill.lid from broken.txt Ann
Line 2 of the receipt has no price: "wine".
```

## Step 6: prove the rule for every bill

The test of `adds_up` checks one bill. The rule says "the shares add up", for every bill. A `for any` test states that, and Lidra makes up the values: 100 combinations on each run, awkward ones included. Add it under the other tests of `split`:

```lidra
test adds_up: for any cents in 0 to 100000, people in 1 to 12 {
  split(cents, people).sum() == cents
}
```

```console
$ lidra test bill.lid adds_up
OK: 1 module, 11 functions, 18 tests (2 run, 16 left out)
```

Words after the file's name pick tests: here the two that prove `adds_up`.

To see it work, plant a mistake that the single example does not catch. Cap the leftover cents at 2:

```lidra
  const extra = cents.remainder(people).within(low: 0, high: 2)
```

```console
$ lidra test bill.lid
bill.lid:34:3: test failed
    split(cents, people).sum() == cents
    ^
  with cents = 3, people = 4
  split(cents, people).sum() gave 2
  expected 3
  rule adds_up: The shares add up to the whole bill.
  module Bill: Split a bill so that nobody feels cheated.
```

The example with 1000 cents and 3 people still passes, because its leftover is 1. The `for any` test found a failing bill and shrank it to the simplest one: 3 cents between 4 people. Take the mistake out again.

## The finished program

```lidra
module Bill "Split a bill so that nobody feels cheated."
  rule adds_up "The shares add up to the whole bill."
  rule whole_cents "An amount is in whole cents and is not negative."
  rule receipt_or_nothing "A receipt with a line that cannot be read gives no shares at all."
  choice first_pay_more "Leftover cents go to the first people. Rounding up lost: the table would overpay."
  choice asks_when_bare "With no words after its name the program asks. Printing help lost: at a table, people answer questions faster than they read."

type Share {
  name: Text
  cents: Int
}

error NobodyPays "A bill needs at least one person."
error BadAmount(typed: Text) "\"{typed}\" is not an amount of money, such as 12.50."
error BadLine(number: Int, line: Text) "Line {number} of the receipt has no price: \"{line}\"."
error NoAnswer "The input ended before the question was answered."

fn split(cents: Int, people: Int) -> List<Int> fails NobodyPays
  keeps adds_up, first_pay_more
{
  if people < 1 { fail NobodyPays }
  const each = cents.quotient(people)
  const extra = cents.remainder(people)
  var shares: List<Int> = []
  for person in 1 to people {
    shares = shares.add(if person <= extra { each + 1 } else { each })
  }
  shares
}
test adds_up: split(cents: 1000, people: 3) == [334, 333, 333]
test first_pay_more: split(cents: 5, people: 2) == [3, 2]
test split(cents: 1000, people: 0) fails NobodyPays
test adds_up: for any cents in 0 to 100000, people in 1 to 12 {
  split(cents, people).sum() == cents
}

fn read_cents(typed: Text) -> Int fails BadAmount
  keeps whole_cents
{
  const amount = match Decimal(typed) {
    number => number * 100
    NotANumber => fail BadAmount(typed)
  }
  if amount < 0 or amount != amount.floor() { fail BadAmount(typed) }
  match amount.whole() {
    whole => whole
    TooBig => fail BadAmount(typed)
  }
}
test read_cents("12.50") == 1250
test read_cents("7") == 700
test whole_cents: read_cents("0.125") fails BadAmount("0.125")
test whole_cents: read_cents("-3") fails BadAmount("-3")
test read_cents("lots") fails BadAmount("lots")

fn money(cents: Int) -> Text { (cents / 100).to_text(places: 2) }
test money(1250) == "12.50"
test money(5) == "0.05"

fn divided(cents: Int, names: List<Text>) -> List<Share> fails NobodyPays {
  const parts = try split(cents, people: names.count)
  names.paired(with: parts)
    .map(fn(pair) { Share(name: pair.left, cents: pair.right) })
}
test divided(cents: 1000, names: ["Ann", "Bo", "Cy"]) == [
  Share(name: "Ann", cents: 334),
  Share(name: "Bo", cents: 333),
  Share(name: "Cy", cents: 333),
]

fn report(cents: Int, names: List<Text>) -> List<Text> fails NobodyPays {
  const lines = try divided(cents, names)
  lines.map(fn(share) { "{share.name} pays {money(share.cents)}" })
}

fn receipt_total(text: Text) -> Int fails BadLine
  keeps receipt_or_nothing
{
  var sum = 0
  for place, line in text.lines() {
    if line.trimmed().is_empty() { continue }
    const price = line.trimmed().split(" ").last() else ""
    match read_cents(price) {
      amount => sum += amount
      BadAmount => fail BadLine(number: place + 1, line)
    }
  }
  sum
}
test receipt_total("pizza 18.50\n\nwater 2\n") == 2050
test receipt_or_nothing: receipt_total("pizza 18.50\nwine") fails BadLine(
  number: 2,
  line: "wine",
)

fn asked(terminal: system.Terminal, question: Text) -> Text fails NoAnswer {
  terminal.ask(question) else fail NoAnswer
}

fn from_questions(terminal: system.Terminal) -> List<Text>
  fails NobodyPays, BadAmount, NoAnswer
  keeps asks_when_bare
{
  const total = try read_cents(asked(terminal, question: "Total? "))
  const names = try asked(terminal, question: "Who pays? ")
  try report(cents: total, names: names.words())
}
test asks_when_bare {
  const terminal = system.Terminal.mock(typed: ["45.80", "Ann Bo Cy"])
  from_questions(terminal) == [
    "Ann pays 15.27",
    "Bo pays 15.27",
    "Cy pays 15.26",
  ]
}
test from_questions(system.Terminal.mock(typed: ["45.80"])) fails NoAnswer

fn from_receipt(
  files: system.Files,
  name: Text,
  names: List<Text>,
) -> List<Text>
  fails NobodyPays, BadLine, NoSuchFile, FileError
{
  const total = try receipt_total(files.read_text(name))
  const lines = try report(cents: total, names)
  try files.write_text(name: "shares.txt", text: lines.join("\n"))
  lines
}
test {
  const files = system.Files.mock(["dinner.txt": "pizza 18.50\nwater 2"])
  const lines = from_receipt(files, name: "dinner.txt", names: ["Ann", "Bo"])
  lines == ["Ann pays 10.25", "Bo pays 10.25"]
  files.read_text("shares.txt") == "Ann pays 10.25\nBo pays 10.25"
}
test from_receipt(
  files: system.Files.mock([:]),
  name: "dinner.txt",
  names: ["Ann"],
) fails NoSuchFile("dinner.txt")

fn run(
  terminal: system.Terminal,
  settings: system.Settings,
  files: system.Files,
)
  fails NobodyPays, BadAmount, BadLine, NoAnswer, NoSuchFile, FileError
{
  const lines = match settings.words {
    [] => try from_questions(terminal)
    ["from", name, ..names] => try from_receipt(
      files: files.inside("."),
      name,
      names,
    )
    [amount, ..names] => try report(cents: read_cents(amount), names)
  }
  for line in lines { terminal.print(line) }
}

fn main(
  terminal: system.Terminal,
  settings: system.Settings,
  files: system.Files,
)
  exits 1
{
  match run(terminal, settings, files) {
    NobodyPays | BadAmount | BadLine | NoAnswer | NoSuchFile | FileError as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
```

### Look at its intent

```console
$ lidra intent bill.lid
module Bill: Split a bill so that nobody feels cheated.
  rule adds_up: The shares add up to the whole bill.
    kept by fn split
    proved by the tests on lines 30 and 33
  rule whole_cents: An amount is in whole cents and is not negative.
    kept by fn read_cents
    proved by the tests on lines 52 and 53
  rule receipt_or_nothing: A receipt with a line that cannot be read gives no shares at all.
    kept by fn receipt_total
    proved by the test on line 91
  choice first_pay_more: Leftover cents go to the first people. Rounding up lost: the table would overpay.
    kept by fn split
    proved by the test on line 31
  choice asks_when_bare: With no words after its name the program asks. Printing help lost: at a table, people answer questions faster than they read.
    kept by fn from_questions
    proved by the test on line 108
```

This is what a reviewer reads: five sentences, the code that keeps each, and the test that proves it. A change that touches one of them shows up as a failing test with that sentence in it.

### See what no test runs

```console
$ lidra cover bill.lid
Rules     3 of 3 have a test that runs the code that keeps them
Lines     85%    35 of 41
Branches  62%    28 of 45

Never run:
  bill.lid:37 fn read_cents
    rule whole_cents: An amount is in whole cents and is not negative.
    line 47: TooBig => fail BadAmount(typed)
  bill.lid:76 fn receipt_total
    rule receipt_or_nothing: A receipt with a line that cannot be read gives no shares at all.
    line 82, never the value after else: const price = line.trimmed().split(" ").last() else ""
...
  bill.lid:138 fn main
```

The report lists code that keeps a rule first. No test gives `read_cents` a number too big for an `Int`, and `main` is never run by a test, because tests cannot call `main`. That is why `main` is fourteen lines that only choose a branch, and everything else lives in functions that take their access as parameters. [Coverage and broken lines](../testing/coverage.md) explains each kind of line in the report.

### Build it

```console
$ lidra build bill.lid
Built bill
```

```console
$ ./bill 30 Ann Bo
Ann pays 15.00
Bo pays 15.00
```

```console
$ ./bill from dinner.txt Ann Bo
Ann pays 22.90
Bo pays 22.90
```

`bill` is a native program that needs nothing installed. `lidra check` printed `wasm: yes` for it all along, so `lidra build bill.lid --wasm` can also write one `bill.wasm` file for the command line of any system.

## What this project used

| Idea | Where | Read more |
| --- | --- | --- |
| Goal, rules, choices, `keeps`, proving tests | Step 1 | [Intent](../guide/intent.md) |
| Errors with values, `fails`, `fail`, `try`, `match` | Steps 1 to 3 | [Errors](../guide/errors.md) |
| Exact numbers, `quotient`, `Decimal(text)` | Steps 1 and 2 | [Numbers](../library/numbers.md) |
| Records, function values, `paired`, `map` | Step 3 | [Types](../guide/types.md), [List](../library/lists.md) |
| List patterns in `match` | Step 3 | [Choosing](../guide/choosing.md#patterns) |
| `system.Settings`, `system.Terminal`, `system.Files`, handing access on | Steps 3 to 5 | [Access](../guide/access.md) |
| `system.Terminal.mock`, `system.Files.mock` | Steps 4 and 5 | [Stand-ins](../testing/stand-ins.md) |
| `for any` | Step 6 | [Tests with made-up values](../testing/property-tests.md) |

Things to try next: a tip given as a percent, with a type that keeps the percent in range ([Types with rules](../guide/types.md#types-with-rules)), or receipts read line by line from a file of any size ([Opening and closing with `with`](../guide/closing-things.md)).

## See also

- Next: [Worked project: a to-do app with a screen](project-todo.md)
- [Terminal programs](../platforms/terminal.md)
- [Terminal](../library/terminal.md) and [Files](../library/files.md) in the standard library
- [Testing overview](../testing/overview.md)
- [lidra cover](../tool/cover.md)
