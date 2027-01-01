---
title: Names and values
summary: How to name values with const and var, how numbers and text are written, and the rules that keep one name meaning one thing.
---

A Lidra program gives names to values. `const` names a value that never changes, and `var` names one that can. This page covers both, the way numbers and text are written, and the checks that Lidra applies to every name: it must be used, it must be unique where it is visible, and it must be spelled in a fixed way.

## const and var

```lidra
module Tea "Tell people what their tea costs."

const vat = 0.2

fn main(terminal: system.Terminal) {
  const tea = 2.50
  var total = 0
  total += 1
  const price: Decimal = tea * total * (1 + vat)
  terminal.print("{price}")
  terminal.print("{total} {vat} {tea}")
}
```

```console
$ lidra run tea.lid
3
1 0.2 2.5
```

| Word | Meaning | Where it can stand |
| --- | --- | --- |
| `const` | A name for a value that never changes | Inside a function, or at the top level of a file |
| `var` | A name whose value can be replaced | Inside one function only |

Use `const` by default. The checker enforces the difference in both directions. Giving a `const` a new value is a problem:

```text
tea.lid:5:3: tea is a const, so it never changes
    tea = 3
    ^
```

So is a `var` that nothing ever changes:

```text
tea.lid:4:7: tea never changes, so it is a const
    var tea = 2.50
        ^
```

The second check means that `var` is a reliable signal. When you read `var total`, some later line assigns to `total`.

Parameters behave like `const`. Assigning to one gives `n is a parameter, so it never changes`.

:::why
Lidra uses `const` and `var` and not `let`, because `let` means changeable in JavaScript and fixed in Rust and Swift. A reader coming from either would be misled half the time.
:::

### Types are inferred

A name takes the type of its value. You may write the type after a colon, and the checker then holds the value to it:

```lidra
const price: Decimal = tea * total * (1 + vat)
```

```text
tea.lid:4:22: count holds an Int, but this gives a Text
    const count: Int = "three"
                       ^
```

The written type is required in one situation: when the value alone does not say what it is. An empty list, an empty map and `None` carry no type of their own.

```text
tea.lid:4:17: nothing here says what this list holds. Give the name a type, such as const names: List<Text> = []
    const names = []
                  ^
```

The type also decides what a number literal is. `const f: Float = 0.1` is a `Float`, `const i: Int8 = 5` is an `Int8`, and `const d: Decimal = 3` is a `Decimal`. Without a type, `5` is an `Int` and `0.1` is a `Decimal`. [Types](types.md#numbers) explains the number types.

### A var lives inside one function

There are no global variables. A `var` at the top level of a file is a problem, and the message names the two things you might have wanted:

```text
tea.lid:3:1: a var lives inside one function. Outside, use const, or a state in an app
  var count = 0
  ^
```

A value that the whole program remembers and changes is `state` in an [app](apps.md), where only actions can change it. A function that needs to change a caller's `var` takes it as a [`shared` parameter](functions.md#shared-parameters).

:::why
A changeable value that any function can reach is hidden state: a call does not show that it depends on it or changes it. Keeping `var` inside one function means that every change to it is visible in that function's body.
:::

### Constants at the top level

A `const` outside a function is worked out when the program is built, and the built program holds the finished value. Its value can be any expression that needs no access, including calls to your own functions and to the standard library:

```lidra
const prices = [2.50, 3.00, 4.25]
const dearest = prices.largest() else 0
export const vat = 0.2

fn main(terminal: system.Terminal) { terminal.print("{dearest} {vat}") }
```

```console
$ lidra run tea.lid
4.25 0.2
```

`export` lets another file import the constant. [Files, modules and imports](files-and-modules.md) covers imports.

Because the value is worked out during the build, an error in it stops the build and never reaches a running program:

```text
tea.lid:4:7: share cannot be worked out: Can't divide by 0.
  const share = try 10 / zero
        ^
```

The value of a top-level `const` must be data: numbers, text, records, lists and so on, and not a function, an access or a view.

## Assignment

`=` replaces the value of a `var`. The compound forms `+=`, `-=`, `*=` and `/=` use the old value:

```lidra
var total = 0
total += 1
```

Assignment is a statement and gives no value, so it cannot stand inside an expression. The target can also be a part of a `var`, such as `order.note = ...` or `stock["tea"] = ...`. [Changing data](changing-data.md) covers those forms, and [Operators](operators.md#assignment) lists the rules for each operator.

## Values are copied, never shared

Giving a value to another name, or passing it to a function, gives the receiver its own value. A later change to one never shows through the other.

```lidra
fn main(terminal: system.Terminal) {
  var first = ["tea"]
  const second = first
  first = first.add("cake")
  terminal.print("{first.count} {second.count}")
}
```

```console
$ lidra run tea.lid
2 1
```

This holds for every type, including large lists and records. The program does not physically copy data on each assignment: it copies only when somebody could notice the difference. [Memory](memory.md) explains how.

## One name means one thing

Lidra does not allow a name to hide another name. An inner block cannot reuse a name from the block around it:

```text
tea.lid:6:11: tea is already a const on line 4, and one name means one thing
      const tea = 3
            ^
```

The rule covers everything visible at that place: parameters, names made by `const`, `var`, patterns and loops, the file's functions and constants, imported names, and the state of an app.

```text
tea.lid:6:9: price is already a function on line 3, and one name means one thing
    const price = 3
          ^
```

:::why
A function's name alone is a value in Lidra, so a local name that hides it would change what a line means without changing the line. With no hiding, a name you read has exactly one declaration to find.
:::

## Every name is used

A name that nothing reads is a problem, not a warning:

```text
tea.lid:4:9: tea is never used
    const tea = 2.50
          ^
  try: _ in its place, or take it out
```

The same holds for parameters and for names made by patterns and loops.

### The underscore

`_` stands in the place of a name for a value you do not need. It can appear any number of times, and it cannot be read:

```text
tea.lid:5:20: _ stands for a value that is not needed, so there is nothing to use
    terminal.print("{_}")
                     ^
```

An expression that gives a value cannot stand on a line by itself, because dropping a result is nearly always a mistake:

```text
tea.lid:6:3: this gives an Int that nothing uses
    loud()
    ^
```

When you do want to run something and drop its result, say so with `const _ =`:

```lidra
fn loud(terminal: system.Terminal) -> Int {
  terminal.print("working")
  7
}

fn main(terminal: system.Terminal) {
  const _ = loud(terminal)
  terminal.print("done")
}
```

```console
$ lidra run tea.lid
working
done
```

## How names are spelled

| Kind of name | Spelling | Examples |
| --- | --- | --- |
| Values, functions, parameters, fields, rules, choices | Starts with a small letter | `total`, `first_day`, `tea2` |
| Modules, apps, types, cases, errors, views | Starts with a capital | `Order`, `LateFees`, `NotEnough` |

After the first letter a name holds the letters a to z in either case, digits and `_`. The first letter carries meaning: in a [pattern](choosing.md#patterns), a small first letter makes a new name and a capital names a case. For that reason the checker fixes the spelling instead of leaving it to convention.

```text
tea.lid:4:9: a const's name starts with a small letter: Tea
    const Tea = 3
          ^
```

Names use the unaccented Latin alphabet only:

```text
tea.lid:4:11: names use only the letters a to z, digits and _, not é
    const thé = 3
            ^
```

:::why
Letters from different alphabets can look identical, and some alphabets have no capitals, so the capital rule could not apply to them. Text values are not restricted: a `Text` holds any Unicode.
:::

### Reserved words

The words of the language cannot be names:

```text
tea.lid:4:9: goal is a Lidra word, so it cannot be a name. Reasons stand above the { of what they are about, or at the top of the file
    const goal = 3
          ^
```

Words that are special in one position only, such as `value`, `from` and `shared`, remain usable as names elsewhere. [Keywords and operators](../reference/keywords.md) has both lists.

The names of the basic types, of `Option`, `List`, `Map` and `Set`, and of the kinds of access cannot be declared again. Any other name from the standard library can: a function of your own called `largest` means yours in that file.

## Numbers

```lidra
fn main(terminal: system.Terminal) {
  const million = 1_000_000
  const mask = 0xFF
  const bits = 0b1010
  const quarter = 0.25
  const big = 1.5e9
  const small = 2e-3
  terminal.print("{million} {mask} {bits} {quarter} {big} {small}")
  const f: Float = 0.1
  const i: Int8 = 5
  const d: Decimal = 3
  terminal.print("{f} {i} {d}")
}
```

```console
$ lidra run tea.lid
1000000 255 10 0.25 1500000000 0.002
0.1 5 3
```

| Form | Example | Type when nothing else decides |
| --- | --- | --- |
| Whole number | `42`, `1_000_000` | `Int` |
| Hexadecimal | `0xFF` | `Int` |
| Binary | `0b1010` | `Int` |
| With a decimal point | `0.25` | `Decimal` |
| With an exponent | `1.5e9`, `2e-3` | `Decimal` |

An underscore between digits is ignored and helps the reader. A literal with a decimal point is an exact `Decimal`, not a binary floating-point number, so `0.1 + 0.2 == 0.3` is true. A `Decimal` prints without trailing zeros: `2.50` prints as `2.5`.

## Text

A `Text` is written between double quotes. Braces inside it hold an expression whose value is inserted:

```lidra
fn main(terminal: system.Terminal) {
  const name = "Ann"
  const count = 3
  terminal.print("Hello, {name}. You have {count + 1} teas.")
  terminal.print("A quote \" a slash \\ braces \{ \} tab\tend \u{1F600}")
  const letter = """
    Dear {name},
      your tea is ready.
    Bye
    """
  terminal.print(letter)
  terminal.print("{name.uppercase()} {[1, 2].count}")
}
```

```console
$ lidra run tea.lid
Hello, Ann. You have 4 teas.
A quote " a slash \ braces { } tab	end 😀
Dear Ann,
  your tea is ready.
Bye
ANN 2
```

Braces are the only way to join text. `+` is only ever a sum.

### What can go in braces

The expression in braces must give a `Text` or a number. It can be a name, a calculation or a call. Three things are not allowed there.

A value of another type:

```text
tea.lid:5:27: only a Text or a number can go in braces, and ready is a Bool
    terminal.print("Ready: {ready}")
                            ^
```

A quote or a brace, which means no text literal and no block inside the braces:

```text
tea.lid:5:25: braces in a text hold a value, without quotes. For a plain brace, write \{ or \}
    terminal.print("Teas: {teas.join(", ")}")
                          ^
```

An expression that can fail:

```text
tea.lid:5:26: 10 / n can fail with DivideByZero, and braces cannot. Work it out on a line before
    terminal.print("Teas: {10 / n}")
                           ^
```

In each case, work the value out with a `const` on the line before and put its name in the braces.

### Escapes

| Write | Gives |
| --- | --- |
| `\"` | A double quote |
| `\\` | A backslash |
| `\n` | A line break |
| `\t` | A tab |
| `\r` | A carriage return |
| `\{` and `\}` | Plain braces |
| `\u{1F600}` | The Unicode character with that hexadecimal number |

Any other backslash sequence is a problem: `a text cannot hold \q. It can hold \", \\, \n, \t, \r, \{, \} and \u{...}`.

### Text over several lines

A text between ordinary quotes ends on its own line: `this text has no closing quote on its line`. For longer text, put `"""` on a line, then the lines of the text, then `"""` on a line of its own. The text is the lines between the two marks. The spaces that all of those lines share at their start are dropped, so the text can be indented with the code around it. Braces and escapes work as in ordinary text.

## See also

- Next: [Functions and calls](functions.md)
- [Types](types.md), what each value can be
- [Changing data](changing-data.md), assigning to parts of a value
- [Lexical structure](../reference/lexical-structure.md), the exact form of names, numbers and text
- [Names and scopes](../reference/names-and-scopes.md), where each name is visible
- [Text](../library/text.md), what a `Text` can do
