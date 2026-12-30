goal Board "Move cards between two columns by dragging them."
  rule one_place "A card is in exactly one column."

app Board for Board
  state todo: List<Text> = ["Write", "Test"]
  state done: List<Text> = ["Plan"]

action moved(card: Text, let_go: Drop)
  keeps one_place
{
  const onto = let_go.onto else return
  todo = todo.filter(fn(one) { one != card })
  done = done.filter(fn(one) { one != card })
  if onto == "Done" { done = done.add(card) } else { todo = todo.add(card) }
}

const card_look = [
  Fill(Panel),
  Pad(Small),
  Corner(8),
  Moves(Spring(bounce: 0.2)),
  Dragged([Shade(Lifted), Scale(1.05)]),
]

view Pile(name: Text, cards: List<Text>) {
  Landing(
    label: name,
    look: [Width(200), Pad(Small), Edge(paint: Soft, wide: 1)],
  ) {
    Column(gap: Small) {
      Words(name, tone: Strong)
      for card in cards keyed card {
        Drag(
          label: card,
          along: Both,
          drop: fn(let_go) { moved(card, let_go) },
          look: card_look,
        ) {
          Words(card)
        }
      }
    }
  }
}

view Front(board: Board) {
  Page(title: "Board") {
    Row(gap: Medium) {
      Pile(name: "To do", cards: board.todo)
      Pile(name: "Done", cards: board.done)
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test Front(Board()).read() == [
  "Board",
  "To do",
  "To do",
  "Write",
  "Write",
  "Test",
  "Test",
  "Done",
  "Done",
  "Plan",
  "Plan",
]
test one_place {
  const screen = Screen.mock(steps: [LetGo(
    label: "Write",
    across: 220,
    down: 0,
    onto: Some("Done"),
  )])
  screen.run(Front)
  screen.read() == [
    "Board",
    "To do",
    "To do",
    "Test",
    "Test",
    "Done",
    "Done",
    "Plan",
    "Plan",
    "Write",
    "Write",
  ]
}
test doing [LetGo(label: "Write", across: 30, down: 5, onto: None)] shows [
  "To do",
  "Write",
  "Test",
]
