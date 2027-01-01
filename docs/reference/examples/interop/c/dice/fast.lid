module Fast "Say how two dice can fall."

import ways from c "dice.h"
  unsafe "Runs for every frame."

fn main(terminal: Terminal) fails CError {
  terminal.print("{try ways(sides: 6, dice: 3)}")
}
