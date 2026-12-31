goal Swipe "Remove a message by swiping it away."
  rule far_enough "A message goes only when it was swiped at least 120 points, or thrown fast."

app Swipe for Swipe
  state messages: List<Text> = ["Lunch?", "Call back", "Invoice"]

fn goes(let_go: Drop) -> Bool
  keeps far_enough
{
  let_go.across.size() >= 120 or let_go.speed_across.size() >= 800
}
test far_enough: goes(Drop(
  across: 10,
  down: 0,
  speed_across: 900,
  speed_down: 0,
  onto: None,
))
test far_enough: not goes(Drop(
  across: 40,
  down: 0,
  speed_across: 0,
  speed_down: 0,
  onto: None,
))

action swiped(message: Text, let_go: Drop) {
  if goes(let_go) {
    messages = messages.filter(fn(one) { one != message })
  }
}

const row_look = [
  Fill(Panel),
  Pad(Small),
  Moves(Spring(bounce: 0)),
  Leaving([Fade(0), Shift(across: 300, down: 0)]),
  Dragged([Shade(Lifted)]),
]

view Front(swipe: Swipe) {
  Page(title: "Messages") {
    Column(gap: Small) {
      for message in swipe.messages keyed message {
        Stack {
          Words(
            "Remove",
            look: [
              Placed(across: Start, down: Middle),
              Fade(0),
              Tied(to: message, from: 0, end: 120, look: [Fade(1)]),
            ],
          )
          Drag(
            label: message,
            along: Across,
            drop: fn(let_go) { swiped(message, let_go) },
            look: row_look,
          ) {
            Words(message)
          }
        }
      }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test far_enough: doing [LetGo(
  label: "Lunch?",
  across: 40,
  down: 0,
  onto: None,
)] shows ["Lunch?"]
test far_enough {
  const screen = Screen.mock(steps: [LetGo(
    label: "Lunch?",
    across: 150,
    down: 0,
    onto: None,
  )])
  screen.run(Front)
  not screen.read().contains("Lunch?")
}
