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
