---
title: Views
summary: How to write a view, what its lines may hold, how views take inputs and children, and why a loop in a view is keyed.
---

A `view` says what to show for the values it is given. It is the only way to put something on a screen: the elements of the standard library are views, and your own views are built from them and from each other. A view reads its inputs and changes nothing. This page covers how a view is written, what it may take, and how the screen tells one row from another. For the formal rules see [Apps, actions and views](../reference/apps-and-views.md).

## A view

```lidra
action choose(id: Int) { chosen = Some(id) }

view Front(studio: Studio) {
  const count = studio.names.count
  Page(title: "Studio") {
    Column(gap: Small) {
      Words("{count} people")
      for name in studio.names keyed name.id {
        Row(gap: Small) {
          Button(label: name.text, press: choose(name.id))
          match name.role {
            Lead => Words("leads", tone: Strong)
            Member => Words("member")
            Guest => Words("guest", tone: Quiet)
          }
          if studio.chosen == Some(name.id) { Words("chosen") }
        }
      }
    }
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
```

The file `studio.lid` holds this view with its app, and draws like this:

```console
$ lidra draw studio.lid --rows 6 --columns 40
  Studio

  2 people
  [ Ada ] leads
  [ Grace ] guest
```

A view's name starts with a capital letter. Using a view with its values, as in `Words("leads", tone: Strong)`, gives a value of type `View`.

Every line of a view that gives a `View` is shown, in the order written. The body is not a sequence of commands that build a screen. It is a list of what is there.

## What a view's lines may be

| Line | Meaning |
| --- | --- |
| A use of a view or an element | That view is shown here |
| `if`, with or without `else` | Shows the lines of the branch that holds. With no `else` and a condition that does not hold, nothing is shown |
| `match` | Shows the lines of the arm that fits |
| `for ... keyed ...` | Shows its lines once for each item |
| `const` | Names a value for the lines after it |
| `state` and `action`, first in the body | The view's own state. See [A view's own state](view-state.md) |

Everything else belongs in a function, which the view may call: `var`, `while`, `return`, `break`, `continue`, `try`, `fail`, `with` and `together`.

```lidra
view Front(wrong: Wrong) {
  var total = 0
  for name in wrong.names keyed name { total += 1 }
  Words("{total}")
}
```

```console
$ lidra check wrong.lid
wrong.lid:5:3: a view says what to show, so a var belongs in a function
    var total = 0
    ^
  app Wrong: Show what the checker refuses.
```

A line that gives a value which is not a `View` is refused as unused, because it would show nothing:

```lidra
view Front(wrong: Wrong) {
  wrong.names.count
  Words("hello")
}
```

```console
$ lidra check wrong.lid
wrong.lid:5:3: this gives an Int that nothing uses
    wrong.names.count
    ^
  app Wrong: Show what the checker refuses.
```

:::why
A view that could loop, assign and return early would be a program that builds a screen, and the screen could only be understood by running it. A view that is a list of what is shown can be read top to bottom, compared with the last one, and worked out again only where its inputs changed.
:::

## Inputs

A view's inputs alone decide what it shows. An input is one of three things:

- data, such as a `Text`, a record or the app itself
- a `View`
- a function that takes data and gives data or an `Action`, and lists no errors

A view cannot be given an access such as `system.Files` or `system.Screen`, so it cannot read a file or the clock while it is worked out:

```console
$ lidra check wrong.lid
wrong.lid:5:11: screen is a system.Screen, and a view is given only data, a View, or a function from data to data or an Action
```

Only the view given to `screen.run` has to take the whole app. Give the views below it the part they show, as `Names(title: "To do", names: board.todo)` does. A view with narrow inputs is skipped more often, as [Only what changed is worked out](#only-what-changed-is-worked-out) explains.

### Actions as inputs

An action written with its values, `choose(name.id)`, makes an `Action` and runs nothing. An element sends it when the person acts. Elements that hand something over take a function in place of an `Action`: a `Field` gives the typed text to a `fn(Text) -> Action`.

An action's name alone is such a function. For an action `add(name: Text)`, the name `add` fits `fn(Text) -> Action`. A function value works too, and can fix some of the values:

```lidra
view Front(guests: Guests) {
  Page(title: "Guests") {
    Column(gap: Medium) {
      AddName(send: add)
      for name in guests.names keyed name { Words(name) }
    }
  }
}
```

`AddName` knows nothing about guests. It is handed `send` and calls it with the text. The same view can add a guest in one place and a task in another.

## Views inside views

A view can use any other view. If its last parameter is a `View`, a use of the view takes that parameter as a block, the way `Column` and `Row` do:

```lidra
view Card(title: Text, inside: View) {
  Column(gap: Small, look: [Fill(Panel), Pad(Medium), Corner(12)]) {
    Words(title, tone: Strong)
    inside
  }
}

view Front(town: Town) {
  Page(title: "Town") {
    Card(title: "Map") {
      Card(title: "Chosen") {
        Words(town.chosen)
      }
    }
  }
}
```

```console
$ lidra draw town.lid --rows 7 --columns 40
  Town                                 ┃
                                       ┃
                                       ┃
    Map                                ┃
                                       ┃
      Chosen                           │
      Harbor                           │
```

Inside `Card`, the name of the parameter on a line of its own, `inside`, shows whatever the block holds.

The rules for blocks are checked:

| Written | The checker says |
| --- | --- |
| `Column(gap: Small)` with no block | `Column needs a block that says what it shows inside` |
| `Column() { ... }` | `Column is given nothing here, so it has no ( )`. Write `Column { ... }` |
| `Column(inside: Words("x"))` | `what Column shows inside it goes in a block after it` |
| `Words("x") { ... }` | `Words shows nothing inside it, so no block follows it` |

A view cannot show itself, directly or through other views:

```lidra
view Front(wrong: Wrong) {
  Column {
    Nest(depth: wrong.names.count)
  }
}

view Nest(depth: Int) {
  Words("{depth}")
  Nest(depth: depth + 1)
}
```

```console
$ lidra check wrong.lid
wrong.lid:10:6: a view cannot show itself: Nest, Nest
  view Nest(depth: Int) {
       ^
  app Wrong: Show what the checker refuses.
```

### Only a view gives a View

`View` is not data. It cannot be kept in a state, put in a list or given back by a function:

```lidra
fn title(words: Text) -> View { Words(words) }
```

```console
$ lidra check wrong.lid
wrong.lid:4:26: only a view gives a View. Write view, and a capital
  fn title(words: Text) -> View { Words(words) }
                           ^
  app Wrong: Show what the checker refuses.
```

A function may work out data that a view then shows, and it may give back a [look](looks.md), which is data. What is shown is always written in a view.

## Loops are keyed

A `for` in a view ends its first line with `keyed` and a value that tells each item from the others:

```lidra
      for name in studio.names keyed name.id {
```

The key is how the screen knows which row is which the next time the view is worked out. A view or an element is the same one as before when it comes from the same line of the same view, under the same keys. The same one keeps what it owns: a `Field` keeps its cursor, a `Scroll` its position, and a view its own state. When a row is removed from the middle of a list, the rows after it keep their own cursors and drafts, because their keys did not change.

Leaving the key out is an error, and the checker shows the line as it should be:

```lidra
view Front(wrong: Wrong) {
  Column {
    for name in wrong.names { Words(name) }
  }
}
```

```console
$ lidra check wrong.lid
wrong.lid:6:17: a for in a view ends with keyed, so that each line keeps its own memory
      for name in wrong.names { Words(name) }
                  ^
  try: for name in wrong.names keyed name
  app Wrong: Show what the checker refuses.
```

The key can be any value that can be compared with `==`. Use something that stays with the item, such as an id. Its position in the list is a poor key, because the row after a removed row would take over that row's cursor.

Two items of one loop with equal keys are a bug. The program stops where the views are worked out and names the key:

```text
wrong.lid:6:46: two lines of this for have the key "Ada"
```

:::why
React tells list rows apart by position unless a `key` is given, and a missing key shows up later as focus that jumps or state that moves to the wrong row. Lidra requires the key, as SwiftUI's `ForEach` does, so the mistake cannot be made.
:::

### A key on one view

A line that uses a view may also end with `keyed`, before its block if it has one. Under a different key the screen treats the view as another one and starts its state afresh. [A view's own state](view-state.md#starting-afresh-with-keyed) shows where that matters.

## Keeping rules

A view can say which rules and choices of its file it keeps, on an indented line before its `{`, exactly as a function does:

```lidra
view AddName(send: fn(Text) -> Action)
  keeps typing_is_free
{
```

`lidra intent` then lists the view under that rule. [Intent](../guide/intent.md) explains `keeps`.

A view can be exported with `export view`, and used from another file or package like any exported name.

## Reading a view in a test

`read()` on a view gives one text for each element in order, as a screen reader would say them. It needs no screen and draws nothing:

```lidra
test Front(Studio()).read() == [
  "Studio",
  "2 people",
  "Ada",
  "leads",
  "Grace",
  "guest",
]
test doing [Press("Grace")] shows ["chosen"]
```

`Front(Studio())` calls the view with the app's starting values. A view with state of its own is read with its starting state. [Testing a screen](testing.md) covers `read`, `drawn` and the `doing` test of the last line.

## Only what changed is worked out

After each step the screen works the views out again, but a view's body does not run when its inputs and its own state are the same as last time. Its elements are kept as they were. Two function values count as the same when they have the same code and hold the same values.

What the screen shows is always the same as if every view had been worked out again. This is a saving you can rely on and never have to arrange: there is nothing to memoize by hand. It rewards views whose inputs are small. A row that takes one `Task` is skipped when another task changes. A row that takes the whole app is worked out at every step.

## Common mistakes

| Mistake | Message |
| --- | --- |
| A view named without a capital | `a view's name starts with a capital: front` |
| A result type on a view | `a view shows what its lines give, so it has no ->` |
| A function with result `View` | `only a view gives a View. Write view, and a capital` |
| `for` with no `keyed` | `a for in a view ends with keyed, so that each line keeps its own memory` |
| A statement such as `var` | `a view says what to show, so a var belongs in a function` |
| A value that is not a `View` on a line | `this gives an Int that nothing uses` |
| An app named like an element, such as `app Words` | The app's record type hides the element, and `Words("...")` is read as making the record |

## See also

- Next: [A view's own state](view-state.md)
- [Screens overview](overview.md)
- [Elements](elements.md)
- [Apps, actions and views](../reference/apps-and-views.md) in the language reference
- [Testing a screen](testing.md)
