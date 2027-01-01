module Dice "Roll two dice and say when."
  rule fair "Each die shows a number from 1 to 6."

fn roll(random: system.Random) -> Int
  keeps fair
{
  random.whole(1 to 6) + random.whole(1 to 6)
}
test fair: for any seed in 1 to 50 {
  const sum = roll(system.Random.mock(seed))
  sum >= 2 and sum <= 12
}

fn line(random: system.Random, clock: system.Clock) -> Text {
  "Rolled {roll(random)} on {clock.today().to_text()}."
}
test line(
  random: system.Random.mock(seed: 1),
  clock: system.Clock.mock(),
) == "Rolled 8 on 2000-01-01."

fn main(terminal: system.Terminal, random: system.Random, clock: system.Clock) {
  terminal.print(line(random, clock))
}
