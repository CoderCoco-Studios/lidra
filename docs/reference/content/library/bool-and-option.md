---
title: Bool, Option and comparison
summary: The Bool type and its three operators, Option with Some, None and else, and the rules of ==, <, Equal and Ordered for every type.
---

This page covers the two smallest types of the library and the rules that every type shares. `Bool` is yes or no. `Option<T>` is a value that may not be there, and takes the place of null. Comparison says which values `==` and `<` work on, and what "equal" and "less" mean for each.

`Bool` and `Option` are basic names: a program cannot declare a type with either name, and neither needs an import.

A line that starts with `test` on this page states a fact that `lidra test` proved. [Standard library overview](index.md#how-to-read-these-pages) explains the two forms of example.

## Summary

| Name | Kind | Meaning |
| --- | --- | --- |
| [`Bool`](#bool) | Type | `true` or `false` |
| [`and`, `or`, `not`](#and-or-and-not) | Operators | Both, either, the opposite |
| [`Option<T>`](#option) | Type | `Some(value)` or `None` |
| [`Some`](#some-and-none), [`None`](#some-and-none) | Cases | A value that is there; nothing |
| [`else`](#else) | Operator | The value inside, or something else for `None` |
| [`is`](#is) | Operator | Whether a value fits a pattern |
| [`==`, `!=`](#equality) | Operators | Same contents, all the way down |
| [`<`, `<=`, `>`, `>=`](#order) | Operators | Order of numbers, texts, times, and named types made from them |
| [`Data`, `Equal`, `Ordered`](#equal-and-ordered) | Promises | What a function may ask of a type it works for |
| [`least`, `most`](numbers.md#least-and-most) | Functions | The smaller or larger of two ordered values |

`Bool` and `Option` have no functions of their own. Everything they do is done by the operators here and by `if` and `match`.

## Bool

```lidra
type Bool
```

A `Bool` is `true` or `false`. Comparisons give one, and `if`, `while`, `and`, `or` and `not` take one.

Only a `Bool` is a condition. A number, a text, a list or an `Option` is never taken for true or false, so the code says what it asks: `count > 0`, `not names.is_empty()`, `found is Some(_)` (`EXPR-015`).

```console
$ lidra check wrong_truthy.lid
wrong_truthy.lid:7:6: if needs a Bool, but got an Int
    if names.count { terminal.print("Some names.") }
       ^
  goal WrongTruthy: Show a mistake that the checker refuses.
```

A `Bool` cannot go in the braces of a text, because "true" is rarely the word a reader should see. Choose the words with `if`:

```lidra
const shown = if ready { "yes" } else { "no" }
terminal.print("Ready: {shown}")
```

Two `Bool` values compare with `==` and `!=`. A `Bool` has no order: `true < false` is refused.

### and, or and not

| Written | Gives `true` when |
| --- | --- |
| `a and b` | Both are true |
| `a or b` | At least one is true |
| `not a` | `a` is false |

`and` and `or` work out their right side only when it is needed: when the left side of `and` is false, or the left side of `or` is true, the right side is not run (`EXPR-014`). So a test on the left can make the right side safe. The checker follows this. In the program below, `stock.sum() / count` needs no `try`, because it runs only when `count > 0`.

```lidra
goal Logic "Show that and and or stop as soon as the answer is known."

module Logic for Logic

fn main(terminal: Terminal) {
  const stock: List<Int> = []
  const count = stock.count
  if count > 0 and stock.sum() / count > 10 {
    terminal.print("Well stocked.")
  } else {
    terminal.print("Nothing in stock.")
  }
  const ready = count == 0 or stock.all(fn(n) { n > 0 })
  const shown = if ready { "yes" } else { "no" }
  terminal.print("Ready: {shown}")
}
```

```console
$ lidra run logic.lid
Nothing in stock.
Ready: yes
```

`not` binds more loosely than a comparison and more tightly than `and` and `or`. So `not a == b` means `not (a == b)`, and `not a and b` means `(not a) and b`.

`and` and `or` at one level need parentheses, because readers disagree about which goes first (`EXPR-013`):

```console
$ lidra check wrong_mixed.lid
wrong_mixed.lid:8:14: and and or do not mix. Put parentheses around one of them
    if a and b or a { terminal.print("Yes.") }
               ^
  goal WrongMixed: Show a mistake that the checker refuses.
```

The signs of other languages are refused with Lidra's word: `Lidra writes && as and`, and likewise for `||` and `!`.

```lidra
test true and not false
test false or true
test not (true and false)
test (1 < 2) == true
test true != false
test not 1 == 2
```

## Option

```lidra
export type Option<T> = None | Some(value: T)
```

An `Option<T>` is either `Some(value)`, holding a `T`, or `None`. Lidra has no null. A value of type `Text` is always a text, and a value that may be missing has the type `Option<Text>`, which the code must open before it can use what is inside.

`Option` is a choice type with two cases, declared in the library as shown above. Everything that works on a choice type works on it: `match`, `is`, and `==`.

:::why
A null that any value may be is a mistake waiting at every use. With `Option`, the type says where a value may be missing, and the checker refuses every use that has not dealt with it.
:::

### Where options come from

| Expression | Gives |
| --- | --- |
| `list[2]`, `list.first()`, `list.last()` | `Option<T>`: `None` when the list has no such position |
| `map[key]` | `Option<V>`: `None` when the map has no such key |
| `list.find(...)`, `list.place_of(item)` | `None` when nothing fits |
| `list.largest()`, `list.smallest()` | `None` for an empty list |
| `text.after(part)`, `text.before(part)` | `None` when the text does not hold the part |
| `terminal.ask(...)`, `settings.variable(name)` | `None` when there is no answer or no such variable |
| A field declared `Option<T>` | Whatever the record was made with |
| A null, `undefined` or `nil` from a library in another language | `None` (`TYPE-047`) |

### Some and None

`Some(value)` makes an option that holds the value, and `None` one that holds nothing. A plain value is not an option by itself: where an `Option<Int>` is expected, write `Some(5)`.

```console
$ lidra check wrong_plain.lid
wrong_plain.lid:6:30: found holds an Option<Int>, but this gives an Int
    const found: Option<Int> = 5
                               ^
  try: Some(5)
  goal WrongPlain: Show a mistake that the checker refuses.
```

`None` alone does not say what it is an option of. Where its place does not say either, put the type on the name (`EXPR-005`):

```console
$ lidra check wrong_none.lid
wrong_none.lid:6:17: nothing here says what None is an Option of. Give the name a type, such as const found: Option<Text> = None
    const found = None
                  ^
  goal WrongNone: Show a mistake that the checker refuses.
```

An option can hold an option. `Some(None)` and `None` are then different values: the first says that there was an answer and the answer was nothing.

### Using what is inside

An option cannot be used as the value it may hold:

```console
$ lidra check wrong_missing.lid
wrong_missing.lid:8:20: * needs numbers, but got an Option<Decimal>
    terminal.print("{price * 2}")
                     ^
  goal WrongMissing: Show a mistake that the checker refuses.
```

There are three ways to open one. Each makes the code say what happens for `None`.

| Way | Use it when |
| --- | --- |
| [`else`](#else) | There is a value to use instead, or the function should leave |
| [`if ... is Some(name)`](#is) | Something happens only when the value is there |
| `match` | Both cases need their own code |

```lidra
goal Lookup "Show the ways to use a value that may not be there."

module Lookup for Lookup

error NoPrice(item: Text) "There is no price for {item}."

fn price_of(prices: Map<Text, Decimal>, item: Text) -> Decimal fails NoPrice {
  prices[item] else fail NoPrice(item)
}
test price_of(prices: ["tea": 2.5], item: "tea") == 2.5
test price_of(prices: ["tea": 2.5], item: "jam") fails NoPrice("jam")

fn label(prices: Map<Text, Decimal>, item: Text) -> Text {
  match prices[item] {
    Some(price) => "{item}: {price.to_text(places: 2)}"
    None => "{item}: not sold"
  }
}

fn main(terminal: Terminal) {
  const prices = ["tea": 2.5, "milk": 1.2]
  const tea = prices["tea"] else 0
  const jam = prices["jam"] else 0
  terminal.print("tea {tea}, jam {jam}")
  if prices["milk"] is Some(milk) and milk < 2 {
    terminal.print("Milk is cheap: {milk}")
  }
  terminal.print(label(prices, item: "tea"))
  terminal.print(label(prices, item: "jam"))
  const first = prices["jam"] else prices["milk"] else 0
  terminal.print("The first one sold costs {first}")
}
```

```console
$ lidra run lookup.lid
tea 2.5, jam 0
Milk is cheap: 1.2
tea: 2.50
jam: not sold
The first one sold costs 1.2
```

A `match` on an option must have a branch for both cases, or a `_` branch. Leaving one out is refused: `this match has no branch for None`.

### else

`option else other` gives the value inside when the option is `Some(value)`, and otherwise works out the right side (`EXPR-030`, `EXPR-031`).

- The left side must be an `Option<T>`.
- The right side is a `T`, or one of `fail`, `bug`, `return`, `break` and `continue`, which leave instead of giving a value (`EXPR-032`).
- The right side is not run when the left side is `Some`.
- Several `else` group from the right, so `a else b else c` tries `a`, then `b`, then uses `c`. Here `a` and `b` are options and `c` is a plain value (`EXPR-033`).
- `else` binds most loosely of all operators. Put parentheses around it inside a larger expression: `(counts[word] else 0) + 1`.

| Written | For `None` |
| --- | --- |
| `prices[item] else 0` | Uses 0 |
| `prices[item] else fail NoPrice(item)` | The function fails with the error |
| `items.first() else return None` | The function returns |
| `stack.last() else bug "The stack is never empty here."` | The program stops: this is a mistake in the code |
| `line.after("=") else continue` | The loop goes on to its next turn |

The forms that leave, each in a function:

```lidra
fn first_word(text: Text) -> Option<Text> {
  const first = text.words().first() else return None
  Some(first.uppercase())
}
test first_word("tea time") == Some("TEA")
test first_word("") == None

fn top(stack: List<Int>) -> Int {
  stack.last() else bug "The stack is never empty here."
}
test top([1, 2]) == 2

fn values(lines: List<Text>) -> List<Text> {
  var found: List<Text> = []
  for line in lines {
    const value = line.after("=") else continue
    found = found.add(value)
  }
  found
}
test values(["a=1", "nothing", "b=2"]) == ["1", "2"]
```

Calling `top([])` runs the `bug`, which reports its words with the line and the goal, and ends the program:

```console
$ lidra run leaving.lid
TEA
1 2
leaving.lid:19:21: The stack is never empty here.
  goal Leaving: Show what else can do when there is nothing.
```

```lidra
test ([1, 2, 3][3] else 0) == 0
test ([1, 2, 3][0] else 0) == 1
test ([1, 2, 3][7] else [1, 2, 3][1] else 0) == 2
```

`else` on a value that is always there is refused, so that a needless one does not hide what a type says:

```console
$ lidra check wrong_else.lid
wrong_else.lid:7:20: else gives what to use for None, but count is an Int, which is always there
    terminal.print("{count else 0}")
                     ^
  goal WrongElse: Show a mistake that the checker refuses.
```

This `else` is an operator on an option. The `else` of an `if` is a different thing and is always followed by `{` or `if`.

### is

`value is pattern` gives `true` when the value fits the pattern (`EXPR-040`). For an option the patterns are `Some(name)`, which also gives the value inside a name, `Some(_)`, and `None`.

A name that the pattern makes can be used after an `and` in the same condition and in the block of the `if` or `while`. It cannot be used where the pattern may not have fitted, so a pattern that makes a name is refused under `not`, beside `or`, and outside a condition (`EXPR-041`, `EXPR-042`):

```console
$ lidra check wrong_name.lid
wrong_name.lid:7:11: found is Some(n) may not fit, so n could not be used here. Use it in the condition of an if or while, joined by and
    if not (found is Some(n)) { terminal.print("Nothing.") }
            ^
  goal WrongName: Show a mistake that the checker refuses.
```

To ask only whether a value is there, use a pattern that makes no name: `found is None`, `found is Some(_)`, or `found != None`.

```lidra
test Some(5) is Some(_)
test not (Some(5) is None)
```

[Patterns](../reference/patterns.md) lists every pattern.

### Comparing options

Two options of the same type compare with `==` and `!=` when what they hold does: both `None`, or both `Some` with equal values. An option has no order, so `<` is refused.

```lidra
test Some(1) == Some(1)
test Some(1) != Some(2)
test Some(1) != None
test [1, 2, 3][0] == Some(1)
test [1, 2, 3][3] == None
test ["tea": 5]["jam"] == None
```

### What Option does not have

`Option` has no functions: no `unwrap`, `map`, `or_else`, `is_some` or `get`. Each would be a second way to say what `else`, `is` and `match` already say, and `unwrap` would bring back the null mistake. To change the value inside, open the option and make a new one:

```lidra
fn doubled(found: Option<Int>) -> Option<Int> {
  if found is Some(n) { Some(n * 2) } else { None }
}
test doubled(Some(4)) == Some(8)
test doubled(None) == None
```

## Equality

`a == b` gives `true` when both sides have the same contents, all the way down. `a != b` is the opposite (`EXPR-050`). There is no second kind of equality: Lidra's data is values, so two values with the same contents cannot be told apart, and no comparison asks whether they are "the same object".

Both sides must have the same type. Number types are the exception, and compare after [widening](numbers.md#mixing-types).

| Type | Equal when |
| --- | --- |
| `Bool`, whole numbers, `Decimal` | The same value. `2.50 == 2.5` and `1 == 1.0` |
| `Text` | The same code points. Text is not normalized: see [Text](text.md#comparing-and-ordering) |
| `Bytes` | The same bytes |
| `Option<T>` | Both `None`, or both `Some` with equal values |
| `List<T>` | The same count and equal items at each position. Order matters |
| `Map<K, V>` | The same keys, each with an equal value. Order does not matter |
| `Set<T>` | The same items. Order does not matter |
| Record | Every field equal |
| Choice type | The same case, with equal fields |
| Named type | The values inside are equal. Two different named types never compare |

```lidra
test 1 == 1.0
test "tea" == "tea"
test [1, 2] == [1, 2]
test [1, 2] != [2, 1]
test ["a": 1, "b": 2] == ["b": 2, "a": 1]
test Set([1, 2]) == Set([2, 1])
test Point(x: 1, y: 2) == Point(x: 1, y: 2)
test Point(x: 1, y: 2) != Point(x: 2, y: 1)
test Small == Small
test Small != Large
test Circle(radius: 1) != Square(side: 1)
test Circle(radius: 1.0) == Circle(radius: 1)
test Level(1) < Level(2)
test Level(2) == Level(2)
```

The types used above are declared as:

```lidra
type Point {
  x: Int
  y: Int
}

type Size = Small | Large
type Level: Int
type Shape = Circle(radius: Decimal) | Square(side: Decimal)
```

Three kinds of value have no `==` (`EXPR-051`):

| Value | Message | Instead |
| --- | --- | --- |
| Two different types | `== compares two of the same type, but this one compares a Text with an Int` | Convert one |
| A `Float`, or anything that holds one | `== cannot compare a Float, because two sums that should be equal rarely are. Use near` | [`near`](numbers.md#functions-of-float) |
| A function, an access such as `Files`, a queue, or anything else that is not data | `== cannot compare a function, because it is not data` | Compare the data that led to it |

## Order

`<`, `<=`, `>` and `>=` put two values in order. They work on (`EXPR-052`, `TIME-002`):

| Type | Order |
| --- | --- |
| Number types | By value. Different number types compare after widening. A `Float` compares only with a `Float` |
| `Text` | By Unicode code points: see [Text](text.md#comparing-and-ordering) |
| `Date`, `TimeOfDay`, `LocalTime`, `Time`, `Duration` | The earlier or shorter is less: see [Time and dates](time.md) |
| A named type made from a number or a text, such as `type Level: Int` | By the value inside. Both sides must be the same named type |

Nothing else has an order. A record, a choice type, a list, a `Bool` and an `Option` are refused:

```console
$ lidra check wrong_order.lid
wrong_order.lid:11:6: < puts numbers or texts in order, but got a Point
    if Point(x: 1, y: 2) < Point(x: 1, y: 3) { terminal.print("Less.") }
       ^
  goal WrongOrder: Show a mistake that the checker refuses.
```

To order records, say by what: `points.sorted_by(fn(point) { point.x })`, or several keys with `sorted_by_each`. See [Sorting](sorting.md).

Comparisons do not chain (`EXPR-012`):

```console
$ lidra check wrong_chain.lid
wrong_chain.lid:7:12: comparisons do not chain
    if 1 < n < 5 { terminal.print("Between.") }
             ^
  try: 1 < n and n < 5
  goal WrongChain: Show a mistake that the checker refuses.
```

```lidra
test 2 < 2.5
test "apple" < "apples"
test "Zebra" < "apple"
test Date(year: 2027, month: 1, day: 5) < Date(year: 2027, month: 2, day: 1)
test 90.seconds > 1.minutes
test least(a: 3, b: 5) == 3
test most(a: "pear", b: "apple") == "pear"
```

:::why
A program cannot give its own type a `<` or an `==`. A comparison written by hand can contradict itself, and a sort or a map built on it then gives nonsense. A key says the same thing and cannot go wrong.
:::

## Equal and Ordered

A function that works for many types names what it needs of them. There are three such promises, each including the one before (`DATA-035`). A program cannot add its own.

| Promise | Means | Kept by |
| --- | --- | --- |
| `Data` | Nothing but values inside | Basic types, and records, choice types and collections of data. Not functions, views, access, queues, locked values, things that must be closed, or handles to another language's values |
| `Equal` | `==` works | Data with no `Float` inside |
| `Ordered` | `<` works, and puts any two values in order | Whole numbers, `Decimal`, `Text`, the time types listed under [Order](#order), and named types made from them |

`Float` has `<` but is not `Ordered`, because `NaN` is neither less than nor greater than any number, so not every two `Float` values have an order.

The library asks these promises in its own signatures:

| Signature | Asks |
| --- | --- |
| `type Map<K: Equal, V>`, `type Set<T: Equal>` | A key or an item that `==` works on |
| `fn List<T>.without_repeats<T: Equal>()` | Items that `==` works on |
| `fn List<T>.sorted<T: Ordered>()`, `largest`, `smallest` | Items with an order |
| `fn least<T: Ordered>(a: T, b: T)`, `most` | Two values with an order |
| `fn List<T>.sorted_by<K: Ordered, E>(key: fn(T) -> K fails E, ...)` | A key with an order |
| `type Queue<T: Data>`, `type Locked<T: Data>` | Data |

Your own functions ask the same way:

```lidra
goal Promises "Show a function that asks a promise of its type."

module Promises for Promises

fn count_of<T: Equal>(items: List<T>, wanted: T) -> Int {
  var count = 0
  for item in items {
    if item == wanted { count += 1 }
  }
  count
}
test count_of(items: [1, 2, 1], wanted: 1) == 2
test count_of(items: ["a", "b"], wanted: "c") == 0

fn top<T: Ordered>(items: List<T>) -> Option<T> {
  var best = items.first() else return None
  for item in items {
    if item > best { best = item }
  }
  Some(best)
}
test top([3, 9, 4]) == Some(9)
test top(["pear", "apple"]) == Some("pear")

fn main(terminal: Terminal) {
  terminal.print("{count_of(items: [1, 2, 1], wanted: 1)}")
  terminal.print(top(["pear", "apple"]) else "nothing")
}
```

```console
$ lidra run promises.lid
2
pear
```

Using `==` on a `T` that promises nothing is refused, with the promise to add (`DATA-033`):

```console
$ lidra check wrong_unpromised.lid
wrong_unpromised.lid:7:8: == needs to know that every T can be compared
      if item == wanted { return true }
         ^
  try: <T: Equal>
  goal WrongUnpromised: Show a mistake that the checker refuses.
```

And a call that gives a type which does not keep the promise is refused, with the reason (`DATA-034`):

```console
$ lidra check wrong_promise.lid
wrong_promise.lid:19:6: top needs a type that < works on, and a Point is a record
    if top([Point(x: 1, y: 2)]) is Some(point) { terminal.print("{point.x}") }
       ^
  goal WrongPromise: Show a mistake that the checker refuses.
```

[Types](../reference/types.md) defines the promises in full.

## See also

- [Standard library overview](index.md)
- [Numbers](numbers.md), for `near`, `least` and `most`
- [Sorting](sorting.md), for ordering records by a key
- [Choosing: if and match](../guide/choosing.md)
- [Patterns](../reference/patterns.md)
- [Expressions](../reference/expressions.md), for operator precedence
