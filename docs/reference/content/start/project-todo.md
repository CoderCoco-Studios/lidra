---
title: "Worked project: a to-do app with a screen"
summary: Build a to-do app with a screen step by step, with state, actions, views, saving and tests that press buttons, showing the screen at every step.
---

This page builds an app with a screen from an empty file: a to-do list where you type a task, tick it off, remove it and clear what is finished, and which is still there tomorrow. The same file runs as a page in the browser, in a window and in a terminal.

It uses the whole model of a Lidra app: `state` that only `action`s change, `view`s that say what to show, a view with state of its own, saving, and tests that type and press without opening a screen. Each step shows the screen with `lidra draw` or a drawn test, and the real output of each command. Read [Your first program](hello.md) first. [Screens overview](../screens/overview.md) explains the model that this page puts to work.

Each step leaves a program that checks and passes its tests.

## Step 1: state, one action, a first screen

An app starts from what it remembers and how that may change. Save this as `todo.lid`:

```lidra
app Todo "A to-do list on a screen that is still there tomorrow."
  rule needs_words "A task with no words is not added."
  choice own_number "Each task keeps the number it was given. Its place in the list lost: a row would take over what belonged to the row removed above it."
  state tasks: List<Task> = []
  state made: Int = 0

type Task {
  id: Int
  title: Text
  done: Bool
}

error NoWords "Type what there is to do first."

action add(title: Text) fails NoWords
  keeps needs_words, own_number
{
  if title.words().is_empty() { fail NoWords }
  made += 1
  tasks = tasks.add(Task(id: made, title: title.trimmed(), done: false))
}
test own_number: after [add("Milk"), add(" Eggs ")] tasks == [
  Task(id: 1, title: "Milk", done: false),
  Task(id: 2, title: "Eggs", done: false),
]
test needs_words: Todo().after(add("  ")) fails NoWords

view Front(todo: Todo) {
  Page(title: "To do") {
    Column(gap: Medium) {
      if todo.tasks.is_empty() { Words("Nothing to do.") }
      for task in todo.tasks keyed task.id { Words(task.title) }
    }
  }
}
test Front(Todo()).read() == ["To do", "Nothing to do."]

fn main(screen: system.Screen) { screen.run(Front) }
```

The parts:

- **`app Todo "..."`** declares the program's one app and says what it is for. The `state` lines under it are everything the program remembers, each with a type and a starting value. They also become the fields of a record type named `Todo`, and `Todo()` is that record with its starting values.
- **`type Task`** is a record. Each task has an `id`, which the choice `own_number` explains.
- **`action add`** is the only code so far that can change the state. Inside an action, state is read and assigned by its bare name. An action can fail, and one that fails changes nothing, whatever it had assigned before it failed.
- **`view Front(todo: Todo)`** says what the screen shows for a state. It lists elements from the standard library: a `Page` holding a `Column`, which holds `Words`. An `if` shows its lines when the condition holds, and a `for` shows its lines once for each item.
- **`main`** asks for a `system.Screen`, the access that shows views, and hands `screen.run` the view of the whole app.

Three tests stand beside the code. `test after [actions] condition` runs actions in order from the starting state and checks a condition on the state. `Todo().after(add("  "))` applies one action to a state and gives the new state, or the action's error. `Front(Todo()).read()` gives the lines of a view as a screen reader would say them.

```console
$ lidra check todo.lid
OK: 1 app, 1 function, 1 action, 1 view, 3 tests (3 run)
Layers: page yes. terminal yes. window yes. phone yes. native window yes.
native: yes. page: yes. wasm: no, it has a Screen. phone: no, it does not list phone (todo.lid:1).
```

For a program with a screen, `check` prints one more line. `Layers` says which places can show every element and look the views use. This app can be drawn everywhere.

`lidra draw` prints the first screen as rows of characters:

```console
$ lidra draw todo.lid --rows 5 --columns 40
  To do

  Nothing to do.


```

### Why each task has a number

A first draft of the view had no `id` and looped with `for task in todo.tasks { ... }`. The checker refused it:

```console
$ lidra check todo.lid
todo.lid:27:19: a for in a view ends with keyed, so that each line keeps its own memory
        for task in todo.tasks { Words(task.title) }
                    ^
  try: for task in todo.tasks keyed task
  app Todo: A to-do list on a screen that is still there tomorrow.
```

A row on a screen can hold things of its own: a cursor, a half-typed word, a scroll position. When a task is removed, the screen must know which row went, so that the rows below keep what is theirs. The key after `keyed` tells it. A task's title can change and its place in the list can change, so neither is a good key. A number that is given once and never reused is, and `made` counts how many were ever given. That decision is the choice `own_number`, and the `after` test proves it. [Loops are keyed](../screens/views.md#loops-are-keyed) has the details.

## Step 2: typing a task

The screen needs a box to type in and a button. The half-typed text has to live somewhere while the person types. It could be a `state` of the app. But the app's state is what the program is about, and what will be saved later. A draft is neither. It belongs to the box.

Add a rule and a choice under the app line, before its states:

```lidra
  rule draft_kept "Words that could not be added are still in their box."
  choice draft_in_view "A half-typed task belongs to its box. Keeping it in the app lost: every letter would be saved."
```

Add a view with state of its own under `Front`:

```lidra
view EntryBar(label: Text, send: fn(Text) -> Action)
  keeps draft_kept, draft_in_view
{
  state draft: Text = ""
  action typed(words: Text) { draft = words }
  action submit() -> Action {
    const sent = send(draft)
    draft = ""
    sent
  }
  Row(gap: Small, align: Middle) {
    Field(label, text: draft, change: Some(typed), enter: Some(submit()))
    Button(label: "Add", press: submit(), tone: Strong)
  }
}
```

A view can declare `state` and `action`s like an app does. They belong to this one place on the screen, and nothing outside the view can see them.

- **`typed`** stores each letter. `Field` calls `change` with the new text at every keystroke.
- **`submit`** is an action that gives back an action. It calls `send(draft)`, which makes an action of the app, empties the draft, and gives the app's action back to be run in the same step.
- **`send: fn(Text) -> Action`** is an input of the view. `EntryBar` does not know about tasks. It is handed a function that turns a text into an action, and `Front` passes `add`.

Outside an action, a call of an action does not run it. `submit()` in `press: submit()` makes a value of type `Action`. The button keeps that value and sends it when pressed.

A step is all or nothing. If the app's `add` fails with `NoWords`, the whole step changes nothing, and that includes `draft = ""`. The words stay in their box. That is the rule `draft_kept`, kept without a line of code to undo anything.

Put the bar into `Front`, and update the test that reads it:

```lidra
view Front(todo: Todo) {
  Page(title: "To do") {
    Column(gap: Medium) {
      EntryBar(label: "New task", send: add)
      if todo.tasks.is_empty() { Words("Nothing to do.") }
      for task in todo.tasks keyed task.id { Words(task.title) }
    }
  }
}
test Front(Todo()).read() == ["To do", "New task:", "Add", "Nothing to do."]
```

Tests can now use the screen. Add these at the end of the file:

```lidra
test doing [
  Type(into: "New task", text: "Milk"),
  Press("Add"),
  Type(into: "New task", text: "Eggs"),
  Enter("New task"),
] shows ["Milk", "Eggs", "New task:"]
test needs_words: doing [Press("Add")] shows [
  "Type what there is to do first.",
  "Nothing to do.",
]
test draft_kept: doing [
  Type(into: "New task", text: "  "),
  Press("Add"),
] shows ["Type what there is to do first.", "New task:   "]
test {
  const screen = system.Screen.mock(steps: [Press("Add")])
  screen.run(Front)
  screen.drawn(columns: 50, rows: 8) == [
    "  To do",
    "",
    "  New task                 [ Add ]",
    "  ▸",
    "",
    "  Nothing to do.",
    "",
    " ! Type what there is to do first.",
  ]
}
```

`test doing [steps] shows [lines]` runs `main` with a mock screen, does each step, and passes when every line is on the screen. Steps find an element by its label: `Type(into: "New task", text: "Milk")` types into the field, `Press("Add")` presses the button, `Enter("New task")` presses Enter in the field. The last test uses `system.Screen.mock` directly and compares `drawn`, the rows of characters. It shows what pressing `Add` on an empty box looks like: nothing is added, and the error's message appears in a notice.

```console
$ lidra check todo.lid
OK: 1 app, 1 function, 3 actions, 2 views, 7 tests (7 run)
Not proved yet:
  choice draft_in_view: A half-typed task belongs to its box. Keeping it in the app lost: every letter would be saved.
Layers: page yes. terminal yes. window yes. phone yes. native window yes.
native: yes. page: yes. wasm: no, it has a Screen. phone: no, it does not list phone (todo.lid:1).
```

The check lists the choice that no test proves yet. An unproved choice does not fail `lidra test`, as an unproved rule would, and it is not forgotten either. Step 4 proves it, once there is saving to speak of.

```console
$ lidra draw todo.lid --rows 7 --columns 50
  To do

  New task                 [ Add ]
  ▸

  Nothing to do.

```

## Step 3: finishing, removing, clearing

Three more ways the list can change means three more actions. Add a rule first:

```lidra
  rule nothing_lost "A finished task stays on the list until it is cleared."
```

Then the actions and a small function, under `add` and its tests:

```lidra
action flip(id: Int)
  keeps nothing_lost
{
  for position, task in tasks {
    if task.id == id { tasks[position] = task.copy(done: not task.done) }
  }
}
test nothing_lost: after [add("Milk"), flip(1)] tasks == [Task(
  id: 1,
  title: "Milk",
  done: true,
)]

action remove(id: Int) {
  tasks = tasks.filter(fn(task) { task.id != id })
}

action clear_done() {
  tasks = tasks.filter(fn(task) { not task.done })
}
test nothing_lost: after [
  add("Milk"),
  add("Eggs"),
  flip(1),
  clear_done(),
] tasks.map(fn(task) { task.title }) == ["Eggs"]

fn left(tasks: List<Task>) -> Text {
  const open = tasks.filter(fn(task) { not task.done }).count
  if open == 1 { "1 task left" } else { "{open} tasks left" }
}
test left([Task(id: 1, title: "Milk", done: false)]) == "1 task left"
```

`flip` assigns to one item of the list. `task.copy(done: not task.done)` gives a task with one field changed. `remove` and `clear_done` give `tasks` a filtered list. Each action has one job, and the list of actions is the complete list of ways this program's state can change.

`left` is an ordinary function. It takes the tasks and gives a text, so a one-line test covers it.

Each task gets a row with a switch and a button. Add the view, and use it in `Front`:

```lidra
view TaskRow(task: Task) {
  Row(gap: Small, align: Middle) {
    Toggle(label: task.title, on: task.done, press: flip(task.id))
    Button(label: "Remove task {task.id}", press: remove(task.id), tone: Quiet)
  }
}
```

```lidra
view Front(todo: Todo) {
  Page(title: "To do") {
    Column(gap: Medium) {
      EntryBar(label: "New task", send: add)
      if todo.tasks.is_empty() { Words("Nothing to do.") }
      for task in todo.tasks keyed task.id { TaskRow(task) }
      Row(gap: Medium, align: Middle) {
        Words(left(todo.tasks))
        Button(label: "Clear finished", press: clear_done(), tone: Quiet)
      }
    }
  }
}
test Front(Todo()).read() == [
  "To do",
  "New task:",
  "Add",
  "Nothing to do.",
  "0 tasks left",
  "Clear finished",
]
```

`Toggle` is a switch with a label. `Button`'s `tone` says how much weight it carries: `Strong` for the main thing to do, `Quiet` for the others. The remove buttons need labels that differ, because tests and assistive technology find an element by its label.

Replace the tests at the end of the file with these:

```lidra
test doing [
  Type(into: "New task", text: "Milk"),
  Press("Add"),
  Type(into: "New task", text: "Eggs"),
  Enter("New task"),
  Press("Milk"),
] shows ["Milk: on", "Eggs: off", "1 task left"]
test own_number: doing [
  Type(into: "New task", text: "Milk"),
  Press("Add"),
  Type(into: "New task", text: "Eggs"),
  Press("Add"),
  Press("Remove task 1"),
  Type(into: "New task", text: "Tea"),
  Press("Add"),
] shows ["Eggs: off", "Remove task 2", "Tea: off", "Remove task 3"]
test needs_words: doing [Press("Add")] shows [
  "Type what there is to do first.",
  "Nothing to do.",
]
test draft_kept: doing [
  Type(into: "New task", text: "  "),
  Press("Add"),
] shows ["Type what there is to do first.", "New task:   "]
test {
  const screen = system.Screen.mock(steps: [
    Type(into: "New task", text: "Milk"),
    Press("Add"),
    Type(into: "New task", text: "Eggs"),
    Press("Add"),
    Press("Milk"),
  ])
  screen.run(Front)
  screen.drawn(columns: 50, rows: 10) == [
    "  To do",
    "",
    "  New task                 [ Add ]",
    "  ▸",
    "",
    "  [x] Milk [ Remove task 1 ]",
    "",
    "  [ ] Eggs [ Remove task 2 ]",
    "",
    "  1 task left  [ Clear finished ]",
  ]
}
```

The second test proves `own_number` on the screen: after task 1 is removed, the next task is number 3, and the row of task 2 is still the row of task 2. The last test draws the screen after two tasks were added and the first was ticked.

```console
$ lidra test todo.lid
OK: 1 app, 2 functions, 6 actions, 3 views, 11 tests (11 run)
Not proved yet:
  choice draft_in_view: A half-typed task belongs to its box. Keeping it in the app lost: every letter would be saved.
Layers: page yes. terminal yes. window yes. phone yes. native window yes.
```

### Break the rule

Suppose `flip` were written to drop a finished task at once:

```lidra
  tasks = tasks.filter(fn(task) { task.id != id })
```

```console
$ lidra test todo.lid
todo.lid:36:1: test failed
  test nothing_lost: after [add("Milk"), flip(1)] tasks == [Task(
  ^
  after [add("Milk"), flip(1)] tasks gave []
  expected [Task(id: 1, title: "Milk", done: true)]
  rule nothing_lost: A finished task stays on the list until it is cleared.
  app Todo: A to-do list on a screen that is still there tomorrow.
todo.lid:109:1: test failed
  test doing [
  ^
  Milk: on is not on the screen
  it shows: "To do", "New task:", "Add", "Eggs: off", "Remove task 2", "1 task left", "Clear finished"
  app Todo: A to-do list on a screen that is still there tomorrow.
...
```

The first failure names the rule. The second says which line is missing and lists what the screen shows instead, in the form a `doing` test reads it. Put the loop back.

## Step 4: still there tomorrow

The goal says the list is still there tomorrow. `screen.run` takes two more values for that: `start`, the state to begin with, and `save`, a function called in every step that ran an action of the app.

Add a rule, a record for what is kept, and an error for the tests:

```lidra
  rule shown_is_saved "A change that could not be saved is not made."
```

```lidra
type Kept {
  tasks: List<Task>
  made: Int
}
```

```lidra
error DiskFull "There is no room to save."
```

Add the functions that load and save, and change `main`:

```lidra
fn load(files: system.Files) -> Todo fails FileError, BadJson {
  match files.read_text("todo.json") {
    text => restored(try Json.read(text))
    NoSuchFile => Todo()
    FileError as problem => fail problem
  }
}

fn restored(kept: Kept) -> Todo { Todo(tasks: kept.tasks, made: kept.made) }

fn save(files: system.Files, todo: Todo) fails FileError {
  const kept = Kept(tasks: todo.tasks, made: todo.made)
  try files.write_text(name: "todo.json", text: Json.write(kept))
}
test {
  const files = system.Files.mock([:])
  const task = Task(id: 1, title: "Milk", done: true)
  save(files, todo: Todo(tasks: [task], made: 1))
  load(files).tasks == [task]
  load(files).made == 1
}
test load(system.Files.mock([:])) == Todo()

fn run(screen: system.Screen, files: system.Files) fails FileError, BadJson {
  const here = files.inside(".")
  screen.run(
    Front,
    start: try load(here),
    save: fn(todo) { try save(files: here, todo) },
  )
}

fn main(screen: system.Screen, files: system.Files) exits 1 {
  match run(screen, files) {
    FileError | BadJson as problem => system.exit(1, saying: problem.message)
  }
}
```

`Json.write` turns a record into JSON text, and `Json.read` turns text back into the type the code expects, here `Kept`, failing with `BadJson` if the text does not fit. No field is listed by hand.

`load` handles one error itself: a first run finds no file, and that means an empty list. Other trouble is passed on. `main` asks for `system.Files`, narrows it to the current folder with `inside`, and hands it to both functions. Two tests under `save` run both with `system.Files.mock`, a stand-in that keeps files in memory.

Saving is part of the step. If `save` fails, the step changes nothing: the screen shows the error and the state it showed before. Nobody ever looks at a list that is not on disk. That is `shown_is_saved`, and the two tests at the end of the file prove it and the choice from step 2:

```lidra
test shown_is_saved {
  const screen = system.Screen.mock(steps: [
    Type(into: "New task", text: "Milk"),
    Press("Add"),
  ])
  screen.run(
    Front,
    save: fn(_) { fail DiskFull },
  )
  const lines = screen.read()
  lines.contains(
    "There is no room to save.",
  ) and lines.contains("Nothing to do.")
}
test draft_in_view {
  const screen = system.Screen.mock(steps: [Type(
    into: "New task",
    text: "Milk",
  )])
  screen.run(
    Front,
    save: fn(_) { fail DiskFull },
  )
  screen.read().contains("New task: Milk")
}
```

Both tests run the app with a `save` that always fails. In the first, a task is added: the screen tells the person and still shows an empty list. In the second, only typing happens: no error appears, because typing changes the view's state and not the app's, so `save` is never called. That is the proof of `draft_in_view`.

```console
$ lidra test todo.lid
OK: 1 app, 6 functions, 6 actions, 3 views, 14 tests (14 run)
Layers: page yes. terminal yes. window yes. phone yes. native window yes.
```

Nothing is listed as not proved any more.

## Step 5: run it

The app line can say where the app runs. Add `on` with two places:

```lidra
app Todo on page, terminal "A to-do list on a screen that is still there tomorrow."
```

The app opens in the first place listed, a page in the browser. `lidra run` checks and tests the file, builds the program, serves the page and prints its address:

```console
$ lidra run todo.lid
Showing Todo at http://127.0.0.1:44069/#zyNOm_1H5VPf73yUbW2q1LgPvyiL2NdR
```

The port and the key after `#` differ on every run. The program keeps serving the page until it is stopped.

Listing `terminal` lets the same app run in a terminal. `--on terminal` draws it there with keys to move and press. `--on lines` prints plain lines with numbered choices, a form made for screen readers and for AI agents, and one that can be shown here. The answers are piped in: `1` picks the field, the next line is typed into it, `4` ticks Milk and `3` clears what is finished.

```console
$ printf '1\nMilk\n1\nEggs\n4\n3\n' | lidra run todo.lid --on lines
To do
[1] New task:
[2] Add
Nothing to do.
0 tasks left
[3] Clear finished
Type the words, or nothing to empty it.
Gone: Nothing to do.
[4] Milk: off
[5] Remove task 1
1 task left
Type the words, or nothing to empty it.
[6] Eggs: off
[7] Remove task 2
2 tasks left
[4] Milk: on
1 task left
Gone: [4] Milk: on
Gone: [5] Remove task 1
```

Every step that changed the list saved it:

```console
$ cat todo.json
{"tasks":[{"id":2,"title":"Eggs","done":false}],"made":2}
```

Run it again and the list is there:

```console
$ printf '8\n' | lidra run todo.lid --on lines
To do
[1] New task:
[2] Add
[3] Eggs: off
[4] Remove task 2
1 task left
[5] Clear finished
Type one of the numbers, or nothing to read everything again.
```

`lidra build todo.lid` writes a native program, `todo`, that shows the same app without `lidra`. [Where a program runs](../platforms/overview.md) covers each place, how an app that names none picks one, and the options of `run` and `build`.

## The finished program

```lidra
app Todo on page, terminal "A to-do list on a screen that is still there tomorrow."
  rule needs_words "A task with no words is not added."
  rule nothing_lost "A finished task stays on the list until it is cleared."
  rule draft_kept "Words that could not be added are still in their box."
  rule shown_is_saved "A change that could not be saved is not made."
  choice own_number "Each task keeps the number it was given. Its place in the list lost: a row would take over what belonged to the row removed above it."
  choice draft_in_view "A half-typed task belongs to its box. Keeping it in the app lost: every letter would be saved."
  state tasks: List<Task> = []
  state made: Int = 0

type Task {
  id: Int
  title: Text
  done: Bool
}

type Kept {
  tasks: List<Task>
  made: Int
}

error NoWords "Type what there is to do first."
error DiskFull "There is no room to save."

action add(title: Text) fails NoWords
  keeps needs_words, own_number
{
  if title.words().is_empty() { fail NoWords }
  made += 1
  tasks = tasks.add(Task(id: made, title: title.trimmed(), done: false))
}
test own_number: after [add("Milk"), add(" Eggs ")] tasks == [
  Task(id: 1, title: "Milk", done: false),
  Task(id: 2, title: "Eggs", done: false),
]
test needs_words: Todo().after(add("  ")) fails NoWords

action flip(id: Int)
  keeps nothing_lost
{
  for position, task in tasks {
    if task.id == id { tasks[position] = task.copy(done: not task.done) }
  }
}
test nothing_lost: after [add("Milk"), flip(1)] tasks == [Task(
  id: 1,
  title: "Milk",
  done: true,
)]

action remove(id: Int) {
  tasks = tasks.filter(fn(task) { task.id != id })
}

action clear_done() {
  tasks = tasks.filter(fn(task) { not task.done })
}
test nothing_lost: after [
  add("Milk"),
  add("Eggs"),
  flip(1),
  clear_done(),
] tasks.map(fn(task) { task.title }) == ["Eggs"]

fn left(tasks: List<Task>) -> Text {
  const open = tasks.filter(fn(task) { not task.done }).count
  if open == 1 { "1 task left" } else { "{open} tasks left" }
}
test left([Task(id: 1, title: "Milk", done: false)]) == "1 task left"

view Front(todo: Todo) {
  Page(title: "To do") {
    Column(gap: Medium) {
      EntryBar(label: "New task", send: add)
      if todo.tasks.is_empty() { Words("Nothing to do.") }
      for task in todo.tasks keyed task.id { TaskRow(task) }
      Row(gap: Medium, align: Middle) {
        Words(left(todo.tasks))
        Button(label: "Clear finished", press: clear_done(), tone: Quiet)
      }
    }
  }
}
test Front(Todo()).read() == [
  "To do",
  "New task:",
  "Add",
  "Nothing to do.",
  "0 tasks left",
  "Clear finished",
]

view EntryBar(label: Text, send: fn(Text) -> Action)
  keeps draft_kept, draft_in_view
{
  state draft: Text = ""
  action typed(words: Text) { draft = words }
  action submit() -> Action {
    const sent = send(draft)
    draft = ""
    sent
  }
  Row(gap: Small, align: Middle) {
    Field(label, text: draft, change: Some(typed), enter: Some(submit()))
    Button(label: "Add", press: submit(), tone: Strong)
  }
}

view TaskRow(task: Task) {
  Row(gap: Small, align: Middle) {
    Toggle(label: task.title, on: task.done, press: flip(task.id))
    Button(label: "Remove task {task.id}", press: remove(task.id), tone: Quiet)
  }
}

fn load(files: system.Files) -> Todo fails FileError, BadJson {
  match files.read_text("todo.json") {
    text => restored(try Json.read(text))
    NoSuchFile => Todo()
    FileError as problem => fail problem
  }
}

fn restored(kept: Kept) -> Todo { Todo(tasks: kept.tasks, made: kept.made) }

fn save(files: system.Files, todo: Todo) fails FileError {
  const kept = Kept(tasks: todo.tasks, made: todo.made)
  try files.write_text(name: "todo.json", text: Json.write(kept))
}
test {
  const files = system.Files.mock([:])
  const task = Task(id: 1, title: "Milk", done: true)
  save(files, todo: Todo(tasks: [task], made: 1))
  load(files).tasks == [task]
  load(files).made == 1
}
test load(system.Files.mock([:])) == Todo()

fn run(screen: system.Screen, files: system.Files) fails FileError, BadJson {
  const here = files.inside(".")
  screen.run(
    Front,
    start: try load(here),
    save: fn(todo) { try save(files: here, todo) },
  )
}

fn main(screen: system.Screen, files: system.Files) exits 1 {
  match run(screen, files) {
    FileError | BadJson as problem => system.exit(1, saying: problem.message)
  }
}

test doing [
  Type(into: "New task", text: "Milk"),
  Press("Add"),
  Type(into: "New task", text: "Eggs"),
  Enter("New task"),
  Press("Milk"),
] shows ["Milk: on", "Eggs: off", "1 task left"]
test own_number: doing [
  Type(into: "New task", text: "Milk"),
  Press("Add"),
  Type(into: "New task", text: "Eggs"),
  Press("Add"),
  Press("Remove task 1"),
  Type(into: "New task", text: "Tea"),
  Press("Add"),
] shows ["Eggs: off", "Remove task 2", "Tea: off", "Remove task 3"]
test needs_words: doing [Press("Add")] shows [
  "Type what there is to do first.",
  "Nothing to do.",
]
test draft_kept: doing [
  Type(into: "New task", text: "  "),
  Press("Add"),
] shows ["Type what there is to do first.", "New task:   "]
test shown_is_saved {
  const screen = system.Screen.mock(steps: [
    Type(into: "New task", text: "Milk"),
    Press("Add"),
  ])
  screen.run(
    Front,
    save: fn(_) { fail DiskFull },
  )
  const lines = screen.read()
  lines.contains(
    "There is no room to save.",
  ) and lines.contains("Nothing to do.")
}
test draft_in_view {
  const screen = system.Screen.mock(steps: [Type(
    into: "New task",
    text: "Milk",
  )])
  screen.run(
    Front,
    save: fn(_) { fail DiskFull },
  )
  screen.read().contains("New task: Milk")
}
```

### Look at its intent

```console
$ lidra intent todo.lid
app Todo: A to-do list on a screen that is still there tomorrow.
  rule needs_words: A task with no words is not added.
    kept by action add
    proved by the tests on lines 36 and 164
  rule nothing_lost: A finished task stays on the list until it is cleared.
    kept by action flip
    proved by the tests on lines 45 and 58
  rule draft_kept: Words that could not be added are still in their box.
    kept by view EntryBar
    proved by the test on line 168
  rule shown_is_saved: A change that could not be saved is not made.
    no code says it keeps this
    proved by the test on line 172
  choice own_number: Each task keeps the number it was given. Its place in the list lost: a row would take over what belonged to the row removed above it.
    kept by action add
    proved by the tests on lines 32 and 155
  choice draft_in_view: A half-typed task belongs to its box. Keeping it in the app lost: every letter would be saved.
    kept by view EntryBar
    proved by the test on line 186
app Todo
  state tasks: List<Task>
  state made: Int
  action add(title: Text) keeps needs_words and own_number
  action flip(id: Int) keeps nothing_lost
  action remove(id: Int)
  action clear_done()
view EntryBar
  state draft: Text
  action typed(words: Text)
  action submit() gives back an action of the app
Field keeps its own text and cursor
```

For an app, `lidra intent` also lists the state and every action: the complete list of ways the program can change. `shown_is_saved` is kept by no code of this file. The step of `screen.run` keeps it, and the test proves that the program relies on it correctly.

## What this project used

| Idea | Where | Read more |
| --- | --- | --- |
| `app`, `state`, `action`, `after` | Steps 1 and 3 | [Apps: state and actions](../guide/apps.md) |
| `view`, elements, `keyed` loops | Steps 1 and 3 | [Views](../screens/views.md), [Elements](../screens/elements.md) |
| A view's own state, an action that gives back an action | Step 2 | [A view's own state](../screens/view-state.md) |
| One step, all or nothing | Steps 2 and 4 | [Screens overview](../screens/overview.md#one-step-all-or-nothing) |
| `test doing ... shows`, `system.Screen.mock`, `read`, `drawn` | Steps 1 to 4 | [Testing a screen](../screens/testing.md) |
| `start`, `save`, `Json`, `system.Files` | Step 4 | [JSON](../library/json.md), [Files](../library/files.md) |
| Places and `on` | Step 5 | [Where a program runs](../platforms/overview.md) |

Things to try next: let a task be renamed in place with a `Field` whose `done` sends a `rename` action, as the example printed by `lidra guide todo_screen` does. Give the screen colors and spacing with [looks](../screens/looks.md). Keep the list in the folder the system gives the app with `files.of_app("Todo")`.

## See also

- [Screens overview](../screens/overview.md)
- [Apps, actions and views](../reference/apps-and-views.md) in the language reference
- [lidra draw](../tool/draw.md)
- [Worked project: split a bill in the terminal](project-bill.md)
- [Layout](../screens/layout.md)
