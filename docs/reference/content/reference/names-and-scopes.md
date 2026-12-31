---
title: Names and scopes
summary: What a name can stand for in Lidra, where each name is visible, which names are taken, and how a name is resolved.
---

A name stands for something that the program declares: a function, a type, a value. This page defines the kinds of name, the case each one has, the scope in which a name can be used, and the rules that keep one name to one meaning.

## What a name can stand for

| A name declared by | Stands for | Written with |
| --- | --- | --- |
| `goal` | A goal | A capital |
| `module`, `app` | A module, or an app and the type of its state | A capital |
| `type` | A type | A capital |
| A case in a choice type | A case | A capital |
| `error` | An error | A capital |
| `view`, `import view` | A view | A capital |
| A name in `< >` | A type parameter | A capital |
| `fn`, `action` | A function, an action | A small letter |
| `const`, `var`, `state` | A value | A small letter |
| A parameter, a field | A value | A small letter |
| A pattern, `for`, `with` | A value | A small letter |
| `rule`, `choice` | A reason | A small letter |
| `import ... from file` | A packed file | A small letter |

An import does not declare a new thing. It makes a name of another file usable in this one, under the same name or under the one given after `as`.

### The case of a name

Whether a name starts with a capital or with a small letter is fixed by what it declares, as the table shows. The checker refuses the other case (`LANG-004`).

```console
$ lidra check case.lid
case.lid:5:6: a type's name starts with a capital: order
  type order {
       ^
  goal Case: Show names with the wrong first letter.
case.lid:6:3: a field's name starts with a small letter: Buyer
    Buyer: Text
    ^
  goal Case: Show names with the wrong first letter.
case.lid:9:7: a const's name starts with a small letter: Limit
  const Limit = 3
        ^
  goal Case: Show names with the wrong first letter.
...
```

A name that starts with `_`, other than `_` alone, is refused in every declaration.

:::why
The first letter tells a reader what kind of thing a name is without looking up its declaration: `Order(...)` makes a value of a type or a case, `order(...)` calls a function. The reader of the tool relies on it too. After `from`, a capitalized name is a module and a small one is a language.
:::

By convention, a name of several words is written `first_day` with a small letter and `WordCount` with a capital. The checker does not require this, but the name of a file is derived from the capitals of its module's name. See [The module line](source-files.md#the-module-line).

## Name spaces

Names of different kinds do not all compete. Lidra has these separate name spaces:

| Name space | Holds | Unique within |
| --- | --- | --- |
| Declarations | Functions, actions, views, types, errors, `const` values, packed files, imported names, the app's name and its states | One file |
| Local names | Parameters, `const` and `var` in a block, names made by patterns and loops | Everything visible at that place |
| Goals | The names of goals | One program |
| Reasons | The names of rules and choices | One file |
| Cases | The cases of one choice type | That type |
| Fields | The fields of one record, case or error, and the rules of one type | That record, case, error or type |
| Type parameters | The names in `< >` of one declaration | That declaration |
| Modules | The names after `module` and `app` | One folder |

So a goal, a module and a type can share a name, and commonly do: `goal Tea`, `module Tea for Tea`. A field can have the name of a function, because a field is always reached through a value: `order.total`. A type and an error cannot share a name, since both are declarations:

```console
$ lidra check kinds.lid
kinds.lid:9:7: there is already a type called Fee
  error Fee "No such fee."
        ^
  goal Kinds: Show two declarations with one name.
```

Two functions never share a name, whatever their parameters. Lidra has no overloading (`LANG-003`).

## Scopes

The scope of a name is the part of the program where the name can be used.

| Declared | Scope |
| --- | --- |
| By a declaration of a file, or imported | The whole file, above and below the declaration. With `export`, also every file that imports it |
| By the standard library | Every file |
| A state of an app | The actions of the app. See [Apps, actions and views](apps-and-views.md) |
| A type parameter | The declaration that it stands on |
| A parameter | The body of its function |
| A field, inside a rule of its type | The block of the rule |
| A parameter of an error | The words of the error |
| `const` or `var` in a block | From the end of its statement to the end of the block |
| A name made by a `for` | The body of the loop |
| A name made by a pattern in a `match` | The branch of that pattern |
| A name made by `is` in the condition of an `if` | The block of the `if` |
| A name made by `with` | The block of the `with` |

A block is everything between `{` and its `}`. A name declared in a block is visible in the blocks inside it, and a function value can use the names that are visible where it is written.

```lidra
const limit = 3

type Reading = Missing | Value(amount: Int)

fn sum(readings: List<Reading>) -> Int {
  var total = 0
  for reading in readings {
    if reading is Value(amount) {
      const capped = if amount > limit { limit } else { amount }
      total += capped
    }
  }
  for reading in readings {
    if reading is Missing { total -= 1 }
  }
  total
}

fn main(terminal: Terminal) {
  const double = fn(amount: Int) { amount * 2 }
  terminal.print("{double(sum([Value(2), Missing, Value(9)]))}")
}
```

```console
$ lidra run scopes.lid
8
```

In this file, `limit`, `Reading`, `sum` and `main` are visible everywhere. `readings` and `total` are visible in the body of `sum`. Each `reading` is visible in its own loop only, so the second loop can use the name again. `amount` in `sum` is visible in the block of the `if`, and `capped` from its declaration to the end of that block. The `amount` of the function value in `main` is a different name in a different function.

### Declarations may stand in any order

A declaration of a file can be used above the line that declares it (`LANG-005`).

```lidra
fn area() -> Int { width() * height }

fn width() -> Int { 4 }

const height = 3
test area() == 12
```

Inside a block, order matters: a `const` or `var` can be used only after its statement. A name whose block has ended is not visible:

```console
$ lidra check gone.lid
gone.lid:10:3: nothing here is called label
    label
    ^
  goal Gone: Show a name used after its block has ended.
```

A `const` of a file may be worked out from other `const` values of the program, in any order, as long as none depends on itself:

```console
$ lidra check circle.lid
circle.lid:5:7: width is worked out from itself, so it could never be known
  const width = height + 1
        ^
  goal Circle: Show two consts worked out from each other.
```

## One name means one thing

A local name cannot repeat a name that is already visible at that place. This holds against another local name, a parameter, a function or `const` of the file, an imported name, and a state of the app (`STR-015`). Lidra has no shadowing.

```console
$ lidra check again.lid
again.lid:8:9: limit is already a const on line 5, and one name means one thing
    const limit = 5
          ^
  goal Again: Show a name declared where it is already visible.
```

The same name can be used again once the first is out of scope, as the two `reading` loops above show.

A parameter of a function value follows the same rule: it cannot repeat a name of the function around it.

:::why
With shadowing, the meaning of a name depends on how far you have read. A model that edits the middle of a function, or a person who reads one line of a diff, can take the name for the wrong value. Without it, a name has one declaration that is visible, and a search for the name finds it.
:::

### Names that are not used

A parameter, a local `const` or `var`, and a name made by a pattern or a loop must be used. A `var` must also be changed somewhere after its declaration, or it is a `const` (`STR-016`, `LANG-052`).

```console
$ lidra check unused.lid
unused.lid:5:21: height is never used
  fn area(width: Int, height: Int) -> Int {
                      ^
  try: _ in its place, or take it out
  goal Unused: Show names that are never used.
unused.lid:6:9: depth is never used
    const depth = 2
          ^
  try: _ in its place, or take it out
  goal Unused: Show names that are never used.
unused.lid:7:7: count never changes, so it is a const
    var count = 1
        ^
  goal Unused: Show names that are never used.
```

A `var` that is given new values but never read is refused as well, with the words `is changed but never read`.

An imported name must be used (`STR-009`). A function, type, error or `const` declared in a file need not be used in it.

### The name `_`

`_` stands in place of a name for a value that is not needed. It can be written wherever a local name is declared: as a parameter, after `const`, in a pattern, in a `for`.

- `_` can be used any number of times in one place, and declares nothing.
- `_` cannot be read (`STR-017`).

```lidra
fn first(pair: List<Int>) -> Int {
  match pair {
    [one, _] => one
    _ => 0
  }
}
test first([4, 5]) == 4
```

```console
$ lidra check blank.lid
blank.lid:13:28: _ stands for a value that is not needed, so there is nothing to use
  fn ignore(_: Int) -> Int { _ }
                             ^
  goal Blank: Show the name that stands for nothing.
```

## The standard library's names

Every name that the standard library exports is usable in every file with no import (`VAL-001`): types such as `List` and `Date`, errors such as `NotANumber`, and functions such as `least`.

A file may declare or import a name that the standard library also has. In that file the name then means the file's own (`STR-073`). The names below are the exception. They are fixed, and a file that declares or imports one is refused (`VAL-002`):

| Fixed names | |
| --- | --- |
| Basic types | `Bool` `Text` `Error` `Int` `Int8` `Int16` `Int32` `UInt8` `UInt16` `UInt32` `UInt64` `Decimal` `Float` `Float32` |
| Collections | `Option` `List` `Map` `Set` `Bytes` |
| Kinds of access | `Terminal` `Screen` `Files` `Network` `Clock` `Random` `Settings` `Programs` `Agents` |
| Errors of an access | `NoSuchFile` `FileError` `TooSlow` `ProgramError` `NetworkError` |

```console
$ lidra check own.lid
own.lid:10:6: Lidra already has a type called Option
  type Option = Yes | No
       ^
  goal Own: Show a name of the standard library declared again.
```

The file `own.lid` also declares a function `least`, which the standard library has too. That is accepted, and `least` means the file's function there.

## How a name is resolved

A plain name in an expression is looked up in this order. The first that is found is its meaning:

1. The local names visible at that place, innermost block first.
2. The states of the app, in an action.
3. The declarations and imports of the file.
4. The standard library.

Because a local name cannot repeat a visible name, steps 1 to 3 never disagree. Only step 4 can be hidden, by a declaration of the file.

A name that nothing declares is refused. Where a declared name is close to it, the message suggests that name.

```console
$ lidra check unknown.lid
unknown.lid:5:53: nothing here is called shiping
  fn total(prices: List<Int>) -> Int { prices.sum() + shiping }
                                                      ^
  goal Unknown: Show a name that nothing declares.
```

### Cases

A case is written by its name alone, `Cash`, or after its type, `Payment.Cash`. The cases of a type are usable in a file that declares or imports the type (`STR-006`).

Two types that a file can see may have a case of the same name. A case written by its name alone is then resolved in this order (`DATA-004`):

1. The type that the place expects, if it has a case of that name.
2. A type of the program, in preference to a type of the standard library.

If neither settles it, the checker refuses the name and shows both full forms.

```console
$ lidra check same_case.lid
same_case.lid:13:18: Red is a case of Light and of Wine
    const chosen = Red
                   ^
  try: Light.Red or Wine.Red
  goal SameCase: Show a case that two types have.
```

In the same file, `light == Red` is accepted where `light` is a `Light`, because the comparison expects a `Light`.

### Names with a dot

| Form | Names |
| --- | --- |
| `Payment.Cash` | A case of a type |
| `Percent.in_range` | The error that a rule of a type gives. See [Rules of a type](declarations.md#rules-of-a-type) |
| `Shop.fair` | A rule or choice of a goal above. See [Naming a reason](intent.md#naming-a-reason) |
| `Bytes.from_hex(text)` | A function of the standard library that belongs to a type |
| `value.name` | A field of a value, or a function called on it. See [Expressions](expressions.md) |

A program cannot declare a function that belongs to a type or is called on a value with a dot. Those forms are for the standard library and for typings of libraries. A program's own functions are called by their plain names.

## The name main

`main` is the name of the function where a program starts. It is an ordinary name with rules of its own: a program has one `main`, it gives nothing back, each of its parameters is a kind of access, and no code calls it. See [The main function](declarations.md#the-main-function).

## See also

- [Names and values](../guide/values.md): the guide to this page
- [Lexical structure](lexical-structure.md#names)
- [Source files](source-files.md#imports)
- [Declarations](declarations.md)
- [Patterns](patterns.md)
- [Layout and naming conventions](../guide/style.md)
