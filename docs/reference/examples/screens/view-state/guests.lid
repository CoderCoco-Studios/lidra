goal Guests "Keep the guest list for a dinner."
  rule no_blanks "A guest without a name is not added."
  rule typing_is_free "Typing changes no guest list. Only a finished name does."

app Guests for Guests
  state names: List<Text> = []

error NoName "Give the guest a name."

action add(name: Text) fails NoName
  keeps no_blanks
{
  if name.trimmed().is_empty() { fail NoName }
  names = names.add(name.trimmed())
}

view Front(guests: Guests) {
  Page(title: "Guests") {
    Column(gap: Medium) {
      AddName(send: add)
      for name in guests.names keyed name { Words(name) }
    }
  }
}

view AddName(send: fn(Text) -> Action)
  keeps typing_is_free
{
  state draft: Text = ""
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const sent = send(draft)
    draft = ""
    sent
  }
  Row(gap: Small, align: Middle) {
    Field(
      label: "Name",
      text: draft,
      change: Some(typed),
      enter: Some(submit()),
    )
    Button(label: "Add", press: submit(), tone: Strong)
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Type(into: "Name", text: "Ada"), Press("Add")] shows [
  "Ada",
  "Name:",
]
test no_blanks: doing [Type(into: "Name", text: "  "), Press("Add")] shows [
  "Give the guest a name.",
  "Name:   ",
]
test typing_is_free: doing [Type(into: "Name", text: "Ada")] shows ["Name: Ada"]
