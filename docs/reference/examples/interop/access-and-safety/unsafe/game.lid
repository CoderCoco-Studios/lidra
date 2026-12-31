goal Game "Say how many rolls a game of dice needs."

module Game for Game

import rolls_needed from c "dice.h" for Game
  unsafe "Runs for every frame."

fn main(terminal: Terminal) fails CError {
  const rolls = try rolls_needed(sides: 6, dice: 2)
  terminal.print("{rolls}")
}
