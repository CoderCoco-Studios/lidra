module Fast "Say how two dice can fall."

import ways from c "dice.h"
  unsafe "Runs for every frame."

fn run(terminal: system.Terminal) fails CError {
  terminal.print("{try ways(sides: 6, dice: 3)}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}
