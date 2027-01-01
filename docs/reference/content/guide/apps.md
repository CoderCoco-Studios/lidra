---
title: "Apps: state and actions"
summary: How a Lidra program remembers things, with an app, its state, and the actions that are the only code able to change it.
---

Most Lidra code is plain functions: values go in and a value comes out, and nothing is remembered between two calls. A program that must remember something, such as a running total, a to-do list or a game board, is an *app*. An app names what it remembers as *state*, and lists every *action* that can change that state.

This is Lidra's replacement for objects with fields and methods. There are no classes, and there is no global variable. You use an app when a program lives longer than one calculation: a terminal program that takes commands, a program with a screen, or a tool that loads a saved state, changes it once and saves it again.

## A first app

The file `counter.lid` counts the people in a room.

```lidra
app Counter "Count the people who come through a door."
  rule not_below_zero "The count never goes below zero."
  state count: Int = 0

error AtZero "It is already zero."
error NotUnderstood "Type: in or out."

action enter() { count += 1 }

action leave() fails AtZero
  keeps not_below_zero
{
  if count == 0 { fail AtZero }
  count -= 1
}

fn read(line: Text) -> Action fails NotUnderstood {
  match line {
    "in" => enter()
    "out" => leave()
    _ => fail NotUnderstood
  }
}

fn show(counter: Counter) -> Text { "Inside: {counter.count}" }

fn main(terminal: system.Terminal) { terminal.run(read, show) }

test after [enter(), enter(), leave()] count == 1
test not_below_zero: typing ["out", "in"] shows [
  "It is already zero.",
  "Inside: 1",
]
```

Run it and type one command on each line. Here the lines `in`, `in`, `out`, `out`, `out` and `hello` are piped in:

```console
$ printf 'in\nin\nout\nout\nout\nhello\n' | lidra run counter.lid
Inside: 1
Inside: 2
Inside: 1
Inside: 0
It is already zero.
Type: in or out.
```

The sections below take the parts one at a time.

## The app line and its state

```lidra
app Counter "Count the people who come through a door."
  state count: Int = 0
```

The `app` line takes the place of the `module` line of an ordinary file. It names the app and says what it is for, which is the [goal](intent.md) of the file. As with a module, the file is named after it: `Counter` lives in `counter.lid`.

The app's rules and choices stand under it, and after them its `state` lines. Each `state` line, indented by two spaces, names one thing that the app remembers. A state has a type and a starting value, and both are required. A state may carry a `choice` on the line below it, two spaces further in, as a `const` may.

Three rules apply:

- **An app has at least one state.** A file that remembers nothing is a module.
- **A state holds only data.** Numbers, text, lists, maps, records and choice types are data. An access such as `system.Files`, a function value, a `Queue` and a `Locked` are not. This is what lets a state be saved, compared in a test and rolled back.
- **A program has one app.** Other files of the program are modules, and none of them can import from the app's file.

An app with no state is refused:

```text
counter.lid:1:1: an app remembers something, so it needs a state. Without one, use module
  app Counter "Count."
  ^
  app Counter: Count.
```

:::why
State in one place cannot disagree with itself. With several objects that each hold a piece, a failure half way through a change leaves the pieces out of step. One app with one set of states can be replaced as a whole or not at all. Two apps are two programs, and they talk over the network or through files.
:::

## Actions

An `action` is written like a function, and it is the only code that can give a state a new value.

```lidra
action enter() { count += 1 }

action leave() fails AtZero
  keeps not_below_zero
{
  if count == 0 { fail AtZero }
  count -= 1
}
```

Inside an action, each state is used by its bare name and assigned like a `var`. An action takes parameters, lists its errors after `fails`, and can carry `goal`, `rule`, `choice` and `keeps` lines exactly as a [function](functions.md) can.

An action reads like ordinary assignment, but it is a function from the old state to a new one. It works on a copy. When the action ends without an error, the copy replaces the state. When it gives back an error or meets a [bug](errors.md), the copy is dropped. So an action is all or nothing, whatever it changed before it failed.

Four rules keep that promise:

| Rule | The checker's message when it is broken |
| --- | --- |
| An action gives nothing back | `an action changes state and gives nothing back` |
| An action does not call another action | `an action cannot call another action: enter` |
| An action takes only data | `an action holds only data, and a system.Clock is not data` |
| An action is not exported | `an action belongs to its app, so it is not exported` |

Because an action takes only data, it cannot read a file, ask the time or roll dice. Whatever it needs from outside is worked out first, by the function that chooses the action, and handed to it as a value. The to-do example below hands `today` to its `done` action in this way. An action can call ordinary functions, so shared steps go into a function that takes the old value and gives the new one:

```lidra
action add_line(line: Line) fails BasketFull {
  basket = try with_line(basket, line)
}
```

### Only actions change state

Assigning a state from a function is the most common first mistake:

```lidra
fn reset() { count = 0 }
```

```text
counter.lid:6:14: only an action can change count
  fn reset() { count = 0 }
               ^
  app Counter: Count the people who come through a door.
```

Make it an action: `action reset() { count = 0 }`.

:::why
Since nothing else can change state, the list of actions is the complete list of ways the program can change. A reader, human or agent, sees every one of them without opening a function body, and `lidra intent` prints that list. Any run of the program can also be replayed from its actions alone.
:::

## An action outside an action is a value

Outside an action, writing `enter()` does not change anything. It makes a value of type `Action` that says what to do. The function `read` in the example gives back such a value:

```lidra
fn read(line: Text) -> Action fails NotUnderstood {
  match line {
    "in" => enter()
    "out" => leave()
    _ => fail NotUnderstood
  }
}
```

That is why reading a line can be tested without running an app: `read("in")` only decides. The state changes where the action is handed to something that runs it, which is `terminal.run`, `screen.run`, an `after` test, or the `after` function described below.

An `Action` that nothing uses is an error, since it would be a change that silently never happens:

```lidra
fn main(terminal: system.Terminal) {
  enter()
  terminal.print("done")
}
```

```text
counter.lid:7:3: this gives an Action that nothing uses
    enter()
    ^
  app Counter: Count the people who come through a door.
```

## Reading the state

A function sees the state only when it is given the app. The app's name is the type of its whole state, and each state is a field of it:

```lidra
fn show(counter: Counter) -> Text { "Inside: {counter.count}" }
```

A function that uses a state by its bare name is refused:

```text
counter.lid:6:32: count is state, so a function sees it only through a parameter of type Counter
  fn label() -> Text { "Inside: {count}" }
                                 ^
  app Counter: Count the people who come through a door.
```

A function that is given the app receives a value, like any other record. It can read it and cannot change the app through it.

## Running an app in the terminal

`terminal.run(read, show)` is the whole loop of a terminal app. Until the input ends, it does this:

1. Reads a line and drops the spaces around it. A blank line is skipped.
2. Calls `read` with the line to get an `Action`, and runs the action on the state.
3. Prints what `show` gives for the new state.

If `read` or the action gives back an error, the loop prints the error's words instead, leaves the state as it was, and goes on to the next line. When a person is typing, each line starts with the prompt `> `. When input is piped in, there is no prompt. When the input ends, the program ends with exit code 0.

| Argument | Shape | Required |
| --- | --- | --- |
| `read` | Takes a `Text`, gives an `Action`, may fail | Yes |
| `show` | Takes the app, gives a `Text`, cannot fail | Yes |
| `start` | The state to begin with | No |
| `save` | Takes the app, gives nothing, may fail | No |
| `jobs`, `work` | Slow work beside the app, see [Slow work: jobs](../screens/slow-work.md) | No, and only together |

`terminal.run` can only be called in the file that holds the app. Everywhere else the checker says `run needs an app, and this file has a module`.

:::why
Every terminal app needs the same loop, and a loop that is written once cannot forget to handle an error. It also gives the program exactly one place where state changes.
:::

### A bug in an action

A `bug` says that something cannot happen. When one is reached inside an action, the action is canceled like a failed one, the message goes to standard error with its line, and the app carries on with the next line:

```lidra
action first() {
  const head = numbers[0] else bug "The list is never empty here."
  numbers = [head]
}
```

```console
$ printf 'drop\ndrop\ndrop\nfirst\ndrop\n' | lidra run crash.lid
2 left
1 left
0 left
crash.lid:9:32: The list is never empty here.
  app Crash: Show that a bug in an action leaves the state alone.
0 left
```

The fourth line met the bug, the state stayed an empty list, and the fifth line ran normally.

## An app with more than one state, saved to a file

The next app keeps two states, and writes them to `piggy.json` after every change.

```lidra
app Piggy "Keep count of pocket money, and still know it tomorrow."
  rule no_debt "Taking out more than there is changes nothing."
  rule shown_is_saved "A change that could not be saved is not made."
  state saved: Decimal = 0
  state moves: Int = 0
    choice counted "Counts every change. A full history lost: nobody reads it."

error NotEnough(saved: Decimal) "There is only {saved}."
error NotUnderstood "Type: put <amount> or take <amount>."
error DiskFull "There is no room to save."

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

fn read(line: Text) -> Action fails NotUnderstood {
  match line {
    "put {amount}" => put(try number(amount))
    "take {amount}" => take(try number(amount))
    _ => fail NotUnderstood
  }
}

fn number(text: Text) -> Decimal fails NotUnderstood {
  match Decimal(text) {
    amount => amount
    NotANumber => fail NotUnderstood
  }
}

fn show(piggy: Piggy) -> Text {
  "Saved: {piggy.saved} after {piggy.moves} changes"
}

fn load(files: system.Files) -> Piggy fails FileError, BadJson {
  match files.read_text("piggy.json") {
    text => try Json.read(text)
    NoSuchFile => Piggy()
    FileError as problem => fail problem
  }
}

fn store(files: system.Files, piggy: Piggy) fails FileError {
  try files.write_text(name: "piggy.json", text: Json.write(piggy))
}

fn run(terminal: system.Terminal, files: system.Files)
  fails FileError, BadJson
{
  const here = files.inside(".")
  terminal.run(
    read,
    show,
    start: try load(here),
    save: fn(piggy) { try store(files: here, piggy) },
  )
}

fn main(terminal: system.Terminal, files: system.Files) exits 1 {
  match run(terminal, files) {
    FileError | BadJson as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ printf 'put 5\ntake 2\ntake 9\n' | lidra run piggy.lid
Saved: 5 after 1 changes
Saved: 3 after 2 changes
There is only 3.
$ cat piggy.json
{"saved":3,"moves":2}
$ printf 'put 1\n' | lidra run piggy.lid
Saved: 4 after 3 changes
```

Look at `take 9`. The action added 1 to `moves` and then failed, and `moves` is still 2 in the file. The failed action changed nothing.

### The app as a value

The app's name is a type, and it makes values like a record type does:

| Expression | Gives |
| --- | --- |
| `Piggy()` | The starting state: every state at its starting value |
| `Piggy(saved: 10)` | The starting state with `saved` replaced |
| `Piggy(saved: 2.5, moves: 3)` | A state with every value given |
| `piggy.saved` | One state of a value of the app |

When an app has a single state, a value for it needs no name, as with any call that takes one argument: `Todo(tasks)`.

An app's state is data, so it can be compared, written as JSON and read back. `load` above does exactly that, and falls back to `Piggy()` when there is no file yet.

### `start` and `save`

`start` is the state that `terminal.run` begins with, in place of the starting values. `save` is called with the new state after each action that worked, before anything is printed.

If `save` gives back an error, its words are printed and the state goes back to what it was before the action. The screen never shows something that the file does not hold. This test from the same file proves it with a `save` that always fails:

```lidra
test shown_is_saved {
  const terminal = system.Terminal.mock(typed: ["put 5", "take 1"])
  terminal.run(
    read,
    show,
    save: fn(_) { fail DiskFull },
  )
  terminal.printed() == ["There is no room to save.", "There is only 0."]
}
```

`put 5` could not be saved, so it was undone, and `take 1` found nothing to take.

:::why
Saving is not a word on the `state` line because saving needs `system.Files`, and only `main` can hand that over. See [Access](access.md).
:::

### Running one action with `after`

`state.after(action)` gives the state that the action leaves when it runs on `state`. It leaves `state` itself as it was.

```lidra
test {
  const begun = Piggy(saved: 10)
  const later = begun.after(take(4))
  later.saved == 6 and later.moves == 1 and begun.saved == 10
}
test Piggy(saved: 1).after(take(4)) fails NotEnough(1)
```

The checker cannot know which action a value of type `Action` holds, so `after` can fail with every error that any action of the app lists. Outside a test, call it with `try` or `match`.

`after` lets a program run one action and end, with no loop. A command-line tool that takes its command from the words after its name is written like this:

```lidra
fn once(saved: Todo, words: List<Text>, today: Date) -> Todo
  fails NotUnderstood, NoSuchTask
  keeps one_line
{
  try saved.after(read(line: words.join(" "), today))
}
```

The whole program is the example `todo`, printed by `lidra guide todo`. `terminal.run` itself is built on `after`.

## Testing an app

Three forms of test are made for apps. Each can start with the name of the rule or choice that it proves.

| Test | Passes when |
| --- | --- |
| `test after [put(5), take(2)] saved == 3` | The condition on the state holds after the actions have run in order from the starting state |
| `test typing ["put 5", "take 9"] shows ["Saved: 5 after 1 changes", "There is only 5."]` | `main`, run with those lines typed, answers each line as shown |
| `test doing [Press("Press")] shows ["Pressed 1 times", "Press"]` | The screen shows those lines after the steps |

In an `after` test, the condition uses each state by its bare name, and an action that fails there fails the test. A `typing` test runs `main` itself, with mock access to everything: no real files, no network and a fixed clock. The two lists must be equally long, one answer for each line.

[Tests beside the code](../testing/short-tests.md) describes every form, and [Testing a screen](../screens/testing.md) covers `doing`.

## An app with a screen

An app can show its state as views in place of lines of text. `main` then asks for a `system.Screen` and hands it the app's first view:

```lidra
app Clicker on terminal, page "Count presses of one button."
  state count: Int = 0

action press() { count += 1 }

view Front(clicker: Clicker) {
  Column {
    Words("Pressed {clicker.count} times")
    Button(label: "Press", press: press())
  }
}

fn main(screen: system.Screen) { screen.run(Front) }

test doing [Press("Press"), Press("Press")] shows ["Pressed 2 times", "Press"]
```

```console
$ lidra draw clicker.lid --columns 40 --rows 6
Pressed 0 times
[ Press ]
```

The app, its state and its actions are the same as in a terminal app. A button is given an `Action` value, `press: press()`, and the screen runs it when the button is pressed. `screen.run` also takes `start` and `save`.

The words after `on` list the places where the app must be able to run. [Where a program runs](../platforms/overview.md) explains them, and [Screens overview](../screens/overview.md) starts the chapters on views.

## Actions run one at a time

An app runs its actions one at a time, in the order they arrive, also when the program uses several tasks. An action cannot wait for anything, since it has no access, so each is quick. Slow work happens before the action, in the function or job that decides which action to run. [Doing things at once](at-once.md) covers tasks.

## When an app grows

An app that grows moves its parts into modules. Each module holds a type for that part's data and functions that take the old value and give the new one. The app keeps the states and thin actions that call those functions. The app's file imports from the modules, never the other way round. [Files, modules and imports](files-and-modules.md) shows the layout.

## See also

- [Apps, actions and views](../reference/apps-and-views.md) in the language reference, for the exact grammar and rules
- [Errors](errors.md), for `fails`, `fail`, `try` and `bug`
- [Access: what a program can reach](access.md), the next page of the guide
- [Tests beside the code](../testing/short-tests.md), for `after` and `typing` tests
- [Screens overview](../screens/overview.md), for apps with views
- [Terminal programs](../platforms/terminal.md), for programs that read typed lines
