goal Aside "Keep a half-written note when the phone puts the app away."
  choice drafts_stay "A draft comes back after the app is set aside, but nothing is kept while a passphrase is on the screen."

app Aside for Aside
  state sent: List<Text> = []

action send(note: Text) { sent = sent.add(note) }

view Draft(out: fn(Text) -> Action) {
  state draft: Text = ""
  state lock: Text = ""
  action typed(letters: Text) { draft = letters }
  action locked(letters: Text) { lock = letters }
  Column(gap: Small) {
    Field(label: "Note", text: draft, change: Some(typed))
    if draft.starts_with("private") {
      Field(label: "Passphrase", text: lock, change: Some(locked), kind: Secret)
    }
    Button(label: "Send", press: out(draft))
  }
}

view Front(aside: Aside) {
  Page(title: "Notes") {
    Draft(out: send)
    for at, note in aside.sent keyed at { Words(note) }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test drafts_stay: doing [
  Type(into: "Note", text: "Buy milk"),
  SetAside,
] shows ["Note: Buy milk"]
test drafts_stay: doing [
  Type(into: "Note", text: "private things"),
  Type(into: "Passphrase", text: "plum"),
  SetAside,
] shows ["Note:", "Send"]
