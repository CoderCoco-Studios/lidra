goal Chance "Show what Random and Dice give."

module Chance for Chance

fn winner(random: Random, names: List<Text>) -> Text {
  random.pick(from: names) else "nobody"
}
test winner(random: Random.mock(), names: []) == "nobody"
test {
  const names = ["Ann", "Bo", "Cy"]
  winner(random: Random.mock(seed: 7), names) == winner(
    random: Random.mock(seed: 7),
    names,
  )
}
test Random.mock().whole(1 to 6).within(low: 1, high: 6) == Random.mock()
  .whole(1 to 6)
test Random.mock().shuffled([1, 2, 3]).sorted() == [1, 2, 3]
test Random.mock().bytes(16).count == 16

fn rolls(dice: Dice, count: Int) -> List<Int> {
  var left = dice
  var made: List<Int> = []
  for _ in 0 until count {
    const roll = left.rolled(1 to 6)
    made = made.add(roll.number)
    left = roll.dice
  }
  made
}
test rolls(dice: Dice(seed: 7), count: 5) == rolls(
  dice: Dice(seed: 7),
  count: 5,
)

fn main(terminal: Terminal, random: Random) {
  const roll = random.whole(1 to 6)
  if roll >= 1 and roll <= 6 { terminal.print("A roll from 1 to 6.") }
  terminal.print("{random.bytes(16).count} bytes")
  terminal.print("{random.id().characters.count} characters in an id")
  terminal.print("{random.shuffled([1, 2, 3, 4]).count} cards")
  terminal.print(rolls(dice: Dice(seed: 7), count: 5).map(fn(n) { n.to_text() })
    .join(" "))
  terminal.print("{Dice(seed: 7).rolled(1 to 6).dice.seed}")
}
