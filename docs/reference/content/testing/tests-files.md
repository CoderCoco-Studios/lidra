---
title: Tests files and long tests
summary: The tests file beside a program, with named steps, shared test functions, ready-made data and main.start, which runs the whole program on stand-ins.
---

A short test fits under the function it tests. A test that tells a story does not: fifty
lines of setup and steps between two functions hide the code. Such tests live in a *tests
file* beside the program: `todo.tests.lid` for `todo.lid`.

A tests file is the second half of its program. It can use everything in the program's
file, exported or not, and it proves the same rules. In return it may hold what a program's
own file may not: steps, shared test functions, mocks, swaps, ready-made data and a call
that starts `main`.

## A first tests file

The program is a to-do list for the terminal that keeps its tasks in a file. This is
`todo.lid`:

```lidra
app Todo "Keep a list of tasks in the terminal, and keep it between runs."
  rule nothing_lost "A task that was added is still there when the program starts again."
  rule real_number "Finishing a task that is not there gets a message, and changes nothing."
  state tasks: List<Task> = []

type Task {
  name: Text
  done: Bool
}

error NotUnderstood "Type: add <task>, or done <number>."
error NoSuchTask(number: Int) "There is no task {number}."

action add(name: Text) { tasks = tasks.add(Task(name, done: false)) }

action finish(number: Int) fails NoSuchTask
  keeps real_number
{
  match tasks[number - 1] {
    Some(task) => tasks[number - 1] = task.copy(done: true)
    None => fail NoSuchTask(number)
  }
}

fn read(line: Text) -> Action fails NotUnderstood, NotANumber {
  match line {
    "add {name}" => add(name)
    "done {number}" => finish(try Int(number))
    _ => fail NotUnderstood
  }
}

fn row(task: Task, number: Int) -> Text {
  const mark = if task.done { "x" } else { " " }
  "{number} [{mark}] {task.name}"
}
test row(task: Task(name: "Milk", done: true), number: 2) == "2 [x] Milk"

fn show(todo: Todo) -> Text {
  if todo.tasks.is_empty() { return "Nothing to do." }
  var lines: List<Text> = []
  for at, task in todo.tasks { lines = lines.add(row(task, number: at + 1)) }
  lines.join("\n")
}

fn load(files: system.Files) -> Todo fails FileError, BadJson {
  match files.read_text("tasks.json") {
    text => Todo(try Json.read(text))
    NoSuchFile => Todo()
    FileError as problem => fail problem
  }
}

fn save(files: system.Files, todo: Todo) fails FileError
  keeps nothing_lost
{
  try files.write_text(name: "tasks.json", text: Json.write(todo.tasks))
}

fn run(terminal: system.Terminal, files: system.Files)
  fails FileError, BadJson
{
  const start = try load(files)
  terminal.run(
    read,
    show,
    start,
    save: fn(todo: Todo) { try save(files, todo) },
  )
}

fn main(terminal: system.Terminal, files: system.Files) exits 1 {
  match run(terminal, files) {
    FileError | BadJson as problem => system.exit(1, saying: problem.message)
  }
}
```

And this is `todo.tests.lid`, in the same folder:

```lidra
tests for Todo

test fn with_tasks(names: List<Text>) -> Todo {
  var todo = Todo()
  for name in names { todo = todo.after(add(name)) }
  todo
}

test show(with_tasks(["Milk", "Bread"])) == "1 [ ] Milk\n2 [ ] Bread"

test real_number {
  const files = system.Files.mock()
  const todo = main.start(files)
  step "Ann adds a task" {
    todo.do(Say("add Milk"))
    todo.shows("1 [ ] Milk")
  }
  step "she finishes a task that is not there" {
    todo.do(Say("done 7"))
    todo.shows("There is no task 7.")
  }
  step "the list is as it was" {
    todo.do(Say("add Bread"))
    todo.read() == [
      "1 [ ] Milk",
      "There is no task 7.",
      "1 [ ] Milk",
      "2 [ ] Bread",
    ]
  }
}

test nothing_lost {
  const files = system.Files.mock()
  const first = main.start(files)
  step "Ann adds two tasks and finishes one" {
    first.do(Say("add Milk"))
    first.do(Say("add Bread"))
    first.do(Say("done 1"))
    first.shows("1 [x] Milk")
  }
  step "she closes the program" {
    first.close()
    match first.ended() {
      Some(ran) => ran.code == 0
      None => false
    }
  }
  step "she starts it again, and the tasks are there" {
    const again = main.start(files)
    again.do(Say("add Eggs"))
    again.read() == ["1 [x] Milk", "2 [ ] Bread", "3 [ ] Eggs"]
  }
}
```

You run the program's file. The tool finds the tests file by its name:

```console
$ lidra check todo.lid
OK: 1 app, 8 functions, 2 actions, 4 tests (4 run)
native: yes. page: no, it has no Screen. wasm: yes.
$ lidra intent todo.lid
app Todo: Keep a list of tasks in the terminal, and keep it between runs.
  rule nothing_lost: A task that was added is still there when the program starts again.
    kept by fn save
    proved by the test on line 33 of todo.tests.lid
  rule real_number: Finishing a task that is not there gets a message, and changes nothing.
    kept by action finish
    proved by the test on line 11 of todo.tests.lid
app Todo
  state tasks: List<Task>
  action add(name: Text)
  action finish(number: Int) keeps real_number
```

The four tests are the one in `todo.lid` and the three in `todo.tests.lid`. They run with
every `lidra check`, `test`, `run` and `build` of the program.

## What a tests file is

| Rule | Detail |
| --- | --- |
| Name | The program's file name with `.tests.lid` in place of `.lid`, in the same folder |
| First line | `tests for` and the name of the program's module or app |
| Holds | `test`, `test fn`, `mock`, `speed`, `import`, and what those need: `fn`, `type`, `error` and `const` |
| Sees | Every name of the program's file, `main` included, and what that file imports |
| Is not | A program. It has no `main`, no `app` and no actions, and nothing in it reaches a built program |

The first line is checked against the file beside it:

```console
$ lidra check shop.lid
shop.tests.lid:1:11: a tests file starts with the name of the file beside it
  tests for Shops
            ^
  try: tests for Shop
  module Shop: Sell tea.
```

A tests file is never checked alone:

```console
$ lidra check todo.tests.lid
todo.tests.lid holds the tests of todo.lid, which are run with it: lidra check todo.lid
```

When a program imports another file of yours, that file's tests file is part of the run
too. In the [sharing example](#sharing-between-tests-files) below, `lidra check basket.lid`
counts and runs the tests of `prices.tests.lid` as well.

:::why
A mock in a program's own file could end up in the program. Keeping mocks, swaps and
`main.start` in a tests file makes that impossible: a program's file never holds a mock.
The file's name ties it to one program, which a folder of tests would not.
:::

## Checks

In a test with a block, every line that gives a `Bool` is a check, wherever it stands: at
the top of the test, in a step, in an `if` or in a loop. A check inside a loop counts each
time it is reached. The first check that is false ends the test, and the lines after it
do not run. A test needs at least one check.

A test needs no `try`. A call that fails with an error the test did not match fails the
test, and the message says which error it was.

## Steps

`step "words" { ... }` names a part of a test. Steps run in order. A name made in one step
can be used in the steps after it, as `first` and `files` are above.

Steps exist for the message. When a test with steps fails, the message lists each step as
`ok`, `failed` or `not run`. Here `main` no longer hands `save` to `terminal.run`, so the
program forgets its tasks:

```console
$ lidra check todo.lid
todo.tests.lid:52:5: test failed
      again.read() == ["1 [x] Milk", "2 [ ] Bread", "3 [ ] Eggs"]
      ^
  ok        Ann adds two tasks and finishes one
  ok        she closes the program
  failed    she starts it again, and the tasks are there
    again.read() gave ["1 [ ] Eggs"]
    expected ["1 [x] Milk", "2 [ ] Bread", "3 [ ] Eggs"]
    it printed: 1 [ ] Eggs
  rule nothing_lost: A task that was added is still there when the program starts again.
  app Todo: Keep a list of tasks in the terminal, and keep it between runs.
```

The message reads as the story did: what went well, where it broke, what the program had
printed, and which rule that breaks. A failure in an early step leaves the later ones
unrun:

```console
$ lidra check shop.lid
shop.tests.lid:4:24: test failed
    step "a small cup" { price(Cup(size: 1)) == 3 }
                         ^
  failed    a small cup
    price(Cup(size: 1)) gave 2
    expected 3
  not run   a big cup
  module Shop: Sell tea.
```

A step stands directly in a test or a `test fn`, never inside an `if`, a loop or another
step:

```console
$ lidra check shop.lid
shop.tests.lid:5:5: a step stands straight in a test, not inside something else
      step "nested" { true }
      ^
  module Shop: Sell tea.
```

## Shared setup with test fn

A `test fn` is a function that only tests can call. It holds what several tests share,
such as `with_tasks` above. It differs from an ordinary function in three ways:

- It may do what only tests do: make stand-ins and mocks, start `main`, hold steps and
  checks.
- It lists no errors. An error inside it fails the test that called it.
- It never reaches a built program.

An ordinary `fn` is allowed in a tests file too, for plain helpers that compute something.

A `test fn` in a program's own file is refused, as are the other forms that belong to a
tests file:

```console
$ lidra check shop.lid
shop.lid:7:1: a test fn stands only in a tests file, which is shop.tests.lid for shop.lid
  test fn big() -> Cup { Cup(size: 3) }
  ^
  module Shop: Sell tea.
```

```console
$ lidra check shop.lid
shop.lid:8:3: a step stands only in a tests file, which is shop.tests.lid for shop.lid
    step "a big cup" { price(Cup(size: 3)) == 6 }
    ^
  module Shop: Sell tea.
```

## Running the whole program

`main.start(...)` runs the program's real `main` and gives a `Program`, which the test
then uses as a person would. The more of the real program a test runs, the more it proves:
`nothing_lost` above runs the reading of lines, the actions, the saving and the loading,
and would notice a mistake in any of them.

You hand `main.start` the accesses the test cares about, by name. Each other access that
`main` asks for is an empty [stand-in](stand-ins.md): no files, nothing typed, no network,
a clock at a fixed moment.

```lidra
const files = system.Files.mock()
const first = main.start(files)
```

| Call | Does |
| --- | --- |
| `program.do(step)` | One step. `Say("add Milk")` types a line in the terminal. `Wait(5.minutes)` lets that much mock time pass. `Press`, `Type`, `Enter`, `Back` and the other steps of a screen work as in a [`doing` test](../screens/testing.md) |
| `program.shows(line)` | Whether that line is among what the program shows: a `Bool` |
| `program.read()` | Every line the program shows, as a `List<Text>`: what it has printed, or what is on its screen |
| `program.ask(request)` | Sends a `Request` to a program that serves, and gives its `Answer` |
| `program.close()` | Closes the screen, ends what is typed, and stops a program that still runs |
| `program.ended()` | `None` while the program runs. After that `Some(Ran)`: its exit code, what it printed and what it wrote to standard error |

After each call the program runs until every one of its tasks has ended or waits. Only then
does the test go on, so the result is the same in every run.

Starting `main` a second time with the same `system.Files` shows what the first run left behind.
That is the whole of the `nothing_lost` test: close, start again, look.

`main.start` belongs to a tests file:

```console
$ lidra check shop.lid
shop.lid:11:19: only a tests file starts main
    const program = main.start()
                    ^
  try: a test in shop.tests.lid
  module Shop: Sell tea.
```

### A program that serves, waits or ends

This program answers over HTTP, prints a line after five minutes, and with `--version`
prints its version and ends:

```lidra
module Greeter "Answer a greeting over HTTP, and say so in the terminal when it has waited long."
  rule polite "Every path gets an answer, and an unknown one gets 404."

fn answer(request: Request) -> Answer
  keeps polite
{
  const name = request.query["name"] else "you"
  match request.path {
    "/hello" => Answer.text("Hello, {name}!")
    _ => Answer.none()
  }
}

fn remind(terminal: system.Terminal, clock: system.Clock) {
  clock.wait(5.minutes)
  terminal.print("Still serving after five minutes.")
}

fn run(
  terminal: system.Terminal,
  net: system.Network,
  clock: system.Clock,
  settings: system.Settings,
)
  fails NetworkError
{
  if settings.words == ["--version"] {
    terminal.print("greeter 1")
    return
  }
  terminal.print("Serving.")
  together {
    try net.serve(port: 8080, answer)
    remind(terminal, clock)
  }
}

fn main(
  terminal: system.Terminal,
  net: system.Network,
  clock: system.Clock,
  settings: system.Settings,
)
  exits 1
{
  match run(terminal, net, clock, settings) {
    NetworkError as problem => system.exit(1, saying: problem.message)
  }
}
```

Its tests file uses `ask`, `Wait` and `ended`:

```lidra
tests for Greeter

test polite {
  const greeter = main.start()
  step "a known path" {
    const hello = greeter.ask(Request.to("/hello?name=Ann"))
    hello.status == 200
    hello.body.to_text() == "Hello, Ann!"
  }
  step "an unknown path" { greeter.ask(Request.to("/bye")).status == 404 }
}

test {
  const greeter = main.start()
  step "it says that it serves" {
    greeter.read() == ["Serving."]
    greeter.ended() == None
  }
  step "five minutes pass, and no real time" {
    greeter.do(Wait(5.minutes))
    greeter.shows("Still serving after five minutes.")
  }
}

test {
  const greeter = main.start(
    settings: system.Settings.mock(words: ["--version"]),
  )
  greeter.ended() == Some(Ran(code: 0, printed: "greeter 1", complained: ""))
}
```

```console
$ lidra check greeter.lid
OK: 1 module, 4 functions, 3 tests (3 run)
native: yes. page: no, it has no Screen. wasm: no, it reaches the network (greeter.lid:40).
```

No port is opened: the program serves on its mock `system.Network`, and `ask` hands the request
straight to it. `Wait` moves the mock clock, so five minutes take no real time.

A program whose `main` gives back an error ends with exit code 1 and the error's words on
standard error, and `ended()` shows both. An example is the `says_so` test in
[Mocks](mocks.md#a-remote-service).

## Ready-made data

In a tests file every type of data has `mock`, which makes a value from the fields you
give and fills in the rest:

```lidra
tests for Prices

export test fn tea(count: Int) -> Item {
  Item.mock(name: "Tea", cents: 450, count)
}

test never_free: cost(Item.mock()) >= 1
test cost(tea(2)) == 900
test Item.mock() == Item(name: "text", cents: 1, count: 1)
```

The fields you leave out get plain values, the same in every run:

| Type of field | Plain value |
| --- | --- |
| `Text` | `"text"` |
| `Int`, `Decimal`, `Duration` | `1` |
| `Bool` | `false` |
| `Option<T>` | `None` |
| `List<T>`, `Map<K, V>` | One plain item |
| A choice type | Its first case |
| `Date` | 1 January 2000 |
| A record | Each field as above |

A value made by `mock` keeps every rule of its type. When a plain value would break a
rule, Lidra looks for another that keeps it, and that value can be an odd one. So give
every field that the test's result depends on, which also lets a reader see it.

:::why
Builders written by hand repeat every field of a type and go stale when a field is added.
`Type.mock` follows the type. It is limited to tests files so that no program runs on
made-up data.
:::

```console
$ lidra check shop.lid
shop.lid:9:12: Cup.mock is only for a tests file
  test price(Cup.mock()) == 2
             ^
  module Shop: Sell tea.
```

## Sharing between tests files

Put `export` before a `test fn` or a `mock`, and another tests file can import it with
`from tests`. Here `prices.lid` exports a type and a function:

```lidra
module Prices "Say what things cost, in whole cents."
  rule never_free "Nothing costs less than one cent."

export type Item {
  name: Text
  cents: Int
  count: Int
  rule never_free "An item costs at least one cent." { cents >= 1 }
  rule some "An item is bought at least once." { count >= 1 }
}

export fn cost(item: Item) -> Int
  keeps never_free
{
  item.cents * item.count
}
```

Its tests file, shown under [Ready-made data](#ready-made-data), exports the test function
`tea`. The tests of `basket.lid`, which imports `Prices`, use it:

```lidra
tests for Basket

import tea from tests Prices

test adds_up {
  step "an empty basket costs nothing" { total([]) == 0 }
  step "two teas and one more" { total([tea(2), tea(1)]) == 1350 }
}
```

```console
$ lidra check basket.lid
OK: 2 modules, 4 functions, 4 tests (4 run)
native: yes. page: no, it has no Screen. wasm: yes.
```

Only a `mock` or a `test fn` is exported from a tests file, and only a tests file imports
`from tests`. A name that is not exported is refused with `the tests for Prices keep own to
themselves. Put export before it there`.

## What goes where

| Put it | When |
| --- | --- |
| Under the function, in the program's file | The test is a line or a few, and says what the function does |
| At the end of the program's file | A short `after`, `typing`, `doing` or `asking` test of the whole app |
| In the tests file | It has steps, needs a mock or a swap, starts `main`, or shares setup with other tests |

## See also

- Next: [Mocks](mocks.md)
- [Tests beside the code](short-tests.md)
- [Stand-ins for files, clock and network](stand-ins.md)
- [Testing a screen](../screens/testing.md), for `Press`, `Type` and the other steps
- [Test declarations](../reference/tests.md)
- [Files, modules and imports](../guide/files-and-modules.md)
