---
title: Apps, actions and views
summary: The grammar and rules of the app line, state, actions, the Action type, views, a view's own state and actions, and views imported from JavaScript.
---

An app is a program that remembers. A file declares at most one app, in place of its
`module` line. The app's memory is its state, only an action changes state, and a view says
what to show for a given state. This page specifies the declarations. The elements that a
view shows (`Words`, `Button`, `Column` and the rest) are part of the standard library and
are described under [Screens](../screens/overview.md).

## The app line

```grammar
AppLine = "app" upper_name [ "in" upper_name ] [ "on" Places ] [ plain_text ] newline
          { Reason } { StateDecl } .
Places  = Place { "," Place } .
Place   = "page" | "window" | "native" "window" | "terminal" | "phone" .
```

The `app` line stands where a `module` line would: at the start of the file (see
[Source files](../reference/source-files.md)). The first name is the app's name, and the
text is its goal. The name after `in` is a larger module that the app is part of, as on a
[module line](../reference/source-files.md#the-module-line). The whole line, up to the end
of its text, is on one line. The app's rules and choices follow it, and then its states. A
`choice` after a `state` belongs to that state.

Static rules:

- The app's name starts with a capital, and the file is named after it: `Piggy` lives in
  `piggy.lid`.
- The line has a text, a name after `in`, or both (`LANG-010`).
- An app has at least one `state`. A file that remembers nothing is a module (`APP-005`).
- `on` and what follows it belong only to an app. Each place is one of the five in the
  grammar. `native window` is two words and one place.
- The words `on`, `page`, `window`, `native`, `terminal` and `phone` are not reserved. They
  have this meaning only on the app line.

The places after `on` are the places where the app is able to run. Naming one makes the
checker reject anything the app uses that the place cannot show, and the first one listed
is where `lidra run` opens the app. An app that names no place can run wherever its views
can be shown. [Where a program runs](../platforms/overview.md) specifies how a place is
chosen.

The app's name is also a type: a record with one field for each state, in the order
declared. A function, a view or a test reads the app's state through a value of that type,
and nothing else can read it (`APP-004`).

```lidra
app Counter "Count up."
  state count: Int = 0

action more(by: Int) { count += by }

fn twice() -> List<Action> { [more(1), more(1)] }

fn label(counter: Counter) -> Text { "Count: {counter.count}" }

test twice() == [more(1), more(1)]
test after [more(1), more(2)] count == 3
test label(Counter(count: 3)) == "Count: 3"
```

The checker refuses an app with no state:

```text
x.lid:1:1: an app remembers something, so it needs a state. Without one, use module
  app X "Try it."
  ^
  app X: Try it.
```

and a place it does not know:

```text
x.lid:1:20: there is no layer called moon. An app runs on page, terminal, window, phone or native window
  app X on terminal, moon "Try it."
                     ^
  app X: Try it.
```

## State

```grammar
StateDecl = "state" lower_name ":" Type "=" Expression newline Choices .
```

`Choices` is defined in [Intent declarations](../reference/intent.md): zero or more
`choice` lines that say why the state is what it is.

A state line declares one named part of what the app, or a view, remembers. It stands in
one of two places:

- Straight after the app line, where it declares state of the app. By convention it is
  indented two spaces. The indentation carries no meaning.
- As one of the first lines of a view's body, where it declares the view's own state (see
  [A view's own state and actions](#a-views-own-state-and-actions)).

Static rules:

- The type and the starting value are both required, and the value has that type
  (`APP-002`).
- The type is data: it holds no function, no `View`, and no access such as `system.Terminal`
  (`APP-005`).
- The starting value cannot fail, and for a view's state it is worked out while the program
  is built, so it cannot use the view's inputs (`VIEW-102`).
- Inside an action, the state's name is a variable. Everywhere else in the app's file, the
  bare name of a state of the app is refused: read it through a parameter of the app's type.
- A state takes `choice` lines, and no `goal` or `rule`. A rule about a value belongs in its
  type.

```text
counter.lid:6:14: only an action can change count
  fn reset() { count = 0 }
               ^
```

```text
counter.lid:6:31: count is state, so a function sees it only through a parameter of type Counter
  fn label() -> Text { "Count: {count}" }
                                ^
```

:::why
State that only actions change can be saved, replayed, tested and rolled back, because
every change has a name and its values. A function that reads state only through a
parameter is an ordinary function that a test can call with any state.
:::

## Actions

```grammar
ActionDecl = "action" lower_name "(" [ Params ] ")" [ Result ] Clauses Block .
```

`Params`, `Result`, `Clauses` and `Block` are defined in
[Declarations](../reference/declarations.md). An action is written like a function, with
the word `action` in place of `fn`. An action of the app is a declaration of the file. An
action of a view stands inside the view.

Static rules for an action of the app:

- The file declares an app, not a module (`APP-014`).
- It has no result: no `->`, and its last statement gives no value (`APP-013`).
- Each parameter's type is data. An action is not handed access.
- In its body, each state of the app is a variable: `=`, `+=`, `-=`, `*=` and `/=` may
  change it or a part of it. See [Assignment](../reference/statements.md#assignment).
- It does not run another action. Writing another action with its values inside an action
  is refused.
- It may list errors after `fails`, and use `try`, `fail`, `match`, loops and local names
  like any function.
- It belongs to its app, so `export` before it is refused.

```text
x.lid:4:15: an action changes state and gives nothing back
  action a() -> Int { count }
                ^
```

```text
x.lid:6:14: an action cannot call another action: a
  action b() { a() }
               ^
```

### Action values

Writing an action's name with its values, as in `more(1)`, does not run it. The expression
has the type `Action`: a value that holds the action's name and its values (`APP-012`).
Arguments are named by the rules for any call (see
[Calls](../reference/expressions.md#calls)).

- An `Action` is run by what the program hands it to: `terminal.run`, `screen.run`, an
  element such as `Button(press:)`, or a test with `after`.
- Two `Action` values are equal when they name the same action with equal values
  (`LANG-042`).
- An action's name alone, without parentheses, is accepted where a function type is
  expected, as a function from the action's values to an `Action` (`VIEW-021`).
- An `Action` that a statement leaves unused is refused, like any unused value.

### Running an action

When an action runs, it works on a copy of the state as it was.

1. If the action ends without an error, the state takes the values the action gave it
   (`APP-010`).
2. If the action gives back an error, or meets a bug, the state is what it was before the
   action began, including changes the action made before it failed (`APP-011`, `ERR-010`).

An app runs its actions one at a time, in the order they arrive (`TOG-042`).
[Evaluation, errors and bugs](../reference/evaluation.md#when-an-action-fails) says what
the program reports in each case.

The following app is run with the lines `put 5`, `take 9`, `break`, `hello` and `put 1`.

```lidra
app Piggy "Keep count of pocket money."
  rule no_debt "Taking out more than there is changes nothing."
  state saved: Decimal = 0
  state moves: Int = 0

error NotEnough(saved: Decimal) "There is only {saved}."
error NotUnderstood "Type: put <amount>, take <amount> or break."

action put(amount: Decimal) {
  saved += amount
  moves += 1
}

action take(amount: Decimal) fails NotEnough
  keeps no_debt
{
  moves += 1
  if amount > saved { fail NotEnough(saved) }
  saved -= amount
}

action smash() {
  saved = 0
  moves += 1
  if moves > 0 { bug "A piggy bank is never smashed." }
}

fn read(line: Text) -> Action fails NotUnderstood {
  match line {
    "put {amount}" => put(try number(amount))
    "take {amount}" => take(try number(amount))
    "break" => smash()
    _ => fail NotUnderstood
  }
}

fn number(text: Text) -> Decimal fails NotUnderstood {
  match Decimal(text) {
    amount => amount
    NotANumber => fail NotUnderstood
  }
}

fn show(piggy: Piggy) -> Text { "Saved: {piggy.saved} in {piggy.moves} moves" }

fn main(terminal: system.Terminal) { terminal.run(read, show) }

test after [put(5), take(2)] saved == 3
test no_debt: typing ["put 5", "take 9"] shows [
  "Saved: 5 in 1 moves",
  "There is only 5.",
]
```

```console
$ lidra run piggy.lid < session.txt
Saved: 5 in 1 moves
There is only 5.
piggy.lid:25:18: A piggy bank is never smashed.
  app Piggy: Keep count of pocket money.
Type: put <amount>, take <amount> or break.
Saved: 6 in 2 moves
```

`take 9` added one to `moves` and then failed, and `break` set `saved` to 0 and then met a
bug. Neither change is in the state that the last line shows.

## Views

```grammar
ViewDecl      = "view" upper_name [ Generics ] "(" [ Params ] ")" Clauses ViewBody .
ViewBody      = "{" { StateDecl } { ActionDecl newline } { ViewStatement } "}" .
ViewStatement = ViewElement | Statement .
ViewElement   = Expression [ "keyed" Expression ] [ Block ] .
```

A view is declared wherever a function may be, and takes `export`. Using a view with its
values, as in `Words("Hello")`, gives a value of type `View` (`VIEW-004`). A view's body is
a list of statements, and the view shows what its statements give, in order, as one `View`
(`VIEW-006`). The same holds for every block inside the body that is not the body of a
function value.

Static rules for the declaration:

- The name starts with a capital (`VIEW-002`).
- A view has no `->` and cannot fail: a `fails` clause is refused. It may have `goal`,
  `rule`, `choice` and `keeps` lines like a function.
- Each parameter is data, a `View`, or a function from data to data or to an `Action` that
  lists no errors (`VIEW-003`).
- A view does not show itself, directly or through other views (`VIEW-011`).
- A view reads the app's state only through an input of the app's type (`VIEW-012`).
- `View` is not data. A function cannot give back a `View`, and a state cannot hold one
  (`VIEW-005`).

Static rules for the body:

- A statement of a view is a `const`, an `if`, a `match`, a `for`, or an expression that
  gives a `View`. An expression that gives anything else is refused as unused
  (`VIEW-007`).
- `var`, `while`, `return`, `break`, `continue`, `try`, `fail`, `with` and `together` are
  refused in a view, outside a function value. That work belongs in a function that the
  view calls (`VIEW-008`).
- A `for` in a view ends its first line with `keyed` and a value that can be compared with
  `==`. The value tells one turn's elements from another's, so that each keeps what it owns
  when the list changes (`VIEW-030`). Two turns of one `for` that give equal keys are a bug
  at run time (`VIEW-032`).
- An `if` with no `else` shows nothing when its condition does not hold (`VIEW-013`).
- A body that shows nothing is refused.

### Children and keys

Where a view's last parameter has the type `View`, the block after a use of that view is
that parameter's value (`VIEW-009`). `Column`, `Row` and `Page` are declared this way, and
so can your own views be.

- The block is not given inside the parentheses. `Column(inside: Words("a"))` is refused.
- A view that is given nothing but its block is written without parentheses: `Column { ... }`,
  not `Column() { ... }` (`VIEW-010`).
- A block follows only a statement of a view. `const row = Column { ... }` is refused,
  because a block after an expression has this meaning only as a view's own statement.
- Parameters that have a value to use when none is given may stand before the `View`
  parameter.

`keyed` and a value may follow a use of a view, before its block. The screen then treats
that view under a different key as another one, with its own state (`VIEW-035`). `keyed`
stands nowhere else (`VIEW-031`).

```lidra
app Tally "Count visitors by name."
  state count: Int = 0
  state names: List<Text> = []

action add(name: Text) {
  count += 1
  names = names.add(name)
}

view Card(title: Text, body: View) {
  Column {
    Words(title)
    body
  }
}

view Front(tally: Tally) {
  state open: Bool = false
  state typed: Text = ""
  action flip() { open = not open }
  action keep(text: Text) { typed = text }
  action send() -> Action {
    const name = typed
    typed = ""
    add(name)
  }

  const shown = "Count: {tally.count}"
  Card(title: "Visitors") {
    Words(shown)
    Field(label: "Name", text: typed, change: Some(keep), enter: Some(send()))
    Button(label: "Names", press: flip())
    if open {
      for name in tally.names keyed name { Words(name) }
    }
  }
}

fn main(screen: system.Screen) { screen.run(Front) }

test after [add("Ann")] count == 1
test doing [
  Type(into: "Name", text: "Bo"),
  Enter("Name"),
  Press("Names"),
] shows ["Count: 1", "Bo"]
```

```console
$ lidra draw tally.lid --columns 40 --rows 6
Visitors
Count: 0
Name
▸
[ Names ]
```

A `for` without `keyed` is refused:

```text
tally.lid:8:15: a for in a view ends with keyed, so that each line keeps its own memory
    for name in tally.names { Words(name) }
                ^
  try: for name in tally.names keyed name
```

### A view's own state and actions

A view may remember things that are not the app's business, such as whether a list is open
or what has been typed so far. Its `state` lines come first in its body, then its `action`
lines, then everything else (`VIEW-100`). A `state` or `action` after another kind of
statement, or inside a block of the view, is refused (`VIEW-101`).

```text
x.lid:8:3: a view's state goes at the top of the view, before what it shows
    state open: Bool = false
    ^
```

Rules for a view's state:

- Its type is data, and its starting value is known while building.
- Its name, and each action's name, differs from every other name usable in the view
  (`VIEW-103`).
- Among the view's statements and in function values there, it is a fixed value. Only the
  view's own actions give it a new value (`VIEW-111`).
- It is not known outside its view (`VIEW-110`).

Rules for a view's action:

- It gives its own view's states new values and reads the view's inputs. It does not change
  a state of the app or of another view (`VIEW-104`, `VIEW-105`).
- It cannot fail: no `fails` clause, no `try`, no `fail`. It is not given access.
- It may have the result type `Action` or `Option<Action>`, and no other. The action it
  gives back runs in the same step, after it (`VIEW-106`, `VIEW-108`). This is how a view
  hands what it gathered to the app, as `send` does above.
- It does not give back an action of its own view (`VIEW-107`).

Written with its values among the view's statements, a view's action makes an `Action`
bound to that view's place on the screen and changes nothing (`VIEW-109`). If such an
`Action` arrives when its view is no longer shown, the screen drops it (`VIEW-118`).

At run time, a view keeps its state for as long as it is shown at the same place: the same
statement of the same view, reached through the same statements and keys (`VIEW-033`). A
view that is new starts from its starting values, and a view that is no longer shown loses
its state (`VIEW-034`, `VIEW-112`). An error or a bug in a step leaves every view's state
as it was, as it leaves the app's (`VIEW-051`, `VIEW-052`).

## Views drawn by JavaScript

```grammar
ImportViewDecl = "import" "view" upper_name "(" [ Params ] ")" "from" "file" plain_text
                 "for" upper_name newline
                 { DeviceLine } .
DeviceLine     = "device" plain_text text newline .
```

An `import view` declares a view whose body is a JavaScript file. It stands among the
file's declarations, not among its imports, and takes `export`. The name after `for` is the
goal that the view serves. Each `device` line is indented under the declaration and gives
the browser's name for a device, then the reason the view needs it.

Static rules:

- The view has an input `label` of type `Text`, which assistive technology reads
  (`BRING-002`).
- Every other input is data, or a function from one value of data to an `Action`.
- The file exists beside the program and exports a function `view` (`BRING-003`).
- Each device name is one a browser has (`BRING-010`).
- Besides its declared inputs, a use of the view accepts `look` (`BRING-001`).

```lidra
app Door "Show who is at the door."
  state seen: Int = 0

action saw(count: Int) { seen = count }

import view Eye(
  label: Text,
  back: Bool,
  tell: fn(Int) -> Action,
) from file "eye.js"
  device "camera" "It shows the door."

view Front(door: Door) {
  Column {
    Words("Seen: {door.seen}")
    Eye(label: "Door camera", back: false, tell: saw)
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
```

```text
door.lid:6:13: Eye needs an input label: Text, which tells people who cannot see it what it is
  import view Eye(back: Bool) from file "eye.js"
              ^
```

```text
door.lid:7:10: no browser has a device called teleporter
    device "teleporter" "It moves the door."
           ^
  it has camera, microphone, geolocation, accelerometer, gyroscope, magnetometer, bluetooth, usb, serial, hid, midi, gamepad, display-capture, xr-spatial-tracking
```

A view drawn by JavaScript runs only where there is a browser page.
[Views drawn by JavaScript](../screens/javascript-views.md) describes the file and what it
is called with.

## See also

- [Apps: state and actions](../guide/apps.md)
- [Views](../screens/views.md)
- [A view's own state](../screens/view-state.md)
- [Statements](../reference/statements.md)
- [Test declarations](../reference/tests.md)
- [Evaluation, errors and bugs](../reference/evaluation.md)
