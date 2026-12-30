goal Town "Show the places of a town at their own spots."

app Town for Town
  state chosen: Text = "Nothing chosen"
  state spots: List<Site> = [
    Site(name: "Mill", across: 16, down: 16),
    Site(name: "Harbor", across: 160, down: 64),
  ]

type Site {
  name: Text
  across: Decimal
  down: Decimal
}

action choose(name: Text) { chosen = name }

view Pin(spot: Site) {
  Column(look: [Shift(across: spot.across, down: spot.down)]) {
    Button(label: spot.name, press: choose(spot.name))
  }
}

view Front(town: Town) {
  Page(title: "Town") {
    Stack(look: [Width(320), Height(128), Fill(Panel)]) {
      for spot in town.spots keyed spot.name { Pin(spot) }
      Words(
        "2 places",
        look: [Placed(across: End, down: Start), Fill(Accent), Pad(Tiny)],
      )
      Words(
        town.chosen,
        look: [Placed(across: Stretch, down: End), Fill(Well), Pad(Tiny)],
      )
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("Harbor")] shows ["Harbor"]
