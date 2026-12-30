goal Dice "Roll two dice and say when."
  rule fair "Each die shows a number from 1 to 6."

module Dice for Dice

fn roll(random: Random) -> Int
  keeps fair
{
  random.whole(1 to 6) + random.whole(1 to 6)
}
test fair: for any seed in 1 to 50 {
  const sum = roll(Random.mock(seed))
  sum >= 2 and sum <= 12
}

fn line(random: Random, clock: Clock) -> Text {
  "Rolled {roll(random)} on {clock.today().to_text()}."
}
test line(
  random: Random.mock(seed: 1),
  clock: Clock.mock(),
) == "Rolled 8 on 2000-01-01."

fn main(terminal: Terminal, random: Random, clock: Clock) {
  terminal.print(line(random, clock))
}
