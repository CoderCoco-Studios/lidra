# Lidra in one page

Lidra is a small typed language where the reason for the code is part of the code.
Trust this page and the checker, not habit.

    lidra check file.lid    fix what it says and run it again. It also rewrites the file
                              in Lidra's one layout, so read it again before you edit it
    lidra test file.lid     the same, and every rule must have a test: finish with this
    lidra run file.lid words
    lidra guide while         any word of the language or name of a function
    lidra guide List          what a type can do: Text, Int, Decimal, Map, Set, Option, Date,
                              Json, Files, Terminal, Agents (MCP), ...
    lidra guide word_count    a whole example. Also todo (saves), links (work at once),
                              sums (types inside themselves), calculator (typed commands)
    lidra guide screens       programs with buttons and pages
    lidra guide tests         long tests and mocks

## A program

File `late_fees.lid`, named after its module `LateFees`:

```
module LateFees "Tell a library what each reader owes for late books."
  rule never_negative "A book brought back early costs nothing."
  rule top_fee "One book never costs more than 5."

type Loan {
  reader: Text
  days_late: Int
  kind: Kind
}

type Kind = Book | Film(discs: Int)

error BadLine(line: Text) "Cannot read \"{line}\"."

const per_day = 0.25
const most_per_loan = 5

fn fee(loan: Loan) -> Decimal
  choice whole_days "Counts whole days. Hours lost: the desk writes only dates."
  keeps never_negative, top_fee
{
  const rate = match loan.kind {
    Book => per_day
    Film(discs) => per_day * discs
  }
  (rate * loan.days_late).within(low: 0, high: most_per_loan)
}
test never_negative: fee(Loan(reader: "Ann", days_late: -2, kind: Book)) == 0
test top_fee: fee(Loan(reader: "Ann", days_late: 90, kind: Film(2))) == 5

fn read_loan(line: Text) -> Loan fails BadLine {
  match line.split(",") {
    [reader, days] => match Int(days) {
      number => Loan(reader: reader.trimmed(), days_late: number, kind: Book)
      NotANumber => fail BadLine(line)
    }
    _ => fail BadLine(line)
  }
}
test read_loan("Ann, soon") fails BadLine("Ann, soon")

fn owed(loans: List<Loan>) -> Map<Text, Decimal> {
  var sums: Map<Text, Decimal> = [:]
  for loan in loans {
    sums[loan.reader] = (sums[loan.reader] else 0) + fee(loan)
  }
  sums
}

fn report(files: system.Files, name: Text) -> List<Text>
  fails BadLine, NoSuchFile, FileError
{
  const text = try files.read_text(name)
  const loans = try text.lines().map(read_loan)
  owed(loans).entries()
    .sorted_by(fn(entry) { entry.key })
    .map(fn(entry) { "{entry.key}: {entry.value.to_text(places: 2)}" })
}
test {
  const files = system.Files.mock(["a.csv": "Bo,4\nAnn,2\nBo,1"])
  report(files, name: "a.csv") == ["Ann: 0.50", "Bo: 1.25"]
}

fn run(terminal: system.Terminal, files: system.Files, settings: system.Settings)
  fails BadLine, NoSuchFile, FileError
{
  const name = settings.words.first() else "loans.csv"
  for line in try report(files, name) { terminal.print(line) }
}

fn main(terminal: system.Terminal, files: system.Files, settings: system.Settings) exits 1 {
  match run(terminal, files, settings) {
    BadLine | NoSuchFile | FileError as problem => system.exit(1, saying: problem.message)
  }
}
```

## A program that remembers

Only actions change `state`. One that fails changes nothing.

```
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

## Rules of the language

- **Intent.** A `rule` must always hold, a `choice` says what was decided and what
  lost. `keeps` links code to them, and `test name:` proves them. One for a single
  function stands on it, without `keeps`. A `const`, `var` or `state` may have a
  `choice` below it. Never weaken one to pass: ask the owner. No comments exist.
- **Calls.** With two or more inputs, name each value, in the declared order:
  `price(tea: tea.green, count: 2)`. Only a name spelled like its input stands
  alone: `price(tea, count: 2)`.
- **Results.** The last expression is the result. `return` only leaves early.
- **Errors** are given back. List them after `fails`. A call that can fail needs
  `try` (pass it on) or `match` (a branch for the result and one for each error; only the
  errors when it gives nothing). An error that leaves `main` prints its words and
  exits with code 1.
- **Tests** cannot call `main`, so keep it short.
  `lidra cover file.lid` lists what no test runs.
- **Nothing there** is `None` of an `Option`. `list[0]` and `map[key]` give an
  `Option`: use `else`, `match`, or `if list[0] is Some(first) { ... }`.
- **Values** do not change: `names.add(x)` gives a new list, so
  `names = names.add(x)`. `var` is only for a name inside a function. A
  function may change it with `shared` in both: `fn sort(shared names: List<Text>)`,
  `sort(shared names)`. For links: `lidra guide Pool`.
- **Fields in common**: `lidra guide include`.
- **Numbers.** `Int` and exact `Decimal`. `/` gives `Decimal`; for whole ones use
  `n.quotient(2)` and `n.remainder(2)`. `1 to 10` holds 10, `0 until 10` does not.
  `5.seconds` is a time.
- **Access.** Files, network, clock and chance reach a function only as inputs, from
  `main`. Tests use `system.Files.mock(...)`.
- **`and` with `or`** needs parentheses. Join text: `"{a} and {b}"`. Code
  inside the braces has no quotes. An error there is `{problem.message}`.
- **`text.words()`** drops punctuation, so `-5` becomes `5`. `split(" ")` does not.
- **Loops** are `for` and `while`. A range is for loops.
- **A function that calls itself** is `recursive fn` with a line `ends "why it stops"`.
- **Several files.** `module Prices in Shop`. `export fn`, then `import total from Orders` for `orders.lid`.
- **Packages**: `lidra guide packages`. JS, Python, Java, C, Rust,
  Go: `lidra guide libraries`.

| Habit | In Lidra |
|---|---|
| `class` | `type` and functions, or one `app` |
| `throw`, `catch` | `fail`, `match` |
| `null` | `Option` |
| `a ? b : c` | `if a { b } else { c }` |
| `x => x + 1` | `fn(x) { x + 1 }` |
| `reduce` | a `for` that changes a `var` |
| regular expressions | `match` with `"add {title}"`, `split`, `after`, `before` |
| `async`, `await` | `together { ... }`, `map_together` |
