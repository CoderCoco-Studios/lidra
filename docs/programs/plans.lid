goal Plans "Pick one of three plans from cards that look like ours at any width."
  rule one_chosen "Exactly one plan is chosen at any time."
  rule reads_on_both "The chosen card's words stand out in light and in dark."
  choice own_blue "Our own blue for the chosen card. The theme's accent lost: the card must match the printed price list."
  choice wraps "On a narrow screen the cards wrap under each other, lose their shadow, and the closing line is left out. A second, shorter view lost: two views of one thing drift apart."

app Plans for Plans
  state chosen: PlanId = PlanId(2)

import brand from file "fonts/Brand.ttf"
import badge from file "art/badge.png"

type PlanId: Int "Tells one plan from the others."

type Plan {
  id: PlanId
  name: Text
  price: Text
  best: Bool
}

const plans = [
  Plan(id: PlanId(1), name: "Solo", price: "5 a month", best: false),
  Plan(id: PlanId(2), name: "Team", price: "12 a month", best: true),
  Plan(id: PlanId(3), name: "Firm", price: "40 a month", best: false),
]

const blue = Tint(light: 0x1F5FBF, dark: 0x8AB4F8)
const on_blue = Tint(light: 0xFFFFFF, dark: 0x10233F)
test reads_on_both: on_blue.stands_out(blue)

const card = [Fill(Panel), Corner(12), Pad(Medium), Shade(Soft)]

const plan_look = [
  Like(card),
  Edge(paint: Soft, wide: 1),
  Share(1),
  Moves(Timed(over: 120.milliseconds, curve: EaseOut)),
  Hovered([Shade(Lifted)]),
  Pressed([Scale(0.98)]),
  Focused([Edge(paint: blue, wide: 3)]),
  Selected([Fill(blue), Inked(on_blue), Edge(paint: blue, wide: 2)]),
  Narrow([Pad(Small), Shade(Flat)]),
]

const name_look = [Face(brand), Letter(Large), Weight(Bold)]
const badge_look = [Width(24), Height(24)]
const roomy_only = [Inked(Soft), Narrow([Hidden])]

action choose(id: PlanId)
  keeps one_chosen
{
  chosen = id
}

view Front(picker: Plans)
  keeps wraps
{
  Page(title: "Plans") {
    Row(gap: Medium, wrap: true) {
      for plan in plans keyed plan.id {
        PlanCard(plan, picked: plan.id == picker.chosen)
      }
    }
    Words("Every plan can be changed later.", look: roomy_only)
  }
}
test Front(Plans()).read() == [
  "Plans",
  "Solo, 5 a month: off",
  "Team, 12 a month: on",
  "Firm, 40 a month: off",
  "Every plan can be changed later.",
]

view PlanCard(plan: Plan, picked: Bool)
  keeps own_blue
{
  Tile(
    label: "{plan.name}, {plan.price}",
    press: choose(plan.id),
    selected: Some(picked),
    look: plan_look,
  ) {
    Words(plan.name, look: name_look)
    Words(plan.price)
    if plan.best {
      Picture(label: "Most chosen", from: Packed(badge), look: badge_look)
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test one_chosen: doing [Press("Solo, 5 a month")] shows [
  "Solo, 5 a month: on",
  "Team, 12 a month: off",
  "Firm, 40 a month: off",
]
test wraps {
  const screen = Screen.mock(steps: [], width: 400)
  screen.run(Front)
  not screen.read().contains("Every plan can be changed later.")
}
