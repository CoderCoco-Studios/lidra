goal Game "Say how two dice can fall."

module Fast for Game

import ways from c "dice.h" for Game
  unsafe "Runs for every frame."

fn main(terminal: Terminal) fails CError {
  terminal.print("{try ways(sides: 6, dice: 3)}")
}
