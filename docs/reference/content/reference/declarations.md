---
title: Declarations
summary: The exact form and rules of fn, type, error and const declarations, with parameters, generics, clauses, records, choices and includes.
---

A declaration gives a name to a function, a type, an error or a fixed value. This page defines the declarations that every file can hold. The declarations of an app, `state`, `action` and `view`, are defined in [Apps, actions and views](apps-and-views.md), and `test` and `speed` in [Test declarations](tests.md).

```grammar
Declaration = [ "export" ] ( FunctionDecl | ViewDecl | ImportViewDecl | TypeDecl | ErrorDecl | ConstDecl )
            | ActionDecl | TestDecl | SpeedDecl .
```

Declarations stand after the imports of a file, in any order, each starting a line of its own. A declaration is private to its file unless it starts with `export`. See [Exports](source-files.md#exports).

`var` is a statement and not a declaration of a file. A value that changes lives inside one function, or in the state of an app (`LANG-051`).

```console
$ lidra check bad_consts.lid
bad_consts.lid:3:1: a var lives inside one function. Outside, use const, or a state in an app
  var count = 0
  ^
  module BadConsts: Show consts that are refused.
```

## Function declarations

```grammar
FunctionDecl = [ "recursive" ] "fn" lower_name [ Generics ] "(" [ Params ] ")" [ Result ] Clauses Block .
Params       = Param { "," Param } [ "," ] .
Param        = [ "shared" ] ( lower_name | "_" ) ":" Type [ "=" Expression ] .
Result       = "->" Type .
Block        = "{" { Statement } "}" .
```

`Type` is defined in [Types](types.md), `Statement` in [Statements](statements.md) and `Expression` in [Expressions](expressions.md).

```lidra
export fn price(tea: Decimal, count: Int = 1, gift: Bool = false) -> Decimal
  keeps never_negative
{
  if gift or count < 0 { 0 } else { tea * count }
}
test never_negative: price(2.50, count: -3) == 0

fn price_of(name: Text) -> Decimal fails NoSuchTea {
  teas[name] else fail NoSuchTea(name)
}
test price_of("green") == 2.50
test price_of("mint") fails NoSuchTea("mint")

fn add_line(shared basket: List<Text>, line: Text) { basket = basket.add(line) }

fn main(terminal: system.Terminal) {
  var basket = ["green"]
  add_line(shared basket, line: "black")
  terminal.print("{basket.count} lines")
  terminal.print(
    "{price(2.50)} {price(2.50, count: 3)} {price(2.50, gift: true)}",
  )
  match price_of("mint") {
    found => terminal.print("{found}")
    NoSuchTea as problem => terminal.print(problem.message)
  }
}
```

```console
$ lidra run prices.lid
2 lines
2.5 7.5 0
There is no tea called mint.
```

Static rules for the declaration as a whole:

- The name starts with a small letter (`LANG-004`).
- No other declaration of the file has the same name. Two functions never share a name, whatever their parameters (`LANG-003`).
- `export`, if present, comes first, then `recursive`.
- The `(` stands on the line of the name, and `->` on the line of the `)`.
- A function can be used above its declaration (`LANG-005`).

```console
$ lidra check twice.lid
twice.lid:5:4: there is already a function called area
  fn area(width: Int, height: Int) -> Int { width * height }
     ^
  module Twice: Show two functions with one name.
```

:::why
Overloading makes a call ambiguous to read: which `area` runs depends on types the reader has to work out. With one function per name, a call names exactly one declaration, and a search for the name finds it.
:::

### Parameters

A parameter has a name and a type. The type is required: the types of a function's parameters and result are never inferred.

Static rules:

- A parameter's name starts with a small letter, or is `_` for a value that the function does not need.
- No two parameters of one function share a name, and a parameter does not repeat a name that is visible in the file (`LANG-003`, `STR-015`).
- Every named parameter is used in the body (`STR-016`).
- A parameter cannot be given a new value, and neither can a part of it, unless it is `shared` (`LANG-050`).

```console
$ lidra check untyped.lid
untyped.lid:3:17: expected :, but found )
  fn double(amount) -> Int { amount * 2 }
                  ^
  module Untyped: Show a parameter without a type.
```

```console
$ lidra check fixed.lid
fixed.lid:4:3: count is a parameter, so it never changes
    count += 1
    ^
  module Fixed: Show a parameter given a new value.
```

When a function is called, each argument is worked out, from left to right, and the parameter stands for that value in the body (`LANG-035`). A value given to a function is the function's own: a later change by the caller does not affect it, and the function cannot change the caller's value (`LANG-053`). How arguments are written and named in a call is defined in [Expressions](expressions.md).

### Default values

A parameter with `= Expression` has a value to use when a call does not give one (`EXPR-075`).

Static rules:

- The value has the parameter's type.
- The value is worked out while building, so it cannot use another parameter (`EXPR-076`).
- Every parameter with a default comes after every parameter without one (`EXPR-076`).
- A `shared` parameter has no default.
- A call that gives such a parameter a value names it: `price(2.50, count: 3)` (`EXPR-072`).

```console
$ lidra check params.lid
params.lid:3:9: width has a value to use when none is given, so it comes after height
  fn area(width: Int = 1, height: Int) -> Int { width * height }
          ^
  module Params: Show parameters that are refused.
params.lid:5:35: the value of depth is worked out while building, so it cannot use side
  fn volume(side: Int, depth: Int = side) -> Int { side * side * depth }
                                    ^
  module Params: Show parameters that are refused.
params.lid:7:30: text is lent by the call, so it has no value to use when none is given
  fn label(shared text: Text = "none") { text = text.uppercase() }
                               ^
  module Params: Show parameters that are refused.
...
```

### Shared parameters

A parameter marked `shared` is lent a variable of the caller for the length of the call. Inside the function, the name can be given a new value as a `var` can (`PTR-001`).

Static rules:

- `shared` is read as this mark only where it stands directly before a parameter's name. Anywhere else it is an ordinary name (`PTR-013`).
- Only a function takes a `shared` parameter. An action, a view and `main` do not.
- The call says `shared` too, before a place that can change: a `var`, a state inside an action, another `shared` parameter, or a field, list position or map key of one (`PTR-003`, `PTR-004`).
- A `shared` parameter is not used by a function value (`PTR-007`).

```console
$ lidra check lent.lid
lent.lid:6:7: basket never changes, so it is a const
    var basket = ["tea"]
        ^
  module Lent: Show a call that does not say shared.
lent.lid:7:12: add_line may change basket, so the call says shared too
    add_line(basket, line: "milk")
             ^
  try: shared basket
  module Lent: Show a call that does not say shared.
```

Run-time behavior:

- When the function returns without an error, the caller's variable holds what the parameter held last (`PTR-002`).
- When the function gives back an error, the caller's variable holds what it held before the call (`PTR-008`).

The function cannot keep the variable after the call. [Pools and references](../guide/pointers.md) explains when to use `shared`.

:::why
In most languages a call can change its arguments without any sign at the call. In Lidra a value never changes behind a name unless the line that passes it says `shared`, so a reader of the caller sees every place where its variables can change.
:::

### The result

A function with `-> Type` gives back a value of that type. A function without it gives nothing back.

Static rules:

- The body is not empty (`LANG-027`).
- The result of a function is the value of the last statement of its body (`LANG-023`). Its type is the result type, or widens to it (`LANG-024`).
- A function without a result type does not end in a value.
- A statement before the last that gives a value which nothing uses is refused (`LANG-025`).
- `return` is for leaving early. A `return` where its value would be the result anyway is refused (`FLOW-041`).

```console
$ lidra check result.lid
result.lid:3:4: nothing does nothing
  fn nothing() -> Int {}
     ^
  module Result: Show results that do not fit.
result.lid:5:15: silent gives an Int, but does not say so
  fn silent() { 1 + 1 }
                ^
  module Result: Show results that do not fit.
result.lid:7:21: wrong should give an Int, but its last line gives a Text
  fn wrong() -> Int { "one" }
                      ^
  module Result: Show results that do not fit.
result.lid:9:32: return is for leaving early, and this is the result anyway
  fn early(amount: Int) -> Int { return amount }
                                 ^
  module Result: Show results that do not fit.
result.lid:12:3: this gives an Int that nothing uses
    amount + 1
    ^
  module Result: Show results that do not fit.
```

### Generics

```grammar
Generics = "<" Generic { "," Generic } ">" .
Generic  = upper_name [ ":" upper_name { "+" upper_name } ] .
```

Names in `< >` after the name of a function or a type are type parameters: each stands for a type that is settled where the function is called or the type is used. [Type parameters](types.md#type-parameters) defines what code can do with one.

```lidra
fn last_or<T>(items: List<T>, fallback: T) -> T { items.last() else fallback }

fn largest<T: Ordered>(items: List<T>) -> T fails Empty {
  var best = items[0] else fail Empty
  for item in items {
    if item > best { best = item }
  }
  best
}

fn each_twice<T, E>(items: List<T>, change: fn(T) -> T fails E) -> List<T>
  fails E
{
  var changed: List<T> = []
  for item in items {
    const once = try change(item)
    changed = changed.add(try change(once))
  }
  changed
}
```

```console
$ lidra run generic.lid
3 none
9
2 8
```

Static rules:

- A type parameter's name starts with a capital. By convention it is one letter.
- No two type parameters of one declaration share a name.
- Each name after `:` is a promise, `Data`, `Equal` or `Ordered`, or the name of a record that the type must include. See [Data, Equal and Ordered](types.md#data-equal-and-ordered) and [Including a record](#including-a-record).
- Only a function can ask for a type that includes a record. A type parameter of a type takes promises only.
- A call does not write types in `< >`. The checker works them out (`DATA-030`, `DATA-032`).

A type parameter that stands after `fails` in the type of a parameter, as `E` does in `each_twice`, stands for errors and not for a type: the errors of whatever function the call gives. Where the same name stands in the function's own `fails` clause, the call can fail with exactly those errors (`DATA-041`). In `main` of the example, `each_twice` is given a function that cannot fail, so that call needs no `try`. Such a parameter cannot also be used as a type (`DATA-042`).

### Clauses

```grammar
Clauses        = [ FailsClause ] [ ExitsClause ] Reasons [ KeepsClause ] [ EndsClause ] [ UntestedClause ] .
Clause         = FailsClause | ExitsClause | Reason | KeepsClause | EndsClause | UntestedClause .
FailsClause    = "fails" ErrorName { "," ErrorName } .
ErrorName      = upper_name [ "." name ] .
ExitsClause    = "exits" Codes { "," Codes } .
Codes          = whole_number [ "to" whole_number ] .
EndsClause     = "ends" plain_text .
UntestedClause = "untested" plain_text .
```

`Reasons` and `KeepsClause` are defined in [Intent declarations](intent.md). Between the parameter list and the block, a function has clauses in this fixed order:

| Order | Clause | Says |
| --- | --- | --- |
| 1 | `fails` | The errors the function can give back |
| 2 | `exits` | The exit codes the function can end the whole program with |
| 3 | `goal`, then `rule` and `choice` | The reasons that stand on the function |
| 4 | `keeps` | The rules and choices at the top of a file that the function upholds |
| 5 | `ends` | Where a recursive function stops |
| 6 | `untested` | Why no test can run the function |

Static rules:

- The clauses come in the order of the table. A clause out of order is refused, with the order.
- `goal`, `rule` and `choice` each start a line of their own. The other clauses may stand on the function's first line or on lines of their own (`LANG-028`).
- When no clause stands on a line of its own, the `{` stands at the end of the first line. When at least one does, the `{` may stand alone on the line after the last clause.

The standard layout writes `fails` and `exits` on the first line where they fit, every other clause on a line of its own, indented by two spaces, and the `{` alone on the next line (`LANG-066`).

```console
$ lidra check clause_order.lid
clause_order.lid:7:3: fails comes before keeps and ends
    fails TooFar
    ^
  module ClauseOrder: Show clauses out of order.
```

Actions and views take the same clauses, except `exits`. See [Apps, actions and views](apps-and-views.md).

### The exits clause

`exits` lists every code that the function can end the whole program with, by itself or through a function it calls (`ACCESS-008`).

```lidra
fn read_config(files: system.Files) -> Text exits 2 {
  match files.read_text("app.txt") {
    text => text
    NoSuchFile | FileError => {
      system.exit(2, saying: "There are no settings.")
    }
  }
}

fn main(terminal: system.Terminal, files: system.Files) exits 2 {
  terminal.print(read_config(files))
}
```

Static rules:

- The list is exact, as that of `fails` is. A code that can be used and is not listed is refused, and so is one that is listed and never used (`ACCESS-009`, `ACCESS-010`).
- The codes of a function belong to each function that calls it too, up to `main`. The first line of `main` therefore shows every code of the program.
- A code is a number from 0 to 125, or a range such as `10 to 12`.
- Where a code is worked out while the program runs, the list needs a range that says what it can be. A code outside that range is a bug (`ACCESS-013`).
- A function that gets a function's value counts that function's codes where the value is made.

An error leaves the caller a choice, and an exit does not. Use `fails` where a caller could do something about the trouble, and `exits` where the program cannot go on.

### The fails clause

A function that can give back an error lists it after `fails`. An `ErrorName` is the name of a declared error, `TooFar`, the error of a rule of a type, `Percent.in_range`, or a type parameter that stands for errors.

Static rules:

- Each name is an error that the file can see.
- The list is exact in both directions. Every error that the body can give back is listed (`ERR-002`), and every error listed is one that the body can give back (`ERR-003`).
- No error is listed twice.
- `Error`, the type of any error, cannot be listed.

```console
$ lidra check fails.lid
fails.lid:7:35: listed lists TooFar, but never gives it back
  fn listed(days: Int) -> Int fails TooFar { days }
                                    ^
  module Fails: Show fails lists that do not match the code.
fails.lid:10:18: unlisted gives back TooFar, but does not list it
    if days > 30 { fail TooFar }
                   ^
  module Fails: Show fails lists that do not match the code.
fails.lid:14:44: doubled lists Closed twice
  fn doubled(days: Int) -> Int fails Closed, Closed {
                                             ^
  module Fails: Show fails lists that do not match the code.
fails.lid:19:32: fails lists exactly which errors, and Error could be any
  fn any(days: Int) -> Int fails Error { days }
                                 ^
  module Fails: Show fails lists that do not match the code.
```

A body gives back an error with `fail`, or by a `try` on a call that can fail. [Evaluation, errors and bugs](evaluation.md) defines both.

:::why
The list is exact so that a call can be handled completely. A `match` on a call must have a branch for each listed error and can have no others, so adding an error to a function makes the checker point at every caller that does not handle it yet.
:::

### Recursive functions and the ends clause

A function that can lead back to itself through its calls is marked `recursive`, and says where it stops.

```lidra
type Sum = Number(value: Decimal) | Both(left: Sum, right: Sum)

recursive fn worth(sum: Sum) -> Decimal
  goal "What a whole sum comes to."
  ends "At a number, which holds no other sum."
{
  match sum {
    Number(value) => value
    Both(left, right) => worth(left) + worth(right)
  }
}
```

Static rules:

- A function that calls itself, directly or through other functions, is marked `recursive`. An unmarked one is refused, and the message suggests a loop (`FLOW-043`).
- A function marked `recursive` does lead back to itself (`FLOW-043`).
- Every circle of calls holds at least one function with an `ends` clause (`FLOW-044`). In a circle of several functions, each is marked `recursive` and one `ends` clause is enough.
- A function with an `ends` clause has a path through its body that ends without calling back into its circle (`FLOW-044`).
- The text after `ends` is not empty.

```console
$ lidra check recursion.lid
recursion.lid:3:4: down calls itself. Use a loop, or mark it recursive if its data is nested
  fn down(count: Int) -> Int {
     ^
  module Recursion: Show functions that call themselves wrongly.
recursion.lid:7:14: nothing says where endless stops calling itself. Add a line such as ends "At zero."
  recursive fn endless(count: Int) -> Int {
               ^
  module Recursion: Show functions that call themselves wrongly.
recursion.lid:11:1: plain is marked recursive, but never calls itself
  recursive fn plain(count: Int) -> Int
  ^
  module Recursion: Show functions that call themselves wrongly.
recursion.lid:17:14: forever says where it ends, but every way through it calls itself again
  recursive fn forever(count: Int) -> Int
               ^
  module Recursion: Show functions that call themselves wrongly.
```

The checker proves that a way out exists, not that the function reaches it. The words after `ends` are the author's statement of why it does, and `lidra intent` lists them (`FLOW-047`).

Run-time behavior: when a function's call to itself is the last thing it does, with no `with` block open, the program runs it as a loop and uses no more call space however often it repeats (`FLOW-046`).

:::why
Recursion that was not meant, such as two helpers that call each other, is a common way for generated code to hang. Requiring the mark makes every recursion a decision, and the `ends` line makes its author say why it terminates.
:::

### The untested clause

`untested "why"` says that no test can run the function, and why. The tool then leaves the function out of its coverage figures and lists it with its reason (`COVER-025`).

Static rules:

- The reason is not empty.
- A function that keeps a rule cannot be `untested`: the rule needs a test, and the test has to run the function.
- A `test fn`, which only tests call, takes no `untested`.
- `untested` comes last.

```lidra
fn greet(terminal: system.Terminal)
  untested "It only prints, and a test of main covers the words."
{
  terminal.print("Sums")
}
```

```console
$ lidra check untested.lid
untested.lid:6:12: price keeps the rule never_negative, so a test has to run it
    untested "It is too simple to test."
             ^
  rule never_negative: A price is never below zero.
  module Untested: Show untested where it is refused.
```

[Coverage and broken lines](../testing/coverage.md) shows how the tool reports it.

### The main function

A function named `main` is where a program starts. It is declared like any function and has rules of its own (`LANG-040`, `LANG-041`, `STR-011`).

Static rules:

- A program has at most one `main`.
- `main` has no result type and no `fails` clause. It handles each error, and it may have an `exits` clause.
- Each parameter of `main` has the type of a kind of access: `system.Terminal`, `system.Screen`, `system.Files`, `system.Network`, `system.Clock`, `system.Random`, `system.Settings`, `system.Programs` or `system.Agents`. No two parameters have the same one.
- No code calls `main`.

```console
$ lidra check mains.lid
mains.lid:3:16: main asks for what the program may touch, and an Int is not that
  fn main(count: Int, terminal: system.Terminal, other: system.Terminal) -> Int {
                 ^
  system has Terminal, Screen, Files, Network, Clock, Random, Settings, Programs and Agents
  module Mains: Show a main that is refused.
mains.lid:3:55: main already asks for a system.Terminal
  fn main(count: Int, terminal: system.Terminal, other: system.Terminal) -> Int {
                                                        ^
  module Mains: Show a main that is refused.
mains.lid:3:75: main gives nothing back. system.exit(2) ends the program with an exit code
  fn main(count: Int, terminal: system.Terminal, other: system.Terminal) -> Int {
                                                                            ^
  module Mains: Show a main that is refused.
mains.lid:9:39: only Lidra itself calls main
  fn again(terminal: system.Terminal) { main(1, terminal, other: terminal) }
                                        ^
  try: move what main does to a function that both can call
  module Mains: Show a main that is refused.
```

Run-time behavior: when the program starts, `main` is called with a value for each kind of access that it asks for. The parameters of `main` are therefore the complete list of what the program can reach outside itself. The program ends with exit code 0 when `main` reaches its end, and with a code of its own where `system.exit` runs.

[Access: what a program can reach](../guide/access.md) explains the model.

## Type declarations

```grammar
TypeDecl = "type" upper_name [ Generics ] [ KeepsClause ] ( RecordBody | ChoiceBody | NamedBody )
         | "type" upper_name [ Generics ] newline Reasons [ KeepsClause ] ( RecordBody | ChoiceBody ) .
```

A type declaration makes a new type, distinct from every other. Its body decides the kind: `{` starts a record, `=` a choice type, and `:` a type made of one other type.

Static rules for every type declaration:

- The name starts with a capital (`LANG-004`), and is not one of the [fixed names](names-and-scopes.md#the-standard-librarys-names) (`VAL-002`).
- A type does not hold itself without end (`DATA-005`). See [Declared types](types.md#declared-types).
- A record or choice type may have reasons on lines of their own after its first line, and a `keeps` clause. With reasons, the `{` or `=` follows them. See [Reasons on a function or a type](intent.md#reasons-on-a-function-or-a-type).
- A type declares no functions of its own. Functions that work on a type are ordinary functions that take it as a parameter.

```lidra
type Trip keeps whole_days {
  from_day: Int
  to_day: Int
  note: Option<Text>
  rule in_order "A trip never ends before it starts." { from_day <= to_day }
  rule short "A trip is at most 30 days." { to_day - from_day <= 30 }
}

type Percent: Int "A share of 100."
  rule in_range "From 0 to 100." { value >= 0 and value <= 100 }

type Payment = Cash | Card(last4: Text) | Transfer(bank: Text, reference: Text)

const weekend = Trip(from_day: 6, to_day: 7, note: None)

const half = Percent(50)
```

### Records

```grammar
RecordBody = "{" { Field | Include } { TypeRule } "}" .
Field      = lower_name ":" Type [ "," ] .
Include    = "include" upper_name [ "," ] .
```

A record has named fields. A value of the record holds one value for each field.

Static rules:

- Fields are separated by commas or by line breaks (`DATA-001`). The standard layout writes one field on a line.
- A field's name starts with a small letter. No two fields of a record share a name.
- A field has no default value. Every place that makes a record gives every field (`DATA-002`).
- A field is not `shared`.
- The rules of a record stand after all of its fields.
- A record may have no fields: `type Unit {}`.
- A field whose value must be closed, such as an open file, is refused. Only a `with` holds such a value.

```console
$ lidra check same_field.lid
same_field.lid:5:3: Order already has a field called buyer
    buyer: Int
    ^
  module SameField: Show two fields with one name.
```

```console
$ lidra check fields.lid
fields.lid:6:16: a field has no value of its own, so that every place that makes a record decides
    count: Int = 1
                 ^
  module Fields: Show fields that are refused.
```

```console
$ lidra check rule_first.lid
rule_first.lid:5:67: expected a rule or }, but found the end of the line
    rule starts "A trip starts on day 1 or later." { from_day >= 1 }
                                                                    ^
  module RuleFirst: Show a field after a rule.
```

Declaring a record also declares how one is made: the type's name is called with the fields as named arguments, in the declared order, `Trip(from_day: 6, to_day: 7, note: None)`. A field is read with a dot, `trip.to_day`. `record.copy(field: value)` gives a record that is equal except for the fields named (`DATA-009`). [Expressions](expressions.md) and [Changing data](../guide/changing-data.md) cover these.

### Rules of a type

```grammar
TypeRule = "rule" lower_name plain_text Block newline .
```

A rule inside a record, or after a named type, is a condition that every value of the type satisfies. Unlike a [rule at the top of a file](intent.md#rules-and-choices), it has a block of code, and the program checks it.

Static rules:

- The rule's name starts with a small letter and is unique among the rules of the type. The reason is not empty.
- The block gives a `Bool`. It can use the fields of the record by name. In a named type, it uses `value`, the underlying value.
- A rule of a type needs no test.

```console
$ lidra check rule_value.lid
rule_value.lid:6:38: a rule holds or not, so it gives a Bool, but this gives an Int
    rule length "A trip has a length." { to_day - from_day }
                                       ^
  module RuleValue: Show a rule that does not give a Bool.
```

A rule named `in_order` on the type `Trip` declares an error named `Trip.in_order`, whose message is the rule's reason. The effects on the rest of the program are:

- Making a value of the type can fail with each of the type's rule errors. The rules run in order, and the making fails with the first that does not hold (`DATA-007`, `TYPE-025`). The call is handled like any call that can fail: with `try` and a `fails` clause, or with a `match`.
- Where every value given is written in the code or is a `const` worked out while building, the checker runs the rules itself. If one does not hold, the checker refuses the program. Otherwise the making cannot fail and needs no handling (`DATA-008`, `TYPE-026`).
- `copy` on a record with rules runs the rules, and can fail in the same way (`DATA-009`).
- A part of a record with rules cannot be given a new value with `=`, since that would skip the rules. The checker suggests `copy` (`DATA-010`).

```lidra
fn planned(from_day: Int, to_day: Int) -> Text {
  match Trip(from_day, to_day, note: Some("planned")) {
    trip => "{trip.to_day - trip.from_day} days"
    Trip.in_order as problem => problem.message
    Trip.short as problem => problem.message
  }
}

fn longer(trip: Trip, by: Int) -> Trip fails Trip.in_order, Trip.short {
  try trip.copy(to_day: trip.to_day + by)
}
```

```console
$ lidra run trips.lid
A trip never ends before it starts.
A trip is at most 30 days.
4 days
A trip is at most 30 days.
50
card ending 4242
North, A1
```

In that file, `const weekend = Trip(from_day: 6, to_day: 7, note: None)` needs no handling, because the checker ran both rules while building. A value known while building that breaks a rule is refused:

```console
$ lidra check broken_const.lid
broken_const.lid:6:14: this breaks rule in_range of Percent: From 0 to 100.
  const full = Percent(150)
               ^
  module BrokenConst: Show a value that breaks a rule while building.
```

```console
$ lidra check part.lid
part.lid:11:3: a Trip has rules, so a part of it cannot be changed alone
    moved.to_day += 1
    ^
  try: moved = try moved.copy(to_day: 1)
  module Part: Show a change to a part of a record that has rules.
```

:::why
A rule in a type is checked where values are made, so a value of the type that breaks the rule cannot exist anywhere in the program. Code that receives a `Percent` never has to check the range again.
:::

### Including a record

A record can include another record. It then has the fields of the included record, at that place and in their order, and its rules (`REUSE-001`). The included record is called a part.

```lidra
type Dated {
  made: Int
  changed: Option<Int>
  rule in_order "Nothing changes before it is made." {
    (changed else made) >= made
  }
}

type Invoice {
  include Dated
  total: Decimal
  rule not_negative "An invoice is never below zero." { total >= 0 }
}

fn age<T: Dated>(item: T, today: Int) -> Int { today - item.made }

fn touch<T: Dated>(item: T, today: Int) -> T fails T {
  try item.copy(changed: Some(today))
}
```

```console
$ lidra run dated.lid
4
Nothing changes before it is made.
```

Static rules:

- `include` is followed, on the same line, by the name of a record. Where it is followed by `:`, `include` is the name of a field (`REUSE-008`).
- The part is a record that the file declares or imports. It may include parts itself (`REUSE-002`). It is not a choice type, not a record with type parameters, and not the record itself, directly or through others (`REUSE-004`).
- No field has the same name in two parts, or in a part and the record (`REUSE-003`). No rule has the same name twice either (`REUSE-006`).

Including is not subtyping. An `Invoice` is not accepted where a `Dated` is expected (`REUSE-015`). A function that should work on everything that includes `Dated` takes a type parameter with that part:

- `<T: Dated>` on a function lets it read and copy the fields of `Dated` on a `T`. `<T: Dated + Addressed>` asks for both parts (`REUSE-010`).
- `copy` on a `T` gives a `T`, with every other field as it was (`REUSE-012`).
- After `fails`, such a `T` stands for the rules that the type given can break. A function that copies a `T` uses `try` and lists `fails T`, or handles the errors (`REUSE-013`, `REUSE-014`).

Run-time behavior: when a record with parts is made or copied, the rules of its parts run before its own, in order. The first that does not hold fails with the error `Record.rule`, named after the record being made and not after the part (`REUSE-005`). In the example, the broken rule of `Dated` is reported as `Invoice.in_order`.

```console
$ lidra check includes.lid
includes.lid:11:3: Invoice has two fields called made, from Dated and its own
    made: Text
    ^
  module Includes: Show includes that are refused.
includes.lid:15:11: only a record can be included, and Payment is a type with cases
    include Payment
            ^
  module Includes: Show includes that are refused.
includes.lid:16:11: Receipt includes itself
    include Receipt
            ^
  module Includes: Show includes that are refused.
includes.lid:21:39: age needs a Dated for item, but got an Invoice
  fn old(invoice: Invoice) -> Int { age(invoice) }
                                        ^
  try: fn age<T: Dated>(item: T), which takes whatever includes Dated
  module Includes: Show includes that are refused.
```

:::why
Lidra has no inheritance. With inheritance, a type can replace what its parent does, so a call does not show which code runs. With `include`, nothing is replaced: fields and rules are added, each type can be read in one place, and a function says in its signature that it works on a part.
:::

### Records that look alike

When two records of a program have three or more fields of the same names and types that no part gives them, `lidra check` warns, names both records and the fields, and carries on (`REUSE-020`).

```console
$ lidra check alike.lid
alike.lid:9:6: warning: Person and Pet both have name, born and city. Put them in a type and include it
  type Pet {
       ^
  or, if they only look alike, say so with a choice under the module line, and keeps with its name after the type's name
  module Alike: Show two records that write the same fields.
OK: 1 module, 1 function, 1 test (unchanged)
```

The warning has two answers. Put the shared fields in a record and include it, or, where the two only look alike, record that decision: write a `choice` under the `module` line and name it in a `keeps` clause on one of the two types, as in `type Pet keeps apart {`.

### Choice types

```grammar
ChoiceBody = "=" [ "|" ] Case { "|" Case } .
Case       = upper_name [ "(" Params ")" ] .
```

A choice type has cases. A value of the type is exactly one of them, with that case's fields (`DATA-003`). Other languages call this a sum type, a tagged union or an enum.

Static rules:

- A case's name starts with a capital. No two cases of one type share a name.
- A case with fields lists them in parentheses, as parameters are written: a name and a type each. A case without fields has no parentheses.
- A field of a case has no default and is not `shared`.
- A `|` may stand before the first case.
- Two types may have a case of the same name. See [Cases](names-and-scopes.md#cases).

```console
$ lidra check same_case.lid
same_case.lid:3:43: Payment already has a case called Cash
  type Payment = Cash | Card(last4: Text) | Cash
                                            ^
  module SameCase: Show two cases with one name.
```

```console
$ lidra check cases.lid
cases.lid:3:30: Card holds nothing, so it needs no parentheses
  type Payment = Cash | Cash | Card()
                               ^
  module Cases: Show cases that are refused.
```

A case without fields is a value by its name alone: `Cash`. A case with fields is made like a call: `Card("4242")`, `Transfer(bank: "North", reference: "A1")`. A value of a choice type is taken apart with `match` or `is`, and a `match` must cover every case. [Patterns](patterns.md) defines that.

A choice type takes no rules of its own. A rule about the fields of a case belongs in the type of those fields.

### Named types

```grammar
NamedBody = ":" Type [ plain_text ] newline Choices { TypeRule } .
```

`type Percent: Int "A share of 100."` makes a type whose values each hold one `Int`, under a name of their own. Other languages call this a newtype. The text is the reason for the type, its goal.

Static rules:

- The reason, where given, is not empty. It stands on the first line. A `goal` line under a named type is refused.
- `choice` lines may follow the first line, then rules with blocks. See [Rules of a type](#rules-of-a-type).
- A named type is distinct from the type it is made of and from every other type made of it (`TYPE-022`).

A value is made by calling the type's name with one value, `Percent(50)`, and the underlying value is read as `.value`. A named type made of a whole-number type, `Decimal` or `Text` keeps `Ordered`, so its values can be compared with `<`.

Named types are how a program tells apart values that have the same representation and different meanings: an order's number and a customer's, seconds and minutes. The standard library's `Duration` and `Time` are named types made of `Decimal`.

### Types with type parameters

A record or a choice type can have type parameters (`DATA-006`):

```lidra
type Page<T> {
  items: List<T>
  number: Int
}

type Tree<T> = Leaf | Node(left: Tree<T>, item: T, right: Tree<T>)
```

Each use of the type says what it holds, `Page<Text>`, unless the checker can work it out, as it does for `Page(items: ["a", "b"], number: 1)`. A record with type parameters cannot be included in another.

### Types of another language

A typings file can declare a type with no body: a value of a library in another language that the program holds only by a handle, with an optional `freed by` that names the function which releases it. These forms exist only in typings files. See [Typings files](../interop/typings.md) and [Classes and callbacks](../interop/classes-and-callbacks.md).

## Error declarations

```grammar
ErrorDecl = "error" upper_name [ "(" Params ")" ] text .
```

An error declaration makes an error: a kind of value that a function can give back in place of its result. It has a name, optional fields, and words.

```lidra
error TooFar(days: Int, limit: Int) "{days} days is {days - limit} too many."

error Closed "The desk is closed."

fn checked(days: Int) -> Int fails TooFar, Closed {
  if days > 30 { fail TooFar(days, limit: 30) }
  if days < 0 { fail Closed }
  days
}
test checked(31) fails TooFar(days: 31, limit: 30)
test checked(3) == 3
```

Static rules:

- The name starts with a capital (`LANG-004`).
- The words follow on the same line and are not empty. They may insert the error's fields, and expressions made of them, in braces. No other name is visible there.
- Fields are written as parameters are. No two share a name, and none has a default or is `shared`.
- No field is named `message`. Every error has a `message` already: its words, with the fields filled in.
- An error holds only data (`DATA-051`).

```console
$ lidra check bad_errors.lid
bad_errors.lid:3:12: every error already has a message, which holds its words
  error Lost(message: Text) "Something was lost."
             ^
  module BadErrors: Show errors that are refused.
bad_errors.lid:5:13: error Quiet does not say what went wrong
  error Quiet ""
              ^
  module BadErrors: Show errors that are refused.
bad_errors.lid:7:7: an error holds only data, and a function is not data
  error Stuck(retry: fn() -> Int) "It is stuck."
        ^
  module BadErrors: Show errors that are refused.
bad_errors.lid:9:49: nothing here is called limit
  error Far(days: Int) "{days} days is more than {limit}."
                                                  ^
  module BadErrors: Show errors that are refused.
```

An error is made like a record, `TooFar(days: 45, limit: 30)`, and is an ordinary value: it can be given a name, compared and passed on. Its fields are read with a dot, and `message` gives its words. The name of an error is a type, and every error is accepted where the type `Error` is expected. See [Error](types.md#error).

```console
$ lidra run errors.lid
45: 45 days is 15 too many.
The desk is closed.
```

Making an error does not give it back. `fail` does that, and only in a function that lists the error. [Evaluation, errors and bugs](evaluation.md) defines `fail`, `try` and how a `match` handles each error.

## Const declarations

```grammar
ConstDecl = "const" lower_name [ ":" Type ] "=" Expression newline Choices .
```

A `const` declaration of a file gives a name to a value that is fixed before the program starts.

```lidra
const vat = 0.2

const prices: Map<Text, Decimal> = ["green": 2.50, "black": 2.00]

const with_vat = prices.values().map(fn(price) { price * (1 + vat) })

const dearest = with_vat.largest() else 0
  choice largest "The dearest tea sets the deposit. The average lost: it changes too often."
```

```console
$ lidra run consts.lid
2 teas, deposit 3
```

Static rules:

- The name starts with a small letter (`LANG-004`).
- Without a type, the `const` has the type of its value. With one, the value has that type or widens to it.
- The value holds only data: no function, no access, no value of a library (`DATA-051`).
- The value can use other `const` values of the program and call its functions. It cannot depend on itself.
- A `const`, and any part of it, is never given a new value (`LANG-050`).
- `choice` lines may stand under it. It takes no `goal` and no `rule`. See [Choices on a value](intent.md#choices-on-a-value).

Evaluation: the tool works out every `const` of a file while building, and the built program holds the result and does not work it out again (`LANG-054`).

- If working out the value stops with an error or a bug, the build fails with it (`LANG-055`).
- If it takes more than ten million loop turns and calls together, the build fails (`STR-030`).

```console
$ lidra check bad_consts2.lid
bad_consts2.lid:3:21: limit holds a Text, but this gives an Int
  const limit: Text = 30
                      ^
  module BadConsts2: Show consts that are refused.
bad_consts2.lid:7:7: a const outside a function holds only data, and a function is not data
  const job = fn() { 1 }
        ^
  module BadConsts2: Show consts that are refused.
bad_consts2.lid:10:3: limit is a const, so it never changes
    limit = "40"
    ^
  module BadConsts2: Show consts that are refused.
```

```console
$ lidra check divide.lid
divide.lid:3:7: share cannot be worked out: Can't divide by 0.
  const share = 10.quotient(0)
        ^
  module Divide: Show a const that cannot be worked out.
```

```console
$ lidra check slow.lid
slow.lid:9:7: big cannot be worked out: it takes more than ten million turns and calls
  const big = count_to(20_000_000)
        ^
  module Slow: Show a const that takes too long to work out.
```

:::planned
A `const` of a file that reaches a library of another language is meant to be refused (`LANG-056`). Lidra 0.2.0 does not enforce this.
:::

A `const` inside a block is a statement, not a declaration: it is worked out when the program reaches it, and it may hold any value. See [Statements](statements.md).

:::why
Lidra has no global variables. A value of a file never changes, so a function's result depends only on its arguments and on what it is handed through an access. That is what lets the tool decide which tests a change can affect, and lets several tasks read the same value safely.
:::

## See also

- [Functions and calls](../guide/functions.md) and [Types](../guide/types.md): the guides to this page
- [Types](types.md)
- [Intent declarations](intent.md)
- [Apps, actions and views](apps-and-views.md)
- [Expressions](expressions.md)
- [Evaluation, errors and bugs](evaluation.md)
