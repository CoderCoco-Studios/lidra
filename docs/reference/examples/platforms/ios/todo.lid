goal Todo "Keep a short list of things to do."
  rule draft_kept "Half-typed words are still there when the phone brings the app back."

app Todo for Todo on phone, window
  state tasks: List<Text> = []

action add(title: Text) { tasks = tasks.add(title) }

view Front(todo: Todo) {
  Page(title: "To do") {
    Column(gap: Medium) {
      Entry()
      for task in todo.tasks keyed task { Words(task) }
    }
  }
}

view Entry() {
  state draft: Text = ""
  action typed(text: Text) { draft = text }
  action submit() -> Action {
    const sent = add(draft)
    draft = ""
    sent
  }
  Row(gap: Small) {
    Field(label: "New task", text: draft, change: Some(typed))
    Button(label: "Add", press: submit())
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Type(into: "New task", text: "Milk"), Press("Add")] shows ["Milk"]
test draft_kept: doing [
  Type(into: "New task", text: "Milk"),
  SetAside,
] shows ["New task: Milk"]
