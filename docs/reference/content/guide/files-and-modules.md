---
title: Files, modules and imports
summary: How a Lidra program is split into files, what a file shows to other files with export, and how import brings names in.
---

A Lidra program is one file that holds `main`, plus every file it imports, directly or through others. All of them sit in one folder. Each file holds exactly one *module*, or the program's one [app](apps.md), and is named after it.

This page shows how to split a program into files, how one file uses what another declares, and how goals join up across files. The design aim is that the first lines of any file say what it is for and what it uses.

## The shape of a file

Every file has the same four parts, in this order:

1. One or more goals, each with its rules and choices.
2. The `module` line, or the `app` line with its states.
3. The imports.
4. Everything else, in any order: types, errors, constants, functions, actions, views and tests.

```lidra
goal Tea "Tell people what their tea costs."

module Tea for Tea

const vat = 0.2
const prices = ["green": 2.50, "black": 2.00]
const dearest = dear()

fn dear() -> Decimal {
  var most: Decimal = 0
  for _, cost in prices {
    if cost > most { most = cost }
  }
  most
}

export fn price(tea: Text) -> Option<Decimal> {
  const before = prices[tea] else return None
  Some(before * (1 + vat))
}
test price("green") == Some(3)
test price("mint") == None
test dearest == 2.5
```

`module Tea for Tea` names the module and, after `for`, the [goal](intent.md) it serves. Declarations after the imports can come in any order: `dearest` above uses `dear` before `dear` is written, and a function can call one that stands further down.

A file that does not start with a goal is refused with `a file starts with a goal`.

### The file is named after its module

The module's name in lower case, with an underscore before each inner capital, is the file's name: `Tea` lives in `tea.lid` and `WordCount` in `word_count.lid`. The checker tells you the right name:

```text
tea.lid:3:8: this file holds TeaPrices, so its name should be tea_prices.lid
  module TeaPrices for Tea
         ^
  goal Tea: Price tea.
```

:::why
An import names a module, not a path. Because the file name follows from the module name, the tool and the reader both know where `import total from Orders` leads without any configuration.
:::

## A program in three files

The examples in this section are a small shop: `orders.lid` knows what an order costs, `receipts.lid` writes a receipt, and `shop.lid` holds `main`.

```lidra
goal Orders in Shop "Know what each order costs."
  rule never_negative "An order never costs less than nothing."

module Orders for Orders

export type Order {
  buyer: Text
  lines: List<Line>
  payment: Payment
}

export type Line {
  name: Text
  price: Decimal
}

export type Payment = Cash | Card(last4: Text)

export const vat = 0.2

const smallest = 0

export fn total(order: Order) -> Decimal
  keeps never_negative, Shop.every_sale
{
  var sum: Decimal = 0
  for line in order.lines { sum += line.price }
  if sum < smallest { smallest } else { with_vat(sum) }
}
test never_negative: total(Order(
  buyer: "Ann",
  lines: [Line(name: "Refund", price: -5)],
  payment: Cash,
)) == 0
test Shop.every_sale: total(Order(
  buyer: "Bo",
  lines: [Line(name: "Tea", price: 10)],
  payment: Cash,
)) == 12

fn with_vat(sum: Decimal) -> Decimal { sum * (1 + vat) }
```

```lidra
goal Receipts in Shop "Every customer can prove what they paid."
  rule adds_up "A receipt always shows the total that was charged."

module Receipts for Receipts

import Order, Payment, total as order_total from Orders

export fn receipt(order: Order) -> Text
  keeps adds_up
{
  const paid = match order.payment {
    Cash => "cash"
    Card(last4) => "card ending {last4}"
  }
  "{order.buyer} paid {order_total(order)} by {paid}."
}
test adds_up {
  const order = Order(buyer: "Ann", lines: [], payment: Card("4242"))
  receipt(order) == "Ann paid 0 by card ending 4242."
}
```

```lidra
goal Shop "Sell tea, and give every customer a receipt."
  rule every_sale "Every sale is charged with tax."

module Shop for Shop

import Order, Line, Payment, vat from Orders
import receipt from Receipts

fn main(terminal: Terminal) {
  const tea = Line(name: "Tea", price: 2.50)
  const order = Order(buyer: "Ann", lines: [tea, tea], payment: Card("4242"))
  terminal.print(receipt(order))
  terminal.print("Tax is {vat * 100} percent.")
}
```

```console
$ lidra run shop.lid
Ann paid 6 by card ending 4242.
Tax is 20 percent.
```

You give the tool the file that holds `main`. It finds `Orders` in `orders.lid` and `Receipts` in `receipts.lid` beside it, checks all three, and runs the tests of all three. You can also check one module alone: `lidra check orders.lid` checks that file and what it imports.

## Export: what a file shows

A function, view, type, error or `const` is private to its file unless `export` stands before it. In `orders.lid`, `total` is exported, and its helper `with_vat` and the constant `smallest` are not.

Importing a private name fails, and the message says what to do:

```text
a.lid:5:8: B keeps secret to itself. Put export before it there
  import secret from B
         ^
  goal A: A.
```

Some things are never exported:

| Declaration | Why it stays in its file |
| --- | --- |
| `action` | It belongs to its app: `an action belongs to its app, so it is not exported` |
| `test` | `a test is not something another file can use, so it is not exported` |
| Anything in the file that holds the app | Nothing is imported from an app |

:::why
Private is the default so that forgetting a word shows too little, not too much. The alternatives, a capital letter that means public or a `private` keyword, both make the mistake silent in the dangerous direction.
:::

## Import: what a file uses

An import lists every name it brings in, and says which module each comes from:

```lidra
import Order, Payment, total as order_total from Orders
```

There is no way to import a whole module, and no way to reach into one with a dotted path such as `Orders.total`. The imports of a file are therefore a complete list of what it uses from elsewhere.

The rules:

- **Imports come straight after the `module` or `app` line**, before any other declaration. Anywhere else gives `imports come straight after the module or app line`.
- **The other file must export the name.**
- **Every imported name is used.** An unused one gives `nothing in this file uses secret`.
- **The module's file must be in the same folder.** If it is not there: `there is no file nowhere.lid beside this one`.

### Renaming with `as`

`total as order_total` brings in `total` under another name. In that file it is then known by the new name only. You need `as` when two imports, or an import and one of the file's own declarations, would share a name:

```text
a.lid:6:8: total is already imported on line 5
  import total from C
         ^
  try: import total as another_name from C
  goal A: A.
```

### Importing a type brings its fields and cases

When you import a record type, you can read and write its fields. When you import a choice type (a sum type or tagged union elsewhere), its cases come with it: `receipts.lid` imports `Payment` and then uses `Cash` and `Card` without listing them. Cases cannot be imported on their own.

A type that you only pass along does not need importing. A type whose cases you name does. `receipts.lid` first forgot `Payment`:

```text
receipts.lid:12:5: this is a case of Payment, which this file does not import
      Cash => "cash"
      ^
  try: import Payment from Orders
  rule adds_up: A receipt always shows the total that was charged.
  goal Receipts: Every customer can prove what they paid.
```

### No circles

Files cannot import each other in a circle, directly or through other files. The checker names the files of the circle:

```text
a.lid:5:1: files cannot import each other in a circle: A, B, A
  import b from B
  ^
  goal A: A.
```

When two modules need each other, move what both use into a third module that both import.

### What needs no import

The standard library is always there: `Text`, `List`, `Option`, `Date`, `Json`, the accesses such as `Files`, and errors such as `NoSuchFile` are used without an import. A file may declare or import its own thing with the name of a standard library function or type, and in that file the name then means the file's own.

## Constants of a file

A `const` can stand outside a function. It holds only data, and it is worked out while the program is built, not when it starts. Its value can come from a call, as `dearest` does in `tea.lid`.

So that a build cannot hang, a constant that needs more than ten million loop turns and calls together is an error:

```text
a.lid:5:7: big cannot be worked out: it takes more than ten million turns and calls
  const big = slow()
        ^
  goal A: A.
```

There is no `var` outside a function, which means that Lidra has no global mutable state:

```text
a.lid:5:1: a var lives inside one function. Outside, use const, or a state in an app
  var count = 0
  ^
  goal A: A.
```

## One name, one meaning

Inside a file a name means one thing. A parameter, a `const` or `var` in a function, or a name made by a pattern or loop cannot repeat a name that is already usable at that place, including a function or constant of the file and an imported name. Lidra has no shadowing.

```lidra
  for _, price in prices {
    if price > most { most = price }
  }
```

```text
tea.lid:11:10: price is already a function on line 17, and one name means one thing
    for _, price in prices {
           ^
  goal Tea: Tell people what their tea costs.
```

:::why
A function's name alone is a value in Lidra, so an inner name that hid an outer one would change what a line means without changing how it looks. [Names and values](values.md) covers names in full.
:::

## Goals across files

Each file's goals say why it exists. `goal Orders in Shop` puts the goal `Orders` under the goal `Shop`, which here stands in another file. The goals of a program form one tree, and `lidra intent` prints it across files:

```console
$ lidra intent shop.lid
goal Shop: Sell tea, and give every customer a receipt.
  rule every_sale: Every sale is charged with tax.
    kept by fn total
    proved by the test on line 35 of orders.lid
  goal Orders: Know what each order costs.
    rule never_negative: An order never costs less than nothing.
      kept by fn total
      proved by the test on line 30
  goal Receipts: Every customer can prove what they paid.
    rule adds_up: A receipt always shows the total that was charged.
      kept by fn receipt
      proved by the test on line 17
```

The rules:

- **A goal has one name across the program.** A second goal of the same name gives `there is already a goal called A in a.lid`.
- **The goal after `in` must exist** in a file of the folder: `there is no goal called Nowhere in this folder`.
- **`keeps` and `test` name a rule or choice of the file's own goals**, by its bare name, or one of a goal above them, as `Shop.every_sale`. `total` in `orders.lid` does both. A goal that is not above the file's own is refused: `B is not a goal above this file's own, so its rules are not kept here`.
- **A file can hold more than one goal.** Each must be the goal that the `module` or `app` line is `for`, or have another goal under it. Any other goal gives `no code uses goal Kindness`.

An imported function brings its reasons along. When a call to it is wrong, the message shows the goal of that function and the rules it keeps, so the caller learns what it is about to break.

## The app's file

A program has at most one app. Its file starts with `app Name for Goal` in place of the module line, its `state` lines follow, and then its imports:

```lidra
goal Shop "Sell tea and cake from the terminal."

app Shop for Shop
  state basket: List<Line> = []

import Line, BasketFull, with_line, total from Baskets

error NotUnderstood "Type: tea or cake."

action add_line(line: Line) fails BasketFull {
  basket = try with_line(basket, line)
}
```

The app's file imports from modules. No file imports from the app:

```text
counter.lid:6:1: Limits is an app, and nothing is imported from an app
  import limit from Limits
  ^
  goal Counter: Count.
```

So dependencies point one way, from the app down to modules. As an app grows, each part moves into a module that holds a type for the part's data and functions from the old value to the new, and the app keeps thin actions that call them.

## Packing a file into the program

`import name from file "..."` packs a file that sits beside the code, such as a picture or a font, into the built program. The name is a value of type `PackedFile`, with a `name` and its `bytes`:

```lidra
goal Letter "Say how large the shop's logo is."

module Letter for Letter

import logo from file "logo.svg"

fn main(terminal: Terminal) {
  terminal.print("{logo.name}: {logo.bytes.count} bytes")
}
```

```console
$ lidra run letter.lid
logo.svg: 108 bytes
```

The file must exist when the program is checked, and its ending must be one of `png`, `jpg`, `jpeg`, `gif`, `webp`, `svg`, `ttf`, `otf`, `woff2`, `mp4`, `webm`, `mp3`, `wav`, `ogg`, `vtt`, `wgsl`, `lottie` and `riv`. Packed files are mostly used by views: [Looks](../screens/looks.md) and [Video and sound](../screens/media.md) show how.

## Other things an import can name

Three more forms of `import` are covered in their own chapters:

| Form | Brings in | Chapter |
| --- | --- | --- |
| `import slugify from js "slugify" for Addresses` | A library in JavaScript, Python, Java, Rust, Go or C | [Using libraries from other languages](../interop/overview.md) |
| `import shade from lidra "ann/colors" for Paint` | A package written in Lidra | [Packages written in Lidra](../packages/lidra-packages.md) |
| `import view Map(...) from file "map.js" for Trips` | A view drawn by JavaScript | [Views drawn by JavaScript](../screens/javascript-views.md) |

These imports name a goal after `for` and can carry indented lines, such as `access none`, that say what the library may reach.

## Files that sit beside a program

A folder of Lidra code can hold a few other kinds of file. None of them is a module.

| File | Holds |
| --- | --- |
| `tea.tests.lid` | Long tests and mocks for `tea.lid`. See [Tests files and long tests](../testing/tests-files.md) |
| `typings/*.types.lid` | What an imported library takes and gives. See [Typings files](../interop/typings.md) |
| The project file | The packages the program uses and what `lidra build` makes. See [The project file](../packages/project-file.md) |

## What is left out

Lidra has no macros, no decorators, no code that inspects code, and no code that is compiled on one system and not on another. Each of these lets a line mean something that reading it cannot show. A program that must behave differently by system asks `settings.system` while it runs.

## See also

- [Source files](../reference/source-files.md) in the language reference, for the exact grammar of a file
- [Names and scopes](../reference/names-and-scopes.md), for every rule about names
- [Intent: goals, rules and choices](intent.md), for what `goal`, `keeps` and `test name:` mean
- [Apps: state and actions](apps.md), for the app's file
- [Layout and naming conventions](style.md), for how a file is laid out and ordered
- [Doing things at once](at-once.md), the next page of the guide
