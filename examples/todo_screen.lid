app TodoScreen "A to-do list on a screen that is still there tomorrow."
  rule nothing_lost "A finished task stays on the list until it is cleared."
  rule needs_words "A task with no words is not added."
  rule shown_is_saved "A change that could not be saved is not made."
  rule typing_is_free "Typing saves nothing. Only a finished change is saved."
  rule draft_kept "Words that could not be added are still in their box."
  choice own_number "Each task keeps the number it was given. Its place in the list lost: a row would take over the cursor of the row removed above it."
  choice draft_in_view "A half-typed task belongs to its box and is gone when the window closes. Keeping it in the app lost: every letter would be saved."
  state tasks: List<Task> = []
  state made: Int = 0

type TaskId: Int "Tells one task from the others for as long as the list lives."

type Task {
  id: TaskId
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
  tasks = tasks.add(Task(id: TaskId(made), title, done: false))
}

action rename(id: TaskId, title: Text) {
  for position, task in tasks {
    if task.id == id { tasks[position] = task.copy(title) }
  }
}

action flip(id: TaskId)
  keeps nothing_lost
{
  for position, task in tasks {
    if task.id == id { tasks[position] = task.copy(done: not task.done) }
  }
}

action remove(id: TaskId) {
  tasks = tasks.filter(fn(task) { task.id != id })
}

action clear_done() {
  tasks = tasks.filter(fn(task) { not task.done })
}

view Front(todo: TodoScreen) {
  Page(title: "To do") {
    Column(gap: Medium) {
      EntryBar(label: "New task", send: add)
      if todo.tasks.is_empty() { Words("Nothing to do.") }
      for task in todo.tasks keyed task.id { TaskRow(task) }
      Button(label: "Clear finished", press: clear_done(), tone: Quiet)
    }
  }
}
test Front(TodoScreen()).read() == [
  "To do",
  "New task:",
  "Add",
  "Nothing to do.",
  "Clear finished",
]

view EntryBar(label: Text, send: fn(Text) -> Action)
  keeps typing_is_free, draft_kept, draft_in_view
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
  const number = task.id.value
  Row(gap: Small, align: Middle) {
    Toggle(label: "Task {number} done", on: task.done, press: flip(task.id))
    Field(
      label: "Task {number}",
      text: task.title,
      done: Some(fn(title) { rename(id: task.id, title) }),
    )
    Button(label: "Remove task {number}", press: remove(task.id), tone: Quiet)
  }
}

fn restored(kept: Kept) -> TodoScreen {
  TodoScreen(tasks: kept.tasks, made: kept.made)
}

fn load(files: system.Files) -> TodoScreen fails FileError, BadJson {
  match files.read_text("todo.json") {
    text => restored(try Json.read(text))
    NoSuchFile => TodoScreen()
    FileError as problem => fail problem
  }
}

fn save(files: system.Files, todo: TodoScreen) fails FileError {
  const kept = Kept(tasks: todo.tasks, made: todo.made)
  try files.write_text(name: "todo.json", text: Json.write(kept))
}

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

test needs_words: doing [Press("Add")] shows [
  "Type what there is to do first.",
  "Nothing to do.",
]
test own_number: doing [
  Type(into: "New task", text: "Milk"),
  Press("Add"),
  Type(into: "New task", text: "Eggs"),
  Enter("New task"),
  Press("Remove task 1"),
  Type(into: "Task 2", text: "Six eggs"),
  Enter("Task 2"),
] shows ["Task 2: Six eggs", "Task 2 done: off", "New task:"]
test nothing_lost: after [add("Milk"), flip(TaskId(1))] tasks.count == 1
test nothing_lost: after [
  add("Milk"),
  add("Eggs"),
  flip(TaskId(1)),
  clear_done(),
] tasks.map(fn(task) { task.title }) == ["Eggs"]
test {
  const files = system.Files.mock([:])
  const task = Task(id: TaskId(1), title: "Milk", done: true)
  save(files, todo: TodoScreen(tasks: [task], made: 1))
  load(files).tasks == [task]
}
test typing_is_free {
  const screen = system.Screen.mock(steps: [Type(
    into: "New task",
    text: "Milk",
  )])
  screen.run(
    Front,
    save: fn(_) { fail DiskFull },
  )
  screen.read() == [
    "To do",
    "New task: Milk",
    "Add",
    "Nothing to do.",
    "Clear finished",
  ]
}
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
  const told = lines.contains("There is no room to save.")
  told and lines.contains("Nothing to do.")
}
test draft_kept {
  const screen = system.Screen.mock(steps: [
    Type(into: "New task", text: "Milk"),
    Press("Add"),
  ])
  screen.run(
    Front,
    save: fn(_) { fail DiskFull },
  )
  screen.read().contains("New task: Milk")
}
