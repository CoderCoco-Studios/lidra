---
title: A tour of Lidra
summary: The whole language in 24 short steps, each with one idea, a small program that runs and its output, ending with pointers into the guide.
---

This tour takes 15 to 20 minutes. Each step shows one idea in a whole program and what it prints. You can read it straight through, or save each program under the file name given and run it with `lidra run`. It assumes that you know another programming language and that `lidra` is installed, as [Install Lidra](install.md) describes.

Every program starts with a `module` line that names the file's contents and says what the file is for, which is its goal. A file is named after its module, so the module `Names` is saved as `names.lid`. [Your first program](hello.md) explains both.

## Basics

### 1. Hello

```lidra
module Hello "Greet someone. The smallest useful program."

fn greeting(name: Text) -> Text { "Hello, {name}!" }
test greeting("world") == "Hello, world!"

fn main(terminal: system.Terminal) { terminal.print(greeting("world")) }
```

```console
$ lidra run hello.lid
Hello, world!
```

A program starts at `main`. `main` asks for what the program may touch, here a `system.Terminal`, and prints through it. The system that starts the program hands `main` each access it asks for; no other function is given one from outside. There are nine kinds of access: `system.Terminal`, `system.Screen`, `system.Files`, `system.Network`, `system.Clock`, `system.Random`, `system.Settings`, `system.Programs` and `system.Agents`. `lidra guide system` lists them, and [Access](../guide/access.md#the-kinds-of-access) says what each is for. The `test` line under `greeting` is run before the program starts.

### 2. Names and values

```lidra
module Names "Show how values get their names."

const price = 2.50

fn main(terminal: system.Terminal) {
  const cups = 3
  var total = price * cups
  total += 1
  terminal.print("{cups} cups and a biscuit cost {total}")
}
```

```console
$ lidra run names.lid
3 cups and a biscuit cost 8.5
```

`const` names a value that never changes. `var` names one that can, and lives only inside one function. Types are inferred: `cups` is an `Int`, `price` a `Decimal`. A name that nothing reads is a problem, and so is a second use of a name that is already visible.

More: [Names and values](../guide/values.md).

### 3. Numbers are exact

```lidra
module Numbers "Show that sums come out exact."

fn main(terminal: system.Terminal) {
  terminal.print("{0.1 + 0.2}")
  if 0.1 + 0.2 == 0.3 { terminal.print("0.1 + 0.2 is 0.3") }
  terminal.print("{7 / 2}")
  terminal.print("{7.quotient(2)} remainder {7.remainder(2)}")
  terminal.print((10 / 3).to_text(places: 2))
  terminal.print("{2 + 3 * 4}")
}
```

```console
$ lidra run numbers.lid
0.3
0.1 + 0.2 is 0.3
3.5
3 remainder 1
3.33
14
```

A number with a point is a `Decimal`, exact to 34 digits, so sums of money come out right. `/` always gives a `Decimal`. Whole-number division is `quotient`, with `remainder` beside it. Binary floating point is the type `Float`, used by name.

More: [Types](../guide/types.md#numbers), [Operators](../guide/operators.md).

### 4. Text

```lidra
module Words "Show what a text can do."

fn main(terminal: system.Terminal) {
  const name = "Ada Lovelace"
  terminal.print("{name} has {name.characters.count} characters")
  terminal.print(name.uppercase())
  terminal.print(name.words().join(" and "))
  terminal.print("Half of 9 is {9 / 2}, and a brace is \{")
}
```

```console
$ lidra run words.lid
Ada Lovelace has 12 characters
ADA LOVELACE
Ada and Lovelace
Half of 9 is 4.5, and a brace is {
```

Braces in a text hold an expression, and that is the only way to join texts: `+` adds numbers only. A brace takes a text or a number. Anything else is turned into text first, as `join` does for the list here.

More: [Text](../library/text.md).

### 5. Functions and named arguments

```lidra
module Tea "Work out what an order of tea costs."

fn price(cups: Int, each: Decimal) -> Decimal { cups * each }

fn label(cups: Int) -> Text {
  if cups == 1 { return "1 cup" }
  "{cups} cups"
}

fn main(terminal: system.Terminal) {
  const cups = 3
  terminal.print("{label(cups)}: {price(cups, each: 2.50)}")
  terminal.print("{label(1)}: {price(cups: 1, each: 2.50)}")
}
```

```console
$ lidra run tea.lid
3 cups: 7.5
1 cup: 2.5
```

The last expression of a function is its result. `return` only leaves early. A call with two or more arguments names each one, in the declared order, so `price(cups: 1, each: 2.50)` reads without looking anything up. A variable spelled like its parameter stands alone: `price(cups, each: 2.50)`.

More: [Functions and calls](../guide/functions.md).

### 6. `if` gives a value

```lidra
module Shipping "Tell a customer what shipping costs."

fn shipping(total: Decimal) -> Decimal {
  if total >= 50 { 0 } else { 5 }
}

fn main(terminal: system.Terminal) {
  const total = 62
  const words = if shipping(total) == 0 { "free" } else { "extra" }
  terminal.print("Shipping is {words}")
}
```

```console
$ lidra run shipping.lid
Shipping is free
```

`if` is an expression, so there is no `a ? b : c`. Conditions take no parentheses, and blocks always take braces. Logic is spelled out: `and`, `or`, `not`.

More: [Choosing: if and match](../guide/choosing.md).

## Collections and loops

### 7. Lists

```lidra
module Shopping "Keep a shopping list."

fn main(terminal: system.Terminal) {
  const list = ["milk", "eggs"]
  const longer = list.add("tea")
  const first = longer[0] else "nothing"
  const eighth = longer[7] else "nothing"
  terminal.print(list.join(", "))
  terminal.print(longer.join(", "))
  terminal.print("{longer.count} things, first {first}, eighth {eighth}")
  terminal.print(longer.sorted().join(", "))
}
```

```console
$ lidra run shopping.lid
milk, eggs
milk, eggs, tea
3 things, first milk, eighth nothing
eggs, milk, tea
```

Values do not change. `list.add("tea")` gives a new list and leaves `list` as it was. An index may be outside the list, so `longer[7]` gives an `Option`, and `else` supplies the value to use when nothing is there.

More: [List](../library/lists.md), [Changing data](../guide/changing-data.md).

### 8. Maps

```lidra
module Stock "Count what is on the shelf."

fn main(terminal: system.Terminal) {
  var shelf: Map<Text, Int> = ["tea": 4, "milk": 1]
  shelf["eggs"] = 12
  shelf["tea"] = (shelf["tea"] else 0) + 1
  const jam = shelf["jam"] else 0
  terminal.print("{jam} jam")
  for thing, count in shelf { terminal.print("{thing}: {count}") }
}
```

```console
$ lidra run stock.lid
0 jam
tea: 5
milk: 1
eggs: 12
```

A map is written like a list with `key: value` items, and `[:]` is the empty one. Assigning to a key of a `var` adds or replaces it. A lookup gives an `Option`, like a list's index. A map keeps the order in which its keys were added.

More: [Map and Set](../library/maps-and-sets.md).

### 9. Loops

```lidra
module Loops "Show the two loops."

fn main(terminal: system.Terminal) {
  var sum = 0
  for number in 1 to 5 { sum += number }
  terminal.print("1 to 5 adds up to {sum}")

  for place, name in ["Ann", "Bo"] { terminal.print("{place + 1}. {name}") }

  var left = 100
  var days = 0
  while left > 10 {
    left = left.quotient(2)
    days += 1
  }
  terminal.print("{left} left after {days} days")
}
```

```console
$ lidra run loops.lid
1 to 5 adds up to 15
1. Ann
2. Bo
6 left after 4 days
```

`for` goes through a range, a list, a map or a text's lines. `1 to 5` includes 5, and `0 until 5` does not. With two names, a `for` over a list gives the position too, counted from 0. `while` loops on a condition. `break` and `continue` work as elsewhere.

More: [Repeating: for and while](../guide/repeating.md).

## Your own types

### 10. Records

```lidra
module Library "Keep track of books."

type Book {
  title: Text
  pages: Int
  read: Bool
}

fn main(terminal: system.Terminal) {
  const book = Book(title: "Emma", pages: 474, read: false)
  const finished = book.copy(read: true)
  terminal.print("{book.title}: {book.pages} pages")
  terminal.print(Json.write(finished))
  if book != finished { terminal.print("The first book is unchanged.") }
}
```

```console
$ lidra run library.lid
Emma: 474 pages
{"title":"Emma","pages":474,"read":true}
The first book is unchanged.
```

A `type` with fields is a record. Making one names every field: a field has no default, so every place that makes a record decides. `copy` gives a new record with some fields changed. Records compare with `==` field by field, and `Json.write` turns one into JSON with no code from you.

More: [Types](../guide/types.md#records).

### 11. Types with cases, and `match`

```lidra
module Shapes "Work out how much paint a shape needs."

type Shape =
  | Square(side: Decimal)
  | Rectangle(wide: Decimal, high: Decimal)
  | Dot

fn area(shape: Shape) -> Decimal {
  match shape {
    Square(side) => side * side
    Rectangle(wide, high) => wide * high
    Dot => 0
  }
}

fn main(terminal: system.Terminal) {
  terminal.print("{area(Square(3))}")
  terminal.print("{area(Rectangle(wide: 2, high: 4.5))}")
  terminal.print("{area(Dot)}")
}
```

```console
$ lidra run shapes.lid
9
9
0
```

A type can be one of several cases, each with its own values. It is called a sum type, tagged union or enum with data elsewhere. `match` takes the value apart, and the checker makes sure every case has a branch. Leave `Dot` out and it says `this match has no branch for Dot`.

More: [Types with cases](../guide/types.md#types-with-cases), [match](../guide/choosing.md#match).

### 12. Nothing there: `Option`

```lidra
module Phonebook "Find somebody's number."

const numbers = ["Ann": "555 0101", "Bo": "555 0199"]

fn number(name: Text) -> Option<Text> { numbers[name] }

fn main(terminal: system.Terminal) {
  terminal.print(number("Ann") else "not listed")
  terminal.print(number("Cy") else "not listed")
  if number("Bo") is Some(found) { terminal.print("Bo: {found}") }
  match number("Cy") {
    Some(found) => terminal.print(found)
    None => terminal.print("Nobody called Cy")
  }
}
```

```console
$ lidra run phonebook.lid
555 0101
not listed
Bo: 555 0199
Nobody called Cy
```

Lidra has no null. A value that may be missing has the type `Option<T>`, which is `Some(value)` or `None`, and the checker does not let you use it as if it were there. Three ways take it apart: `else` with a value to use, `if ... is Some(name)`, and `match`.

More: [Bool, Option and comparison](../library/bool-and-option.md).

### 13. Matching text

```lidra
module Commands "Understand what somebody typed."

fn answer(line: Text) -> Text {
  match line {
    "add {title}" => "Adding {title}"
    "done {number}" => "Finishing number {number}"
    "clear" => "Clearing"
    _ => "Type add, done or clear"
  }
}

fn main(terminal: system.Terminal) {
  terminal.print(answer("add Buy milk"))
  terminal.print(answer("done 2"))
  terminal.print(answer("dance"))
}
```

```console
$ lidra run commands.lid
Adding Buy milk
Finishing number 2
Type add, done or clear
```

A text pattern with braces fits a text of that shape and names the parts. Together with `split`, `after` and `before` this does the work that regular expressions do elsewhere, and Lidra has none.

More: [Patterns](../guide/choosing.md#patterns).

## Errors and intent

### 14. Errors are given back

```lidra
module Ages "Read an age that somebody typed."

error NotAnAge(typed: Text) "\"{typed}\" is not an age."
error TooOld(age: Int) "Nobody is {age}."

fn read_age(typed: Text) -> Int fails NotAnAge, TooOld {
  match Int(typed) {
    number => if number > 150 { fail TooOld(number) } else { number }
    NotANumber => fail NotAnAge(typed)
  }
}

fn next_year(typed: Text) -> Int fails NotAnAge, TooOld {
  const now = try read_age(typed)
  now + 1
}

fn run(terminal: system.Terminal) fails NotAnAge, TooOld {
  const first = try next_year("41")
  terminal.print("{first}")
  match next_year("900") {
    number => terminal.print("{number}")
    TooOld as problem => terminal.print("Refused: {problem.message}")
    NotAnAge => terminal.print("Not a number")
  }
  const last = try next_year("old")
  terminal.print("{last} is never printed")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NotAnAge | TooOld as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run ages.lid
42
Refused: Nobody is 900.
"old" is not an age.
```

Nothing is thrown. An `error` is declared with its values and its message. A function lists every error it can give back after `fails`, and gives one back with `fail`. A caller must deal with a call that can fail: `try` passes the error on to its own caller, and `match` handles it, with a branch for the result and one for each error. Here `Int(typed)` itself can fail with `NotANumber`.

The last call fails inside `run`, which passes the error on. `main` handles it: `system.exit` prints the error's message to standard error and ends the program with exit code 1, and `exits 1` says so on the first line.

More: [Errors](../guide/errors.md).

### 15. Rules, choices and their tests

```lidra
module Fees "Tell a library what a late book costs."
  rule top_fee "One book never costs more than 5."
  choice whole_days "Counts whole days. Hours lost: the desk writes only dates."

fn fee(days: Int) -> Decimal
  keeps top_fee, whole_days
{
  (0.25 * days).within(low: 0, high: 5)
}
test fee(2) == 0.50
test top_fee: fee(90) == 5
test whole_days: fee(1) == 0.25

fn main(terminal: system.Terminal) { terminal.print("{fee(3)}") }
```

```console
$ lidra run fees.lid
0.75
```

This is what sets Lidra apart. A `rule` states what must always hold, and a `choice` what was decided and what lost. `keeps` links the function to both, and a `test` that starts with the name proves it. `lidra intent` shows the result:

```console
$ lidra intent fees.lid
module Fees: Tell a library what a late book costs.
  rule top_fee: One book never costs more than 5.
    kept by fn fee
    proved by the test on line 11
  choice whole_days: Counts whole days. Hours lost: the desk writes only dates.
    kept by fn fee
    proved by the test on line 12
```

Raise the cap to 6 in the code, and the failure names the rule:

```console
$ lidra test fees.lid
fees.lid:11:1: test failed
  test top_fee: fee(90) == 5
  ^
  fee(90) gave 6
  expected 5
  rule top_fee: One book never costs more than 5.
  module Fees: Tell a library what a late book costs.
```

`lidra test` also fails while a rule has no test at all. There are no comments in Lidra: a reason that matters is a goal, a rule or a choice, and those are checked.

More: [Intent: goals, rules and choices](../guide/intent.md).

### 16. Types that keep a rule

```lidra
module Percents "Keep a share between nothing and all."

type Percent: Int "A share of a whole."
  rule in_range "A percent is from 0 to 100." { value >= 0 and value <= 100 }

fn of_ten(points: Int) -> Percent fails Percent.in_range {
  try Percent(points * 10)
}

fn run(terminal: system.Terminal) fails Percent.in_range {
  const half = Percent(50)
  const most = try of_ten(8)
  terminal.print("{half.value} and {most.value}")
  const wrong = try of_ten(14)
  terminal.print("{wrong.value}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    Percent.in_range as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run percents.lid
50 and 80
A percent is from 0 to 100.
```

`type Percent: Int` is a named type: a new type around an `Int`, which the checker never mixes up with a plain number. Its rule has code, and the program runs that code each time a `Percent` is made. So making one can fail with the error `Percent.in_range`. `Percent(50)` needs no `try`, because the checker ran the rule on the literal while building.

More: [Types with rules](../guide/types.md#types-with-rules).

### 17. Functions as values

```lidra
module Prices "Show a price list with tax."

fn with_tax(price: Decimal) -> Decimal { price * 1.2 }

fn main(terminal: system.Terminal) {
  const prices = [2.50, 10, 40]
  const taxed = prices.map(with_tax)
  const cheap = taxed.filter(fn(price) { price < 20 })
  const double = fn(price: Decimal) { price * 2 }
  terminal.print(taxed.map(fn(price) { "{price}" }).join(", "))
  terminal.print("{cheap.count} are cheap, and they add up to {cheap.sum()}")
  terminal.print("{double(4)}")
}
```

```console
$ lidra run prices.lid
3, 12, 48
2 are cheap, and they add up to 15
8
```

A function's name is a value, and `fn(price) { ... }` writes one in place. `map` and `filter` take either. Function values see the names around them and cannot change them.

More: [Functions as values](../guide/functions.md#functions-as-values).

## Programs that do things

### 18. Access is handed over

```lidra
module Notes "Count the lines of a note."

fn lines_in(files: system.Files, name: Text) -> Int
  fails NoSuchFile, FileError
{
  const text = try files.read_text(name)
  text.lines().count
}
test {
  const files = system.Files.mock(["note.txt": "milk\neggs\ntea"])
  lines_in(files, name: "note.txt") == 3
}
test lines_in(
  files: system.Files.mock([:]),
  name: "none.txt",
) fails NoSuchFile("none.txt")

fn run(terminal: system.Terminal, files: system.Files)
  fails NoSuchFile, FileError
{
  const count = try lines_in(files, name: "note.txt")
  terminal.print("{count} lines")
}

fn main(terminal: system.Terminal, files: system.Files) exits 1 {
  match run(terminal, files) {
    NoSuchFile | FileError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run notes.lid
2 lines
```

No code can open a file by itself. `main` asks for `system.Files`, and hands it to the function that needs it. A function's parameters therefore say everything it can reach. Tests do not use the real disk: `system.Files.mock` makes a stand-in that holds the files you give it. The same goes for `system.Network`, `system.Clock` and `system.Random`.

More: [Access: what a program can reach](../guide/access.md), [Stand-ins](../testing/stand-ins.md).

### 19. An app remembers

```lidra
app Piggy "Keep count of pocket money."
  rule no_debt "Taking out more than there is changes nothing."
  state saved: Decimal = 0

error NotEnough(saved: Decimal) "There is only {saved}."

action put(amount: Decimal) { saved += amount }

action take(amount: Decimal) fails NotEnough
  keeps no_debt
{
  if amount > saved { fail NotEnough(saved) }
  saved -= amount
}

test after [put(5), take(2)] saved == 3

fn spend(piggy: Piggy, amount: Decimal) -> Text {
  match piggy.after(take(amount)) {
    left => "Saved: {left.saved}"
    NotEnough as problem => problem.message
  }
}
test no_debt: spend(piggy: Piggy(saved: 5), amount: 9) == "There is only 5."

fn main(terminal: system.Terminal) {
  const piggy = Piggy(saved: 5)
  terminal.print(spend(piggy, amount: 2))
  terminal.print(spend(piggy, amount: 9))
  terminal.print("Saved: {piggy.saved}")
}
```

```console
$ lidra run piggy.lid
Saved: 3
There is only 5.
Saved: 5
```

Lidra has no classes. A program that must remember something declares one `app`: its `state`, and the `action`s that are the only code able to change it. An action reads like assignment, but it is a function from the old state to a new one. `piggy.after(take(2))` gives the state after the action and leaves `piggy` alone. An action that fails changes nothing. The last line shows that `piggy` still holds 5.

`test after [actions] condition` runs actions from the starting state and checks the state.

More: [Apps: state and actions](../guide/apps.md).

### 20. An app in the terminal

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

test no_debt: typing ["put 5", "take 9", "take 2"] shows [
  "Saved: 5",
  "There is only 5.",
  "Saved: 3",
]
```

```console
$ printf 'put 5\ntake 9\ndance\ntake 2\n' | lidra run piggy.lid
Saved: 5
There is only 5.
Type: put <amount> or take <amount>.
Saved: 3
```

`terminal.run` is the loop of a terminal app. It reads a line, turns it into an action with `read`, runs the action, and prints what `show` gives. An error is printed and the state stays. Outside an action, a call such as `put(5)` does not run it. It makes a value of type `Action`, which is why `read` can give one back.

`test typing [...] shows [...]` runs `main` with those lines typed, and compares the answers.

More: [Running an app in the terminal](../guide/apps.md#running-an-app-in-the-terminal).

### 21. An app with a screen

```lidra
app Counter "Count things, one press at a time."
  rule not_below_zero "The count never goes below zero."
  state count: Int = 0

error AtZero "It is already zero."

action more() { count += 1 }

action less() fails AtZero
  keeps not_below_zero
{
  if count == 0 { fail AtZero }
  count -= 1
}

view Front(counter: Counter) {
  Page(title: "Counter") {
    Column(gap: Medium) {
      Readout(label: "Count", words: "{counter.count}")
      Row(gap: Small) {
        Button(label: "Less", press: less())
        Button(label: "More", press: more(), tone: Strong)
      }
    }
  }
}

fn main(screen: system.Screen) { screen.run(Front) }

test doing [Press("More"), Press("More")] shows ["Count: 2"]
test not_below_zero: doing [Press("Less")] shows ["It is already zero."]
```

```console
$ lidra draw counter.lid --rows 7 --columns 40
  Counter

  Count: 0

  [ Less ] [ More ]


```

A `view` says what the screen shows for a state, and a button holds the action to send when it is pressed. The same description is drawn as a page in the browser, in a window, in a terminal or on a phone. `lidra run counter.lid` opens the app. `lidra draw` prints its first screen as rows of characters, and `test doing [...] shows [...]` presses buttons without a screen.

More: [Screens overview](../screens/overview.md).

### 22. Doing things at once

```lidra
module Lengths "Measure several texts at once."

fn measure(text: Text) -> Int { text.words().count }

fn main(terminal: system.Terminal) {
  const texts = ["one two", "three", "four five six"]
  const counts = texts.map_together(measure)
  terminal.print(counts.map(fn(count) { "{count}" }).join(", "))

  together {
    const first = measure("a b c d")
    const second = measure("e f")
  }
  terminal.print("{first + second}")
}
```

```console
$ lidra run lengths.lid
2, 1, 3
6
```

`map_together` runs a function for every item side by side and gives the results in the list's order. Each line of a `together` block is a task: all start together, and the block ends when every one has ended. There is no `async` or `await`. Because values do not change, tasks cannot disturb each other's data.

More: [Doing things at once](../guide/at-once.md).

### 23. Several files

`prices.lid` shows a function to other files with `export`:

```lidra
module Prices "Know what each tea costs."

export fn price(tea: Text) -> Decimal {
  match tea {
    "green" => 2.50
    _ => 3
  }
}
test price("green") == 2.50
```

`order.lid`, in the same folder, imports it by the module's name:

```lidra
module Order "Add up an order of tea."

import price from Prices

fn total(teas: List<Text>) -> Decimal { teas.map(price).sum() }
test total(["green", "black"]) == 5.50

fn main(terminal: system.Terminal, settings: system.Settings) {
  terminal.print("{total(settings.words)}")
}
```

```console
$ lidra run order.lid green green black
8
```

Each file says what it is for. What a file does not export stays its own.

More: [Files, modules and imports](../guide/files-and-modules.md).

### 24. The tool

One command-line tool does everything. Run on the file from step 15:

```console
$ lidra check fees.lid
OK: 1 module, 2 functions, 3 tests (3 run)
native: yes. page: no, it has no Screen. wasm: yes.
```

| Command | What it does |
| --- | --- |
| `lidra check file.lid` | Puts the file in Lidra's one layout, checks it, runs the tests a change could affect |
| `lidra test file.lid` | The same, and fails while a rule has no test |
| `lidra run file.lid` | Checks, tests, then runs the program |
| `lidra build file.lid` | Writes a native program, or a `.wasm` file or a page |
| `lidra intent file.lid` | Shows the goals, rules and choices with their code and tests |
| `lidra cover file.lid` | Lists what no test runs |
| `lidra guide word` | Explains a word of the language, a type or a function, or prints an example |

More: [The lidra command](../tool/overview.md).

## Where to go next

| You want to | Read |
| --- | --- |
| Compare Lidra with the language you know | [Coming from another language](coming-from.md) |
| Build a complete terminal program | [Worked project: split a bill in the terminal](project-bill.md) |
| Build an app with a screen | [Worked project: a to-do app with a screen](project-todo.md) |
| Learn each part properly | The language guide, from [Intent](../guide/intent.md) onward |
| Use a JavaScript, Python, Java, Rust, Go or C library | [Using libraries from other languages](../interop/overview.md) |
| Look up a function | [Standard library overview](../library/index.md) |
| Read the exact rules | [About the language reference](../reference/introduction.md) |

Things this tour left out: sharing fields between records with [`include`](../guide/reusing-types.md), functions for many types, functions that call themselves, lending a variable with [`shared`](../guide/pointers.md), opening and closing with [`with`](../guide/closing-things.md), and [bugs](../guide/errors.md#bugs-what-should-never-happen), which mark what should never happen.

## See also

- Next: [Coming from another language](coming-from.md)
- [Your first program](hello.md)
- [Intent: goals, rules and choices](../guide/intent.md)
- [Glossary](../reference/glossary.md)
- [Keywords and operators](../reference/keywords.md)
