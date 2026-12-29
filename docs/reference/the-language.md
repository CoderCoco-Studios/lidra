# The language

Everything on this tab works today.

- [Reasons: goal, rule, choice](#reasons-goal-rule-choice)
  - [Where a reason can stand](#where-a-reason-can-stand)
  - [Reasons on functions and variables](#reasons-on-functions-and-variables)
- [Names and values](#names-and-values)
- [Functions and calls](#functions-and-calls)
- [Types](#types)
- [Reusing types](#reusing-types)
- [Changing data](#changing-data)
- [Pointers](#pointers)
- [Operators](#operators)
- [Choosing: if and match](#choosing-if-and-match)
- [Repeating](#repeating)
- [Errors](#errors)
- [Apps: programs that remember](#apps-programs-that-remember)
- [Doing things at once](#doing-things-at-once)
- [Files, and what a program can touch](#files-and-what-a-program-can-touch)
- [Memory](#memory)
- [If you know another language](#if-you-know-another-language)

## Reasons: goal, rule, choice

The top of a file says why it exists. Code points back to it, and tests prove it.

```
goal Bill "Split a bill so that nobody feels cheated."
  rule adds_up "The shares add up to the whole bill."
  choice first_pay_more "Leftover cents go to the first people. Rounding up lost: the table would overpay."

module Bill for Bill
```

| Word | Means |
| --- | --- |
| `goal` | What this part is for, in one sentence |
| `goal Receipts in Shop` | A goal under a bigger goal |
| `rule` | Must always hold. Needs a test |
| `choice` | What was picked, and what lost |
| `keeps adds_up` | Written on code that upholds a rule or choice |
| `test adds_up: ...` | Proves it |

A rule with no test never goes quiet. `lidra run` warns every time, and `lidra test` fails.

### Where a reason can stand

At the top of a file, or right on the code it is about.

| Place | What it can have |
| --- | --- |
| The top of a file | `goal`, `rule` and `choice`, each with a name |
| `fn`, `action`, `view`, `type` | One `goal` without a name, then `rule` and `choice`. Also `keeps`, to point at the top |
| Inside a type | A `rule` with code. Lidra checks it each time a value is made |
| A type made of another, such as `type Cents: Int "Money in cents."` | `choice`, and a `rule` with code. The words in quotes are its goal |
| `const`, `var`, `state` | `choice` |
| A library’s import | `rule` |
| A tests file | None |

### Reasons on functions and variables

An AI that opens one function also sees why it is there.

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

- **No `keeps` needed.** A reason written on a function already belongs to it.
- **Same proof.** A `rule` still needs a test. A `choice` on a `const`, `var` or `state` needs none.
- **Shared reasons go at the top.** Other code can’t point `keeps` at a reason that stands on a function.
- **Errors say the goal.** An error inside a function, or in a call to an imported one, shows what that function is for.
- **See them all.** `lidra intent` lists each function, type and value with its reasons.
- **Why no rule on a variable:** a rule about a value goes in its type, such as `Percent`. Lidra then checks it wherever that type is used.
- **Why no goal on a variable:** its name says what it is for. Nothing could check a goal there.

The [Syntax](syntax.md) tab has the exact form of everything that works today.

## Names and values

```
const tea = 2.50
var total = 0
total += 1
```

| Word | Means |
| --- | --- |
| `const` | Never changes. Use it by default |
| `var` | Can change, and only inside one function |
| `_` | A value you don’t need |

A name can’t be used twice for different things, and a name nobody uses is an error.

## Functions and calls

```
fn price(tea: Decimal, count: Int = 1) -> Decimal { tea * count }

price(tea, count: 2)
```

- With two or more inputs, each value is named, in order. `tea` stands alone because it is already called `tea`.
- One input needs no name: `label(1)`.
- `= 1` gives an input a value to fall back on.
- The last line is the result. `return` is only for leaving early.
- A small function without a name is `fn(name) { name.uppercase() }`.

## Types

| Type | Holds |
| --- | --- |
| `Int` | Whole numbers |
| `Decimal` | Exact numbers with a point, 34 digits |
| `Float` | Quick, not exact |
| `Int8` to `Int64`, `UInt8` to `UInt64`, `Float32` | Smaller sizes, to save space |
| `Bool` | `true` or `false` |
| `Text` | Letters, any language, emoji too |
| `Bytes` | Raw data |
| `List<Text>` | Things in order: `["a", "b"]` |
| `Map<Text, Int>` | Look up by key: `["tea": 3]` |
| `Set<Int>` | Each thing once: `Set([1, 2])` |
| `Option<Text>` | `Some("note")`, or `None`. There is no null |

**Your own types** have parts, or kinds, or a rule.

```
type Order {
  buyer: Text
  note: Option<Text>
  payment: Payment
}

type Payment = Cash | Card(last4: Text)

type Email: Text "Where a receipt goes."
  rule has_at "An email address has an @." { value.contains("@") }
```

A type with a rule is checked when it is made. A bad one gives an error, so a wrong `Email` can’t exist.

```
match Email(typed) {
  email => "Sent to {email.value}"
  Email.has_at as problem => problem.message
}
```

**Any type** is written `T`:

```
fn largest<T: Ordered>(items: List<T>) -> Option<T> { items.sorted().last() }
```

## Reusing types

Many types share a part, such as when something was made. Write that part once, and `include` it.

```
type Dated {
  made: Date
  changed: Option<Date>
  rule in_order "Nothing changes before it is made." { (changed else made) >= made }
}

type Invoice {
  include Dated
  total: Decimal
}

fn age<T: Dated>(item: T, today: Date) -> Int { today.days_since(item.made) }

fn touch<T: Dated>(item: T, today: Date) -> T fails T { try item.copy(changed: Some(today)) }
```

- An `Invoice` has `made`, `changed` and `total`, and it keeps the rule of `Dated`.
- `age` and `touch` work on every type that includes `Dated`. Write `T: Dated + Addressed` for types that include both.
- `touch` says `fails T`, because a change can break a rule of the type. For an invoice, the error is `Invoice.in_order`.
- A type can include several parts. Two parts with a field of the same name are an error.
- `lidra check` warns when two types have three or more fields in common, so an AI doesn’t write the same thing twice. If they only look alike, write a `choice` that says why, and `type Letter keeps apart { ... }`, where `apart` is its name.

In your program’s folder, `lidra guide Dated` lists what the part offers and which types include it.

**Why not inheritance?** With inheritance, a child can replace what its parent does, so a call doesn’t show which code runs. Here nothing is replaced, and each type can be read in one place.

## Changing data

A change gives a new value. Nobody else’s copy moves.

```
var order = Order(buyer: "Ann", note: None, payment: Cash)
order.note = Some("Leave at the door")
order.copy(buyer: "Bo")
```

```
var stock = ["tea": 3]
stock["cake"] = 12
stock["tea"] = (stock["tea"] else 0) + 1
```

Writing `names.add(x)` and dropping the result is an error, so write `names = names.add(x)`.

## Pointers

A pointer does three jobs in other languages. Here each has its own form.

| Job | In Lidra |
| --- | --- |
| Hand over big data without copying it | Nothing to write. Lidra does it for you |
| Let a function change something of yours | `shared` |
| Let things point at each other, like stations on a map | `Ref`, which points into a `Pool` |

**Share something for one call.** The call says `shared` too, so you can see that `mine` will be different afterwards.

```
fn add_line(shared basket: List<Line>, line: Line) {
  basket = basket.add(line)
}

add_line(basket: shared mine, line: tea)
```

The function can’t keep it after the call. If the function fails, nothing has changed.

**Point at each other.** A `Pool` holds the things, and gives a `Ref` for each one.

```
var stations: Pool<Station> = Pool()
const north = Pool.place(item: Station(name: "North", next: []), into: shared stations)
const south = Pool.place(item: Station(name: "South", next: [north]), into: shared stations)
stations[north] = Station(name: "North", next: [south])
```

`stations[north]` gives an `Option`, because the station may have been removed. Circles never leak memory.

`stations.remove(north)` gives the pool without it, and `for station in stations { ... }` visits each one. `lidra guide stations` prints a whole program.

**The cost:** you can’t keep a pointer to anything you like, as in Go. That rules out using freed memory, and changes you can’t see from the call.

## Operators

| Write | Does |
| --- | --- |
| `+` `-` `*` `/` | Math. `/` gives a `Decimal` |
| `7.quotient(2)` `7.remainder(2)` | Whole-number division gives 3, with 1 left over |
| `2.power(3)` | Powers |
| `==` `!=` `<` `<=` `>` `>=` | Compares what is inside |
| `and` `or` `not` | Words, not signs. Mixing `and` with `or` needs parentheses |
| `+=` `-=` `*=` `/=` | Change a `var` using itself |
| `if a { b } else { c }` | Pick one of two, inside a line |
| `name else "guest"` | Use this if it is missing |
| `payment is Card` | Asks which kind it is |
| `1 to 10`, `0 until 10` | With the last number, and without it |
| `"Hello, {name}"` | Puts a value in text |
| `"""` | Text over several lines |

## Choosing: if and match

`match` must answer every case. Add a new kind of payment, and Lidra points at every place that forgot it.

```
match payment {
  Cash => "Paid in cash"
  Card(last4) => "Card ending {last4}"
}
```

| Pattern | Matches |
| --- | --- |
| `0` | That number |
| `1 to 9` | A range |
| `n if n < 0` | With a condition |
| `"add {title}"` | Text, and takes out the title |
| `Cash \| Card` | Either one |
| `[]`, `[only]`, `[first, ..rest]` | Lists |
| `_` | Anything else |

When it is built, picking a case is one jump or a few quick checks.

To check one shape only:

```
if names[1] is Some(second) { return "{first} and {second}" }
```

## Repeating

```
for name in names { total += name.characters.count }
for n in 1 to 3 { total += n }
for at, name in names { if name == "Bo" { total += at } }
while total > 100 { total -= 10 }
```

`break` leaves the loop. `continue` skips to the next turn.

**A function that calls itself** is marked, and says where it stops.

```
recursive fn worth(sum: Sum) -> Decimal
  ends "At a number, which holds no other sum."
{
  match sum {
    Number(value) => value
    Both(left, right) => worth(left) + worth(right)
  }
}
```

If the call to itself is the last step, it becomes a loop. The same holds when `recursive` functions call each other as their last step.

## Errors

Errors are given back, not thrown. A function lists its own after `fails`.

```
error BadLine(line: Text) "Cannot read \"{line}\"."

fn read_days(line: Text) -> Int fails BadLine {
  match Int(line) {
    days => days
    NotANumber => fail BadLine(line)
  }
}
```

| To | Write |
| --- | --- |
| Give an error | `fail BadLine(line)` |
| Pass it on | `const days = try read_days(line)` |
| Deal with it | `match read_days(line) { ... }`, with a branch for each error |
| Close something afterwards, whatever happens | `try with file = files.open("notes.txt") { ... }` |
| Say “this can’t happen” | `orders.last() else bug "Checkout never sends an empty list."` |

A `bug` in an app cancels the action, and the app goes on.

## Apps: programs that remember

An `app` has `state`. Only an `action` can change it, and one that fails changes nothing.

```
app Counter for Counter
  state count: Int = 0

error AtZero "It is already zero."

action more() { count += 1 }

action less() fails AtZero
  keeps not_below_zero
{
  if count == 0 { fail AtZero }
  count -= 1
}
```

| App | Started with |
| --- | --- |
| Typed commands | `terminal.run(read, show)` |
| Buttons and pages | `screen.run(Front)` |
| One that saves | Add `start:` and `save:`. If saving fails, the change is undone |

## Doing things at once

There is no `async` or `await`. A `together` block starts its lines side by side, and ends when all are done.

```
together {
  const sum = cells.sum()
  const top = cells.largest() else 0
}
```

| To | Write |
| --- | --- |
| Do one job for a whole list | `cells.map_together(fn(n) { n * n })` |
| Only 8 at a time | Add `limit: 8` |
| Give up after a while | `clock.within(limit: 5.seconds, do: ask)` |
| Hand things from one job to another | `Queue(limit: 10)`, with `put` and `finish` |
| Change a big list in pieces | `cells.change_each_together(work)` |
| Let every job change one value | `Locked(start: 0, why: "Every task counts here.")` |

`Locked` is for a value that several jobs change. `shared` lends a variable to one function, for one call.

If one job fails, the others stop. If several fail, you always get the first one in the code.

## Files, and what a program can touch

Each file starts with its goal, holds one `module` or the one `app`, and is named after it. Everything is private unless it says `export`.

```
import receipt from Receipts
import Order as OldOrder from Archive
import brand from file "Brand.ttf"
```

`main` asks for what the program may touch, and hands it on. Lidra code has no other way in.

```
fn main(terminal: Terminal, net: Network) {
  const courier = by_email(net.only("mail.example.com"))
  terminal.print(deliver(courier, order: sample))
}
```

| Access | For |
| --- | --- |
| `Terminal` | Printing and reading lines |
| `Agents` | Letting an AI app use this program |
| `Screen` | Views, buttons and pages |
| `Files` | Reading and saving. `files.inside("reports")` hands on one folder only |
| `Network` | The internet. `net.only("example.com")` hands on one address only |
| `Clock` | The time, and waiting |
| `Random` | Chance |
| `Settings` | Words after the command, and environment variables |
| `Programs` | Starting other programs |

## Memory

You never think about it.

| Question | Answer |
| --- | --- |
| Who frees memory? | Lidra, right after the last use |
| Are there pauses? | No |
| When is data copied? | Only when somebody could notice |
| Leaks from circles? | Can’t happen in Lidra’s own data |
| Out of memory, or too deep? | A clear message, not a crash |

## If you know another language

| Habit | In Lidra |
| --- | --- |
| `class` | `type` and functions, or one `app` |
| `interface` | A type with kinds, or a record of functions |
| `throw`, `catch` | `fail`, `match` |
| `null` | `Option` |
| `a ? b : c` | `if a { b } else { c }` |
| `??` | `else` |
| `x => x + 1` | `fn(x) { x + 1 }` |
| `i++` | `i += 1` |
| `async`, `await` | `together`, `map_together` |
| Regular expressions | `match` with `"add {title}"`, `split`, `after`, `before` |
| Comments | `goal`, `rule`, `choice` |

**Left out on purpose:** inheritance, global variables, macros, `goto`, pointers that can be kept anywhere, and two functions with one name.
