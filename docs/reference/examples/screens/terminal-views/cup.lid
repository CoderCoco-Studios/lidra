goal Cup "Choose a size under the command, without taking the whole window."

app Cup for Cup on terminal
  state size: Text = "Medium"
  state loud: Decimal = 40

action sized(option: Text) { size = option }
action set(value: Decimal) { loud = value }

view Front(cup: Cup) {
  Column(gap: Small) {
    Choice(
      label: "Size",
      options: ["Small", "Medium", "Large"],
      chosen: cup.size,
      change: sized,
    )
    Slider(label: "Volume", value: cup.loud, most: 100, change: set)
    Words(
      "A {cup.size} cup at volume {cup.loud}.",
      look: [InTerminal([Weight(Bold)]), InWindow([Letter(Large)])],
    )
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [
  Pick(label: "Size", option: "Large"),
  Slide(label: "Volume", value: 60),
] shows ["A Large cup at volume 60."]
test {
  const screen = Screen.mock(
    steps: [Slide(label: "Volume", value: 60)],
    terminal: true,
  )
  screen.run(Front)
  screen.drawn(columns: 40, rows: 3) == [
    "[ Size: Medium ▾ ]",
    "Volume ━━━━━━━━━━━━━━━━━●────────── 60",
    "A Medium cup at volume 60.",
  ]
}
test Front(Cup()).drawn(columns: 40, rows: 3) == [
  "[ Size: Medium ▾ ]",
  "Volume ━━━━━━━━━━━●──────────────── 40",
  "A Medium cup at volume 40.",
]
