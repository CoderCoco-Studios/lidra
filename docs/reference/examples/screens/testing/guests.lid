app Guests "Keep the list of guests for a dinner, and who has arrived."
  rule no_blanks "A guest without a name is not added."
  rule no_twice "Nobody is on the list twice."
  rule seats_enough "There are never fewer seats than guests."
  state names: List<Text> = []
  state here: Set<Text> = Set([])
  state seats: Decimal = 4
  state showing: Option<Text> = None

error NoName "Give the guest a name."
error Twice "That guest is already on the list."
error TooFew "There are more guests than that."
error Full "Every seat is taken. Add seats first."

action add(name: Text) fails NoName, Twice, Full
  keeps no_blanks, no_twice, seats_enough
{
  const trimmed = name.trimmed()
  if trimmed.is_empty() { fail NoName }
  if names.contains(trimmed) { fail Twice }
  if names.count >= seats { fail Full }
  names = names.add(trimmed)
}

action arrive(name: Text) {
  here = if here.contains(name) { here.remove(name) } else { here.add(name) }
}

action seat(count: Decimal) fails TooFew
  keeps seats_enough
{
  if count < names.count { fail TooFew }
  seats = count.round(0)
}

action show(name: Text) { showing = Some(name) }
action close() { showing = None }

view NewGuest(send: fn(Text) -> Action) {
  state draft: Text = ""
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const sent = send(draft)
    draft = ""
    sent
  }
  Row(gap: Small, align: Middle) {
    Field(
      label: "New guest",
      text: draft,
      change: Some(typed),
      enter: Some(submit()),
    )
    Button(label: "Add", press: submit(), tone: Strong)
  }
}

view Front(guests: Guests) {
  Page(title: "Guests") {
    Column(gap: Small) {
      NewGuest(send: add)
      for name in guests.names keyed name {
        Row(gap: Small, align: Middle) {
          Toggle(
            label: name,
            on: guests.here.contains(name),
            press: arrive(name),
          )
          Button(label: "About {name}", press: show(name), tone: Quiet)
        }
      }
      Slider(
        label: "Seats",
        value: guests.seats,
        most: 12,
        change: seat,
        least: 1,
      )
      Readout(
        label: "Arrived",
        words: "{guests.here.count} of {guests.names.count}",
      )
      Words("Swipe is not needed here.", look: [Narrow([Hidden])])
    }
    if guests.showing is Some(name) {
      Sheet(title: name, close: Some(close())) {
        Words(if guests.here.contains(name) {
          "{name} is here."
        } else {
          "{name} has not arrived."
        })
      }
    }
  }
}

fn main(screen: system.Screen) { screen.run(Front) }

test Front(Guests()).read() == [
  "Guests",
  "New guest:",
  "Add",
  "Seats: 4",
  "Arrived: 0 of 0",
  "Swipe is not needed here.",
]
test doing [Type(into: "New guest", text: "Ada"), Press("Add")] shows [
  "Ada: off",
  "Arrived: 0 of 1",
]
test no_blanks: doing [Press("Add")] shows ["Give the guest a name."]
test no_twice: doing [
  Type(into: "New guest", text: "Ada"),
  Enter("New guest"),
  Type(into: "New guest", text: "Ada"),
  Enter("New guest"),
] shows ["That guest is already on the list.", "New guest: Ada"]
test seats_enough: doing [
  Type(into: "New guest", text: "Ada"),
  Enter("New guest"),
  Type(into: "New guest", text: "Bo"),
  Enter("New guest"),
  Slide(label: "Seats", value: 1),
] shows ["There are more guests than that.", "Seats: 4"]
test doing [
  Type(into: "New guest", text: "Ada"),
  Enter("New guest"),
  Press("Ada"),
  Press("About Ada"),
] shows ["Ada: on", "Ada is here.", "Arrived: 1 of 1"]
test doing [
  Type(into: "New guest", text: "Ada"),
  Enter("New guest"),
  Press("About Ada"),
  Back,
] shows ["Ada: off"]

test {
  const screen = system.Screen.mock(steps: [
    Type(into: "New guest", text: "Ada"),
    Enter("New guest"),
    Press("Ada"),
  ])
  screen.run(Front)
  screen.read() == [
    "Guests",
    "New guest:",
    "Add",
    "Ada: on",
    "About Ada",
    "Seats: 4",
    "Arrived: 1 of 1",
    "Swipe is not needed here.",
  ]
}
test {
  const screen = system.Screen.mock(steps: [], width: 400)
  screen.run(Front)
  not screen.read().contains("Swipe is not needed here.")
}
test {
  const screen = system.Screen.mock(steps: [Press("Add")])
  screen.run(Front)
  screen.drawn(columns: 44, rows: 9) == [
    "  Guests",
    "",
    "  New guest                [ Add ]",
    "  ▸",
    "  Seats ━━━━━━━━●──────────────────── 4",
    "  Arrived: 0 of 0",
    "",
    "",
    " ! Give the guest a name.",
  ]
}
