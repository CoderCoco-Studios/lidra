module Chance "Show what Random and Dice give."

fn winner(random: system.Random, names: List<Text>) -> Text {
  random.pick(from: names) else "nobody"
}
test winner(random: system.Random.mock(), names: []) == "nobody"
test {
  const names = ["Ann", "Bo", "Cy"]
  winner(random: system.Random.mock(seed: 7), names) == winner(
    random: system.Random.mock(seed: 7),
    names,
  )
}
test system.Random.mock()
  .whole(1 to 6)
  .within(low: 1, high: 6) == system.Random.mock().whole(1 to 6)
test system.Random.mock().shuffled([1, 2, 3]).sorted() == [1, 2, 3]
test system.Random.mock().bytes(16).count == 16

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

fn main(terminal: system.Terminal, random: system.Random) {
  const roll = random.whole(1 to 6)
  if roll >= 1 and roll <= 6 { terminal.print("A roll from 1 to 6.") }
  terminal.print("{random.bytes(16).count} bytes")
  terminal.print("{random.id().characters.count} characters in an id")
  terminal.print("{random.shuffled([1, 2, 3, 4]).count} cards")
  terminal.print(rolls(dice: Dice(seed: 7), count: 5).map(fn(n) { n.to_text() })
    .join(" "))
  terminal.print("{Dice(seed: 7).rolled(1 to 6).dice.seed}")
}
