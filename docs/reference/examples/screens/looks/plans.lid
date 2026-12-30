goal Plans "Let someone choose one of three plans."

app Plans for Plans
  state chosen: Text = "Solo"

action choose(name: Text) { chosen = name }

const card = [Fill(Panel), Corner(12), Pad(Medium), Shade(Soft)]

const plan_look = [
  Like(card),
  Edge(paint: Soft, wide: 1),
  Hovered([Shade(Lifted)]),
  Pressed([Scale(0.98)]),
  Focused([Edge(paint: Accent, wide: 2)]),
  Selected([Edge(paint: Accent, wide: 2), Dark([Fill(Well)])]),
  Narrow([Pad(Small)]),
]

const brand = Tint(light: 0x7A1FA2, dark: 0xE1BEE7)

fn tag(paint: Paint) -> List<Trait> {
  [Fill(paint), Corner(8), Pad(Tiny), Letter(Small), Weight(Bold)]
}

view Front(plans: Plans) {
  Page(title: "Plans") {
    Row(gap: Medium, wrap: true) {
      for name in ["Solo", "Team", "Company"] keyed name {
        Tile(
          label: name,
          press: choose(name),
          selected: Some(plans.chosen == name),
          look: plan_look,
        ) {
          Words(name, look: [Letter(Large), Weight(Bold)])
          if name == "Team" { Words("Popular", look: tag(brand)) }
        }
      }
    }
    Words("You chose {plans.chosen}.", look: [Inked(Soft)])
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("Team")] shows ["Team: on", "Solo: off", "You chose Team."]
test brand.stands_out(Paper)
test not Accent.stands_out(Alert)
