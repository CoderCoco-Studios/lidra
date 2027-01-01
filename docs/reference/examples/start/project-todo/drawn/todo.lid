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
test {
  const screen = system.Screen.mock(steps: [
    Type(into: "New task", text: "Milk"),
    Press("Add"),
    Type(into: "New task", text: "Eggs"),
    Press("Add"),
    Press("Milk"),
  ])
  screen.run(Front)
  screen.drawn(columns: 50, rows: 10) == []
}
test {
  const screen = system.Screen.mock(steps: [Press("Add")])
  screen.run(Front)
  screen.drawn(columns: 50, rows: 10) == []
}
