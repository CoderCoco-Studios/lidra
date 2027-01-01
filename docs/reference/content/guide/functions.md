---
title: Functions and calls
summary: How to declare and call functions, why arguments carry names, how results and early returns work, and how functions are used as values.
---

Most Lidra code is plain functions. A function takes values, gives back at most one value, and can reach nothing that it was not given. There are no methods to write and no classes: behavior lives in functions, and data lives in [types](types.md).

This page covers declaring and calling functions, the rule that arguments are named, results and `return`, functions as values, functions that work for many types, and `shared` parameters.

## Declaring and calling

```lidra
module Tea "Tell people what their tea costs."

fn price(tea: Decimal, count: Int = 1) -> Decimal { tea * count }

fn label(cents: Int) -> Text { "{cents} cents" }

fn main(terminal: system.Terminal) {
  const tea = 2.50
  terminal.print("{price(tea, count: 2)}")
  terminal.print("{price(tea: 3.00, count: 2)}")
  terminal.print("{price(tea)}")
  terminal.print(label(250))
  const same = 0.1 + 0.2 == 0.3
  terminal.print(if same { "exact" } else { "not exact" })
}
```

```console
$ lidra run tea.lid
5
6
2.5
250 cents
exact
```

A declaration is `fn`, a name, the parameters in parentheses with their types, `->` and the result type, and a body in braces. A function that gives nothing back has no `->`.

A function can be used above its declaration, so the order of functions in a file is yours to choose. Two functions cannot share a name, even with different parameters: `there is already a function called price`. There is no overloading, so a name identifies exactly one function.

## Arguments carry names

When a function has two or more parameters that must be given, a call names each value, in the declared order:

```lidra
price(tea: 3.00, count: 2)
```

Leaving the names out is a problem, and the message shows the call as it should be written:

```text
tea.lid:5:48: price takes 2 values, so each needs its name
  fn main(terminal: Terminal) { terminal.print("{price(2.50, 2)}") }
                                                 ^
  try: price(tea: 2.50, count: 2)
```

Two short forms keep calls from becoming noisy:

| Situation | Short form |
| --- | --- |
| The value is a name spelled like its parameter | Write the name alone: `price(tea, count: 2)` |
| Exactly one parameter must be given | No name is needed: `label(250)` |

`lidra check` rewrites `price(tea: tea, count: 2)` to the short form for you.

The same rule applies wherever values are given by name: calling an action, and making a record, a case, an error or a view.

Names do not make the order free. Values stand in the declared order:

```text
tea.lid:5:64: tea comes before count in price
  fn main(terminal: Terminal) { terminal.print("{price(count: 2, tea: 2.50)}") }
                                                                 ^
```

A name that the function does not have, and a missing value, are each reported plainly: `price has no value called cups` and `price needs a value for count`.

:::why
A call that names its values says what each one is, so a reader, or an agent, does not have to open the function to learn that the second number is a count. One rule covers function calls and records alike, and two values of the same type can never be swapped silently.
:::

## Default values

A parameter can declare a value to use when the call gives none:

```lidra
fn price(tea: Decimal, count: Int = 1) -> Decimal { tea * count }
```

`price(tea)` then uses `count` 1. Three rules apply:

- A parameter with a default always takes its name in a call, even when the other short forms would apply: `count can be left out, so it needs its name`.
- Parameters with defaults come after those without: `count has a value to use when none is given, so it comes after tea`.
- The default must be known while the program is built. It cannot depend on another parameter.

## Results

The value of the last expression in the body is the result. There is no `return` at the end of a function:

```lidra
fn price(tea: Decimal, count: Int = 1) -> Decimal { tea * count }
```

Because `if` and `match` are expressions, a body that ends in one of them gives the value of the branch that ran. [Choosing](choosing.md) shows this.

The checker holds the body to the declared result in both directions:

```text
tea.lid:3:37: price should give a Decimal, but its last line gives a Text
  fn price(tea: Decimal) -> Decimal { "{tea}" }
                                      ^
```

```text
tea.lid:3:16: nothing gives an Int, but does not say so
  fn nothing() { 3 }
                 ^
```

A body cannot be empty. `fn nothing() {}` is reported as `nothing does nothing`.

A function gives back one value. To give back several, declare a [record](types.md#records) with a field for each. Lidra has no tuples, because `.first` and `.second` say nothing about what a value means.

### Leaving early with return

`return` ends the function at once. It exists for leaving early, typically from inside a loop or after a guard:

```lidra
fn first_long(words: List<Text>) -> Text {
  for word in words {
    if word.characters.count > 4 { return word }
  }
  "none"
}

fn greet(terminal: system.Terminal, name: Text) {
  if name == "" { return }
  terminal.print("Hello, {name}")
}
```

In a function with no result, `return` stands alone. Where the value would be the result anyway, `return` is a problem:

```text
tea.lid:3:49: return is for leaving early, and this is the result anyway
  fn price(tea: Decimal, count: Int) -> Decimal { return tea * count }
                                                  ^
```

:::why
With `return` allowed everywhere, every function has two ways to write its ending. With no `return` at all, a search through a list needs a changing variable and a flag. Lidra keeps one spelling for each case: the last expression for the result, `return` only to leave before it.
:::

## Calling with a dot

The standard library's functions on a value are called with a dot: `name.uppercase()`, `items.count`, `[1, 2, 3].sum()`. Functions that you declare are called by name, with the value as an argument. The checker says so when the two are mixed up:

```text
tea.lid:5:48: double is a function of this program, so it is called by its name
  fn main(terminal: Terminal) { terminal.print("{4.double()}") }
                                                 ^
  try: double(4)
```

This keeps one reading for each form: a dot after a value is a field or a library function, and a bare name followed by parentheses is a function you can find in this program or its imports.

## Parameters

Every parameter must be used. A parameter that a function has to accept and does not need is written `_`:

```text
tea.lid:3:24: count is never used
  fn price(tea: Decimal, count: Int) -> Decimal { tea }
                         ^
  try: _ in its place, or take it out
```

A parameter cannot be assigned to. It is a fixed name for the value the caller gave, and the caller's own value never changes because of a call, with one exception: `shared`.

### Shared parameters

A function can change a caller's variable when both sides say `shared`:

```lidra
fn add_line(shared basket: List<Text>, line: Text) { basket = basket.add(line) }

fn main(terminal: system.Terminal) {
  var mine = ["tea"]
  add_line(basket: shared mine, line: "cake")
  terminal.print(mine.join(", "))
}
```

```console
$ lidra run tea.lid
tea, cake
```

The word appears in the declaration and again in the call, so a reader of the call can see that `mine` may be different afterwards. Leaving it out of the call is a problem:

```text
tea.lid:7:20: add_line may change basket, so the call says shared too
    add_line(basket: mine, line: "cake")
                     ^
  try: basket: shared mine
```

Only a `var` can be shared. The function has the variable for the length of the call and cannot keep it. If the function fails, the variable is as it was before the call:

```lidra
error Full "The basket is full."

fn add_line(shared basket: List<Text>, line: Text) fails Full {
  basket = basket.add(line)
  if basket.count > 2 { fail Full }
}

fn main(terminal: system.Terminal) {
  var mine = ["tea", "milk"]
  match add_line(basket: shared mine, line: "cake") {
    Full as problem => terminal.print(problem.message)
  }
  terminal.print(mine.join(", "))
}
```

```console
$ lidra run tea.lid
The basket is full.
tea, milk
```

[Pools and references](pointers.md) covers `shared` together with the other jobs that pointers do in other languages.

## Functions as values

A function is a value. You can pass a named function by its name alone, or write a function without a name where one is expected:

```lidra
fn double(n: Int) -> Int { n * 2 }

fn apply(n: Int, change: fn(Int) -> Int) -> Int { change(n) }

fn main(terminal: system.Terminal) {
  const add = 10
  const plus_ten = fn(n: Int) { n + add }
  const squared = apply(
    n: 4,
    change: fn(n) { n * n },
  )
  const doubled = [1, 2, 3].map(fn(n) { n * 2 })
  terminal.print("{apply(n: 4, change: double)}")
  terminal.print("{apply(n: 4, change: plus_ten)}")
  terminal.print("{squared}")
  terminal.print("{doubled.sum()}")
  terminal.print("{plus_ten(1)}")
}
```

```console
$ lidra run tea.lid
8
14
16
12
11
```

A function value is `fn(parameters) { body }`. Its result type and the errors it can give back are worked out from its body. Its parameter types come from the place it is given to, as with `fn(n) { n * n }` above. Where no place supplies them, write them:

```text
tea.lid:4:20: nothing here says what n is. Give it a type, such as fn(n: Int)
    const twice = fn(n) { n * 2 }
                     ^
```

Inside a function value, `return` leaves the function value, not the function around it.

### What a function value can use

A function value can use the `const` names and parameters around it. It takes their values when it is made, and keeps them. It cannot use a `var`:

```text
tea.lid:6:33: total is a var, so a function value cannot use it. Give its value to a const first
    const more = fn(n: Int) { n + total }
                                  ^
```

A function value may run later, or many times, or on another task. If it could read or change a variable, the function around it could no longer be understood by reading it from top to bottom. Copy the variable's value into a `const` first, and the function value uses that.

### Function types

The type of a function is written like its first line without names: `fn(Int) -> Int`. A function type with two or more parameters names them, and calls through it use those names, by the same rule as any other call:

```lidra
fn apply(a: Int, b: Int, join: fn(left: Int, right: Int) -> Int) -> Int {
  join(left: a, right: b)
}

fn main(terminal: system.Terminal) {
  const difference = apply(
    a: 1,
    b: 2,
    join: fn(left, right) { left - right },
  )
  terminal.print("{difference}")
}
```

```text
tea.lid:3:32: a function type with 2 values names each one, such as fn(count: Int, size: Int)
  fn apply(a: Int, b: Int, join: fn(Int, Int) -> Int) -> Int { join(a, b) }
                                 ^
```

A function type can list errors after `fails` and can mark a parameter `shared`. A function can give back a function, as in `fn adder(by: Int) -> fn(Int) -> Int { fn(n) { n + by } }`.

A record can hold functions in its fields, and `record.field(values)` calls one:

```lidra
type Courier {
  name: Text
  send: fn(Text) -> Text
}

fn main(terminal: system.Terminal) {
  const post = Courier(
    name: "Post",
    send: fn(buyer) { "Posted to {buyer}" },
  )
  terminal.print(post.send("Ann"))
  terminal.print(post.name)
}
```

A record of functions is Lidra's answer to an interface: a test can build one from stand-in functions, and the code that receives it cannot tell the difference.

## Functions for many types

A function can name a type it does not know yet in angle brackets, and use that name in its parameters and result:

```lidra
fn largest<T: Ordered>(items: List<T>, start: T) -> T {
  var best = start
  for item in items {
    if item > best { best = item }
  }
  best
}

fn pair<T>(item: T) -> List<T> { [item, item] }

fn main(terminal: system.Terminal) {
  const teas = pair("tea")
  terminal.print("{largest(items: [3, 9, 4], start: 0)}")
  terminal.print(largest(items: ["pear", "apple"], start: ""))
  terminal.print(teas.join(" and "))
}
```

```console
$ lidra run tea.lid
9
pear
tea and tea
```

`T` stands for whatever type the call supplies. The checker works it out from the arguments, or from the type wanted of the result. A call never writes its types:

```text
tea.lid:6:20: a call does not write its types. Give the name that holds the result a type, such as const found: List<Text> = ...
    const teas = pair<Text>("tea")
                     ^
```

### Promises on a type name

With a bare `<T>`, the function can only move values of `T` around. To compare them it must ask for a promise after a colon:

| Promise | Allows | Types that keep it |
| --- | --- | --- |
| `Data` | Using a `T` where data is needed, such as in state | Basic types, and records, cases and collections of data |
| `Equal` | `==` and `!=` | Data that holds no `Float` |
| `Ordered` | `<`, `<=`, `>`, `>=`, and `==` | Whole numbers, `Decimal`, `Text`, and named types made from them |

Using `>` without the promise is a problem, and the message names the promise to add:

```text
tea.lid:6:8: > needs to know that every T can be put in order
      if item > best { best = item }
         ^
  try: <T: Ordered>
```

A call with a type that does not keep the promise is refused at the call:

```text
tea.lid:12:16: largest needs a type that < works on, and a Bool is not a number or a text
    const best = largest(items: [true, false], start: false)
                 ^
```

A type name can also be limited to a record that other records include, as in `<T: Dated>`. [Reusing types](reusing-types.md) covers that form. A type name after `fails` stands for the errors of a function given as an argument, which [Errors](errors.md#errors-of-a-function-you-were-given) explains.

## The clauses of a function

Between a function's first line and its `{`, a function can carry clauses, each on an indented line of its own, in this order:

| Clause | Says | Covered in |
| --- | --- | --- |
| `fails A, B` | The errors the function can give back. It may also stand on the first line | [Errors](errors.md) |
| `goal "..."`, then `rule` and `choice` lines | Reasons that belong to this function alone | [Intent](intent.md#reasons-on-functions-types-and-values) |
| `keeps a, b` | The rules and choices at the top of the file that it upholds | [Intent](intent.md#code-links-to-reasons-with-keeps) |
| `ends "..."` | Why a `recursive` function stops | [Repeating](repeating.md#functions-that-call-themselves) |
| `untested "..."` | Why no test runs it | [Coverage and broken lines](../testing/coverage.md) |

When a function has any clause other than `fails`, its `{` stands alone on the next line.

## main

A program starts at the function called `main`. Lidra calls it, and nothing else can:

```text
tea.lid:3:32: only Lidra itself calls main
  fn again(terminal: Terminal) { main(terminal) }
                                 ^
  try: move what main does to a function that both can call
```

The parameters of `main` are the program's request for access: a `system.Terminal`, `system.Files`, a `system.Network` and so on. `main` hands them on to the functions that need them, and no function can reach the outside world in any other way. `main` takes nothing else and gives nothing back:

```text
tea.lid:3:36: main asks for what the program may touch, such as a Terminal, and an Int is not that
  fn main(terminal: Terminal, count: Int) { terminal.print("{count}") }
                                     ^
```

```text
tea.lid:3:32: main gives nothing back. It ends well, or with an error that it lists
  fn main(terminal: Terminal) -> Int {
                                 ^
```

[Access](access.md) covers what `main` can ask for. Words typed after the program's name arrive through `system.Settings`.

## See also

- Next: [Types](types.md)
- [Errors](errors.md), the `fails` clause and `try`
- [Repeating](repeating.md#functions-that-call-themselves), `recursive` functions
- [Access](access.md), what `main` is handed
- [Declarations](../reference/declarations.md), the exact grammar of a function
- [Expressions](../reference/expressions.md), calls and function values in full
