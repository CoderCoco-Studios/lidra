module Game "Say how many rolls a game of dice needs."

import rolls_needed from c "dice.h"
  unsafe "Runs for every frame."

fn run(terminal: system.Terminal) fails CError {
  const rolls = try rolls_needed(sides: 6, dice: 2)
  terminal.print("{rolls}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
