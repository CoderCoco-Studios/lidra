goal Todo "A to-do list on a screen that is still there tomorrow."
  rule needs_words "A task with no words is not added."

app Todo for Todo
  state tasks: List<Task> = []

type Task {
  title: Text
  done: Bool
}

error NoWords "Type what there is to do first."

action add(title: Text) fails NoWords
  keeps needs_words
{
  if title.words().is_empty() { fail NoWords }
  tasks = tasks.add(Task(title: title.trimmed(), done: false))
}
test after [add("Milk"), add(" Eggs ")] tasks.map(fn(task) { task.title }) == [
  "Milk",
  "Eggs",
]

view Front(todo: Todo) {
  Page(title: "To do") {
    Column(gap: Medium) {
      if todo.tasks.is_empty() { Words("Nothing to do.") }
      for task in todo.tasks { Words(task.title) }
    }
  }
}
test Front(Todo()).read() == ["To do", "Nothing to do."]

fn main(screen: Screen) {
  const milk = Task(title: "Milk", done: false)
  screen.run(Front, start: Todo(tasks: [milk]))
}
