goal Todo "A to-do list on a screen that is still there tomorrow."
  rule needs_words "A task with no words is not added."
  choice own_number "Each task keeps the number it was given. Its place in the list lost: a row would take over what belonged to the row removed above it."

app Todo for Todo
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

fn main(screen: Screen) { screen.run(Front) }
