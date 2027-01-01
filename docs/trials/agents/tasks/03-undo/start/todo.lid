app Todo "A to-do list that is still there tomorrow."
  rule nothing_lost "A finished task can be shown again until it is cleared."
  rule real_number "Finishing a task that is not on the list changes nothing."
  rule shown_is_saved "A change that could not be saved is not made."
  choice one_line "Words after the program's name are run as one line, then it ends. Always asking lost: scripts could not use it."
  state tasks: List<Task> = []

type Task {
  title: Text
  progress: Progress
}

type Progress = Waiting | Done(on: Date)

error NoSuchTask(number: Int) "There is no task {number}."
error NotUnderstood "Type: add <task>, done <number>, or clear."
error DiskFull "There is no room to save."

const new_year = Date(year: 2027, month: 1, day: 5)

action add(title: Text) { tasks = tasks.add(Task(title, progress: Waiting)) }

action done(number: Int, on: Date) fails NoSuchTask
  keeps real_number, nothing_lost
{
  const task = tasks[number - 1] else fail NoSuchTask(number)
  tasks[number - 1] = task.copy(progress: Done(on))
}

action clear() {
  tasks = tasks.filter(fn(task) { task.progress is Waiting })
}

fn read(line: Text, today: Date) -> Action fails NotUnderstood {
  match line {
    "add {title}" => add(title)
    "done {number}" => match Int(number) {
      n => done(number: n, on: today)
      NotANumber => fail NotUnderstood
    }
    "clear" => clear()
    _ => fail NotUnderstood
  }
}
test read(line: "done soon", today: new_year) fails NotUnderstood

fn show(todo: Todo) -> Text {
  if todo.tasks.is_empty() { return "Nothing to do." }
  var lines: List<Text> = []
  for position, task in todo.tasks {
    lines = lines.add(shown(task, number: position + 1))
  }
  lines.join("\n")
}

fn shown(task: Task, number: Int) -> Text {
  match task.progress {
    Waiting => "{number}. {task.title}"
    Done(on) => "{number}. {task.title} (done {on.to_text()})"
  }
}

fn load(files: system.Files) -> Todo fails FileError, BadJson {
  match files.read_text("todo.json") {
    text => Todo(try Json.read(text))
    NoSuchFile => Todo()
    FileError as problem => fail problem
  }
}

fn save(files: system.Files, todo: Todo) fails FileError {
  try files.write_text(name: "todo.json", text: Json.write(todo.tasks))
}

fn once(saved: Todo, words: List<Text>, today: Date) -> Todo
  fails NotUnderstood, NoSuchTask
  keeps one_line
{
  try saved.after(read(line: words.join(" "), today))
}
test one_line {
  const changed = once(saved: Todo(), words: ["add", "Milk"], today: new_year)
  changed.tasks.count == 1
}

fn run(
  terminal: system.Terminal,
  settings: system.Settings,
  files: system.Files,
  clock: system.Clock,
)
  fails FileError, BadJson, NotUnderstood, NoSuchTask
{
  const here = files.inside(".")
  const saved = try load(here)
  if settings.words.is_empty() {
    terminal.run(
      read: fn(line) { try read(line, today: clock.today()) },
      show,
      start: saved,
      save: fn(todo) { try save(files: here, todo) },
    )
    return
  }
  const changed = try once(saved, words: settings.words, today: clock.today())
  try save(files: here, todo: changed)
  terminal.print(show(changed))
}

fn main(
  terminal: system.Terminal,
  settings: system.Settings,
  files: system.Files,
  clock: system.Clock,
)
  exits 1
{
  match run(terminal, settings, files, clock) {
    FileError | BadJson | NotUnderstood | NoSuchTask as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}

test real_number: typing ["add Milk", "done 7"] shows [
  "1. Milk",
  "There is no task 7.",
]
test nothing_lost: after [
  add("Milk"),
  done(number: 1, on: new_year),
] tasks.count == 1
test {
  const files = system.Files.mock([:])
  const task = Task(title: "Milk", progress: Waiting)
  save(files, todo: Todo([task]))
  load(files).tasks.count == 1
}
test shown_is_saved {
  const terminal = system.Terminal.mock(typed: ["add Milk"])
  terminal.run(
    read: fn(line) { try read(line, today: new_year) },
    show,
    save: fn(_) { fail DiskFull },
  )
  terminal.printed() == ["There is no room to save."]
}
