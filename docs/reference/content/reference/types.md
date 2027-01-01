---
title: Types
summary: The types of Lidra, the syntax of a type, number literals and widening, type parameters and promises, and how two types agree.
---

Every value in Lidra has a type, and the checker knows the type of every expression before the program runs. This page defines the syntax of a type, the types that the language has, the types a program can declare, and the rules by which a value of one type is accepted where another is expected.

The declarations that make new types are defined in [Declarations](declarations.md#type-declarations). The functions of each type are listed in the [Standard library overview](../library/index.md).

## The syntax of a type

```grammar
Type              = NamedType | FunctionType .
NamedType         = upper_name [ TypeArgs ] .
TypeArgs          = "<" Type { "," Type } ">" .
FunctionType      = "fn" "(" [ FunctionTypeParam { "," FunctionTypeParam } [ "," ] ] ")"
                    [ "->" Type ] [ "fails" ErrorName { "," ErrorName } ] .
FunctionTypeParam = [ "shared" ] [ lower_name ":" ] Type .
```

A type is written wherever the grammar says `Type`: after the `:` of a parameter, field, `const`, `var` or `state`, after `->`, and inside another type. `ErrorName` is defined in [The fails clause](declarations.md#the-fails-clause).

Static rules:

- A `NamedType` names a type that Lidra has, that the file declares or imports, or a type parameter that is in scope (`LANG-022`). The name of an error is also a type.
- A type that holds other types is written with exactly as many types in `< >` as its declaration has type parameters. A type that holds none is written without `< >`.

```console
$ lidra check holds.lid
holds.lid:3:17: List says what it holds, with one type in < >
  fn count(items: List) -> Int { items.count }
                  ^
  module Holds: Show types written with the wrong number of types in angle brackets.
holds.lid:5:19: Int holds no other type, so it has no < >
  fn double(amount: Int<Text>) -> Int { amount * 2 }
                    ^
  module Holds: Show types written with the wrong number of types in angle brackets.
```

## The types of the language

| Type | Values |
| --- | --- |
| `Bool` | `true` and `false` |
| `Int` | Whole numbers of 64 bits |
| `Int8` `Int16` `Int32` | Whole numbers of that many bits |
| `UInt8` `UInt16` `UInt32` `UInt64` | Whole numbers of that many bits that are never negative |
| `Decimal` | Exact decimal numbers with 34 significant digits |
| `Float` `Float32` | Binary floating-point numbers of 64 and 32 bits |
| `Text` | A sequence of Unicode characters |
| `Bytes` | A sequence of bytes |
| `Option<T>` | `Some(value)` or `None` |
| `List<T>` | Values in order |
| `Map<K, V>` | Values looked up by key, in the order the keys were added |
| `Set<T>` | Each value once, in the order they were added |
| `Error` | Any error |
| `fn(...)` | A function |

The names of these types are fixed: a program cannot declare a type with one of them. See [The standard library's names](names-and-scopes.md#the-standard-librarys-names). The standard library declares many more types, such as `Date`, `Json` and `Queue`, in the language itself.

There is no null, and no type that every value belongs to. A value that may be missing has the type `Option<T>`.

A function with no `->` gives nothing back. "Nothing" is not a type that can be written, and it is not a value: a call to such a function cannot be given a name or passed on.

### Number types

| Type | Smallest | Largest |
| --- | --- | --- |
| `Int8` | -128 | 127 |
| `Int16` | -32768 | 32767 |
| `Int32` | -2147483648 | 2147483647 |
| `Int` | -9223372036854775808 | 9223372036854775807 |
| `UInt8` | 0 | 255 |
| `UInt16` | 0 | 65535 |
| `UInt32` | 0 | 4294967295 |
| `UInt64` | 0 | 18446744073709551615 |

`Int` is the whole number to use by default. The other whole-number types exist to store many numbers compactly and to match the types of libraries in other languages: a list of a small number type stores each item in exactly that type's size (`TYPE-013`). There is no type named `Int64`. `Int` is that type.

```console
$ lidra check int64.lid
int64.lid:3:16: there is no type called Int64
  fn next(count: Int64) -> Int64 { count + 1 }
                 ^
  try: UInt64
  module Int64: Show a type that Lidra does not have.
...
```

`Decimal` is the number with a point to use by default. Addition, subtraction and multiplication are exact when the result fits in 34 digits, and otherwise round to the nearest value, ties to even (`TYPE-006`, `TYPE-007`). So `0.1 + 0.2` is `0.3`.

`Float` is an IEEE 754 64-bit number and `Float32` a 32-bit one (`TYPE-009`). They are faster and not exact.

### Number literals

A [number literal](lexical-structure.md#numbers) has no type of its own. It takes the type of the place it stands in.

- A literal without a fraction or exponent takes the number type that its place expects, and `Int` where nothing is expected (`TYPE-001`).
- A literal with a fraction or exponent takes `Decimal`, `Float` or `Float32` if its place expects one of them, and `Decimal` where nothing is expected (`TYPE-002`). It is never a whole number.
- A literal that its type cannot hold is refused.

```console
$ lidra check literal.lid
literal.lid:3:23: 300 is too big for a UInt8
  fn level() -> UInt8 { 300 }
                        ^
  module Literal: Show literals that their type cannot hold.
literal.lid:5:21: count should give an Int, but its last line gives a Decimal
  fn count() -> Int { 2.5 }
                      ^
  try: try Int(2.5)
  module Literal: Show literals that their type cannot hold.
```

### Mixing number types

Where two number types meet in one operation, or a number is given where another number type is expected, the checker widens a value by itself only where every value of the first type is a value of the second (`TYPE-003`):

| From | Widens to |
| --- | --- |
| `Int8` `Int16` `Int32` `UInt8` `UInt16` `UInt32` | `Int` |
| Any whole-number type | `Decimal` |
| `Float32` | `Float` |

Every other mix is refused. In particular a whole number or a `Decimal` never becomes a `Float` by itself, and nothing narrows by itself. A conversion is written as a call: `Float(count)`, `try Int8(total)`.

The result types of arithmetic follow from this:

- `+`, `-` and `*` on two values of a small whole-number type (`Int8`, `Int16`, `Int32`, `UInt8`, `UInt16`, `UInt32`) give an `Int`, so that the sum of two `UInt8` values cannot wrap around (`TYPE-010`).
- `/` on two whole numbers gives a `Decimal` (`TYPE-008`). Whole-number division is the function `quotient`.
- A result of `Int`, `UInt64` or `Decimal` arithmetic that is too large to hold is a bug. It never wraps around (`TYPE-004`, `TYPE-014`).

```lidra
fn half(count: Int) -> Decimal { count / 2 }

fn widened(small: Int8, whole: Int, exact: Decimal) -> Decimal {
  small + whole + exact
}

fn sum(left: UInt8, right: UInt8) -> Int { left + right }

fn quick(single: Float32, double: Float) -> Float { single + double }

fn main(terminal: system.Terminal) {
  const count = 7
  const price = 2.50
  const ratio: Float = 0.5
  const byte: UInt8 = 255
  terminal.print("{half(count)} {price * count} {ratio} {byte}")
  terminal.print(
    "{widened(small: 1, whole: 2, exact: 0.5)} {sum(left: 200, right: 100)}",
  )
  terminal.print("{quick(single: 1.5, double: 2.25)} {0.1 + 0.2}")
}
```

```console
$ lidra run numbers.lid
3.5 17.5 0.5 255
3.5 300
3.75 0.3
```

```console
$ lidra check mixed.lid
mixed.lid:3:49: * cannot mix an Int and a Float. Convert one, such as Float(factor)
  fn scaled(count: Int, factor: Float) -> Float { count * factor }
                                                  ^
  module Mixed: Show two number types that do not mix.
```

```console
$ lidra check narrow.lid
narrow.lid:3:43: sum should give an Int8, but its last line gives an Int
  fn sum(left: Int8, right: Int8) -> Int8 { left + right }
                                            ^
  try: try Int8(left + right)
  module Narrow: Show a result stored in a smaller type.
```

:::why
Silent conversion between number types is a common source of wrong results in generated code: a price becomes a binary fraction, a byte wraps to zero. Lidra widens only where no value can change, and makes every other conversion a visible call that can fail.
:::

### Text and Bytes

A `Text` is a sequence of Unicode characters. It has no single length: `characters` counts what a reader sees as characters, and `bytes` counts the bytes of its UTF-8 form (`TYPE-020`). A `Bytes` is raw data with no encoding. [Text](../library/text.md) and [Bytes](../library/bytes.md) list their functions.

### Collections

`Option`, `List`, `Map` and `Set` are generic types of the standard library with literal forms and operators of their own, which [Expressions](expressions.md) defines.

- The key type of a `Map` and the item type of a `Set` keep `Equal` (`DATA-025`). See [Promises](#data-equal-and-ordered).
- A `Map` and a `Set` keep their keys and items in the order they were first added (`DATA-024`).

```console
$ lidra check key.lid
key.lid:3:14: a Map's key needs ==, and a Float has none
  fn none() -> Map<Float, Text> { [:] }
               ^
  module Key: Show a key that cannot be compared.
```

### Error

Each `error` declaration makes an error, and the name of the error is a type whose values are errors of that kind. The type `Error` holds an error of any kind. Every error has a `message`, a `Text`. A value of a declared error is accepted where an `Error` is expected. `Error` cannot stand after `fails`, which lists exact errors.

```lidra
fn words(problem: Error) -> Text { problem.message }

fn excess(problem: TooFar) -> Int { problem.days - 30 }
```

[Error declarations](declarations.md#error-declarations) and [Evaluation, errors and bugs](evaluation.md) say how errors are declared, given back and handled.

## Function types

A function type describes a function value: what it takes, what it gives back, and how it can fail.

```lidra
fn apply(amount: Int, change: fn(Int) -> Int) -> Int { change(amount) }

fn both(amount: Int, join: fn(left: Int, right: Int) -> Int) -> Int {
  join(left: amount, right: amount)
}

fn safely(job: fn() -> Int fails Bad) -> Int {
  match job() {
    amount => amount
    Bad => 0
  }
}
```

Static rules:

- A function type with two or more parameters names each one. The names are the names a call of that value uses. A function type with one parameter may leave its name out.
- `->` and `fails` stand on the line of the `)`.
- Without `->` the function gives nothing back. Without `fails` it cannot fail.
- `shared` before a parameter says that the function may give the caller's variable a new value (`PTR-012`). See [Shared parameters](declarations.md#shared-parameters).
- A function given where a function type is expected may fail in fewer ways than the type lists, and not in more (`DATA-040`).

```console
$ lidra check unnamed.lid
unnamed.lid:3:28: a function type with 2 values names each one, such as fn(count: Int, size: Int)
  fn both(amount: Int, join: fn(Int, Int) -> Int) -> Int { join(amount, amount) }
                             ^
  module Unnamed: Show a function type whose values have no names.
```

Two function types agree when they have the same number of parameters, the parameter types agree in order, and the results agree. Parameter names are not compared.

A function is not data: it cannot be compared, kept in an app's state or held by a `const` of a file.

## Declared types

A `type` declaration makes one of three kinds of type. [Type declarations](declarations.md#type-declarations) defines their syntax and rules.

| Kind | Declared as | A value is |
| --- | --- | --- |
| Record | `type Trip { from_day: Int, to_day: Int }` | One value for each field |
| Choice | `type Payment = Cash \| Card(last4: Text)` | Exactly one of the cases, with that case's fields |
| Named | `type Percent: Int "A share of 100."` | One value of the type it is made of, under a new name |

A choice type is called a sum type, a tagged union or an enum with data elsewhere.

Every declared type is distinct. Two records with the same fields are two types, and a named type is neither its underlying type nor any other type made of it (`TYPE-022`). This is nominal typing.

- A plain value is not accepted where a named type is expected. The value is made into the type with a call, `OrderId("A-17")`, which runs the type's rules (`TYPE-024`).
- A value of a named type is not accepted where its underlying type is expected. The underlying value is read as `.value`.
- When the checker refuses a mix of two named types, the message quotes the reason each was declared with (`TYPE-023`).

```console
$ lidra check named.lid
named.lid:9:46: find needs an OrderId for order, but got a CustomerId
  fn lost(customer: CustomerId) -> Text { find(customer) }
                                               ^
  OrderId: What was bought.
  CustomerId: Who bought.
  module Named: Show two named types that do not mix.
named.lid:11:27: find needs an OrderId for order, but got a Text
  fn plain() -> Text { find("A-17") }
                            ^
  try: OrderId("A-17")
  module Named: Show two named types that do not mix.
```

A type may not contain itself without end. A record that has a field of its own type, or a choice whose every case holds the type, could never be made. A type may contain itself through a case, an `Option` or a collection (`DATA-005`).

```console
$ lidra check endless.lid
endless.lid:3:6: a Folder would hold another Folder without end. Let it end with an Option, a list or a case
  type Folder {
       ^
  module Endless: Show a type that would never end.
```

### The app's state

In a file that holds an app, the app's name is also a type: the type of the whole state, a record with one field for each `state` line (`STR-041`). See [Apps, actions and views](apps-and-views.md).

### Kinds of access

`system.Terminal`, `system.Screen`, `system.Files`, `system.Network`, `system.Clock`, `system.Random`, `system.Settings`, `system.Programs` and `system.Agents` are the types through which a program reaches anything outside itself. Code outside a test cannot make a value of one (`STR-050`). `main` is handed them, and passes them on as arguments. [Access: what a program can reach](../guide/access.md) explains the model.

### Types that stand only in typings

`Any` is the type of a value from a library of another language whose type is not known. It can be written only in a typings file. A program reads such a value with `Any.read` and then uses the type that it has.

```console
$ lidra check any.lid
any.lid:3:13: Any stands only in typings files. Read the value with Any.read, and use the type that it has
  fn size(of: Any) -> Int { of.count }
              ^
  module Any: Show a type that stands only in typings.
```

## Type parameters

A function or a type can be declared for many types at once, with names in `< >` that stand for types. This is called generics elsewhere. [Generics](declarations.md#generics) defines the syntax.

```lidra
fn largest<T: Ordered>(first: T, second: T) -> T {
  if first > second { first } else { second }
}

fn count_of<T>(items: List<T>) -> Int { items.count }
```

Inside the declaration, a type parameter is a type about which the code knows only what the parameter promises. With no promise, a value of type `T` can be passed on, stored and given back, and nothing else.

### Inference

A call never writes the types that its type parameters stand for. The checker works each one out from the types of the arguments, or from the type that the place of the call expects (`DATA-030`).

- A call written with types in `< >` is refused (`DATA-032`).
- A call that settles a type parameter in neither way is refused. The fix is to give a type to the name that receives the result (`DATA-031`).

```console
$ lidra check written.lid
written.lid:4:11: a call does not write its types. Give the name that holds the result a type, such as const found: List<Text> = ...
  test first<Int>([1]) == Some(1)
            ^
  module Written: Show a call that writes its types.
```

```console
$ lidra check open.lid
open.lid:6:17: nothing here says what T is in none. Give the name a type, such as const names: List<Text> = ...
    const items = none()
                  ^
  module Open: Show a type parameter that nothing settles.
```

The same inference gives a type to a `const` or `var` declared without one, to an empty list or map, and to the parameters of a function value, which take their types from the function type that the place expects. A type that is still open at the end of its statement is refused.

### Data, Equal and Ordered

A promise is a property that a type parameter requires of the type it stands for. It is called a bound or a constraint elsewhere. There are three, and each includes the ones before it:

| Promise | Allows on a `T` | A type keeps it when |
| --- | --- | --- |
| `Data` | Use where data is required: an app's state, a `Queue`, JSON | It is a basic type, or a record, choice or collection of types that keep `Data` |
| `Equal` | `==` and `!=`, and use as a key of a `Map` or item of a `Set` | It keeps `Data` and holds no `Float` or `Float32` |
| `Ordered` | `<`, `<=`, `>`, `>=` | It is a whole-number type, `Decimal`, `Text`, or a named type made of one of them |

(`DATA-035`)

The following are not data (`DATA-050`): a function, a `View`, a kind of access, a `Queue`, a value that must be closed, a handle to a value of another language, and any record or choice with a field that is not data.

The promises are also the rules for concrete types. `==` on two records compares their fields and is accepted when the record keeps `Equal`. `<` on two records is always refused. `==` on a `Float` is refused, since two sums that should be equal rarely are.

```console
$ lidra check equal_float.lid
equal_float.lid:3:46: == cannot compare a Float, because two sums that should be equal rarely are. Use near
  fn same(left: Float, right: Float) -> Bool { left == right }
                                               ^
  try: a.near(other: b, within: 0.001)
  module EqualFloat: Show that a Float is not compared with ==.
```

Static rules:

- Code that uses `==` on a `T` without `Equal` or `Ordered`, `<` on a `T` without `Ordered`, or a `T` where data is required without any promise, is refused, with the promise to add (`DATA-033`).
- A call that gives a type which does not keep the promise is refused, with the reason (`DATA-034`).

```console
$ lidra check promise.lid
promise.lid:8:41: == needs to know that every T can be compared
  fn same<T>(left: T, right: T) -> Bool { left == right }
                                          ^
  try: <T: Equal>
  module Promise: Show promises that are missing or broken.
promise.lid:15:3: largest needs a type that < works on, and a Point is a record
    largest(first: Point(x: 1, y: 2), second: Point(x: 3, y: 4))
    ^
  module Promise: Show promises that are missing or broken.
```

Where data is required and a value is not data, the message names the field that is the reason (`DATA-051`):

```console
$ lidra check data.lid
data.lid:8:7: a const outside a function holds only data, and a Job's run is a function
  const first = Job(
        ^
  module Data: Show a const that is not data.
```

### Parts

A type parameter of a function can also require that its type includes a given record: `<T: Dated>`. The function can then read and copy the fields of `Dated` on a `T`. See [Including a record](declarations.md#including-a-record).

### A type parameter that stands for errors

A type parameter that is written after `fails` in the type of a parameter stands for the errors of the function that a call gives, and not for a type (`DATA-041`). A type parameter cannot be used both ways (`DATA-042`). [Generics](declarations.md#generics) has the rules.

## How two types agree

A value is accepted where a type is expected when one of these holds:

1. The two types are the same: the same basic type, the same declared type with types in `< >` that agree in turn, or function types that agree.
2. The value is a number literal that the expected number type can hold.
3. The value's number type widens to the expected one, by the table in [Mixing number types](#mixing-number-types).
4. The value is an error and the expected type is `Error`.

Nothing else is converted. A `T` is not accepted where an `Option<T>` is expected: the value is written `Some(value)`. A record is not accepted where a record that it includes is expected. There are no subtypes.

When the checker refuses a value, its message often shows the call that would make the value fit, after `try:`.

## An example of each kind

```lidra
type Trip {
  from_day: Int
  to_day: Int
  rule in_order "A trip never ends before it starts." { from_day <= to_day }
}

type Percent: Int "A share of 100."
  rule in_range "From 0 to 100." { value >= 0 and value <= 100 }

type Payment = Cash | Card(last4: Text) | Transfer(bank: Text, reference: Text)

type Page<T> {
  items: List<T>
  number: Int
}

type Tree<T> = Leaf | Node(left: Tree<T>, item: T, right: Tree<T>)

error TooFar(days: Int) "{days} days is too long."
```

The file `shapes.lid` in the examples of this page declares these types and uses each one:

```console
$ lidra run shapes.lid
card 4242
North A1
A trip never ends before it starts.
7 days
From 0 to 100.
15%
2 on page 1
node
40 days is too long. By 10.
```

## See also

- [Types](../guide/types.md): the guide to this page
- [Declarations](declarations.md#type-declarations)
- [Expressions](expressions.md)
- [Reusing types](../guide/reusing-types.md)
- [Numbers](../library/numbers.md)
- [How types cross over](../interop/types.md)
