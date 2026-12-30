goal Board "Show two lists side by side where there is room, and one under the other where there is not."

app Board for Board
  state todo: List<Text> = ["Write", "Review"]
  state done: List<Text> = ["Plan"]

const ours = standard_theme().copy(roomy: 600)

view Names(title: Text, names: List<Text>) {
  Column(gap: Tiny, look: [Fill(Panel), Pad(Small), Share(1)]) {
    Words(title, tone: Strong)
    for name in names keyed name { Words(name) }
  }
}

view Front(board: Board) {
  Page(title: "Board") {
    Row(gap: Medium, look: [Narrow([Hidden])]) {
      Names(title: "To do", names: board.todo)
      Names(title: "Done", names: board.done)
    }
    Column(gap: Medium, look: [Roomy([Hidden])]) {
      Names(title: "To do", names: board.todo)
      Names(title: "Done", names: board.done)
    }
  }
}

fn main(screen: Screen) { screen.run(Front, theme: ours) }

test {
  const screen = Screen.mock(steps: [], width: 400)
  screen.run(Front, theme: ours)
  screen.read() == ["Board", "To do", "Write", "Review", "Done", "Plan"]
}
