goal Todo "A to-do list on a screen that is still there tomorrow."
  rule needs_words "A task with no words is not added."
  rule draft_kept "Words that could not be added are still in their box."
  choice own_number "Each task keeps the number it was given. Its place in the list lost: a row would take over what belonged to the row removed above it."
  choice draft_in_view "A half-typed task belongs to its box. Keeping it in the app lost: every letter would be saved."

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
      EntryBar(label: "New task", send: add)
      if todo.tasks.is_empty() { Words("Nothing to do.") }
      for task in todo.tasks keyed task.id { Words(task.title) }
    }
  }
}
test Front(Todo()).read() == ["To do", "New task:", "Add", "Nothing to do."]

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
    draft = "x"
    Field(label, text: draft, change: Some(typed), enter: Some(submit()))
    Button(label: "Add", press: submit(), tone: Strong)
  }
}

fn main(screen: Screen) { screen.run(Front) }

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
  const screen = Screen.mock(steps: [Press("Add")])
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
