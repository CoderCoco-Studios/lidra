goal Game "Say how two dice can fall."
  rule pairs "Two dice of six sides fall in 36 ways."

module Game for Game

import ways, die_name, highest from c "dice.h" for Game

fn pairs(sides: Int32) -> Int32 fails CError { try ways(sides, dice: 2) }

fn main(terminal: Terminal) fails CError {
  const die = (try die_name(6)) else "a die"
  terminal.print(
    "{die}: {try pairs(6)} ways, at most {try highest(sides: 6, dice: 2)}",
  )
  match ways(sides: 0, dice: 2) {
    CError(library, name, code, said) => terminal.print(
      "{library} {name} code {code}: {said}",
    )
    count => terminal.print("{count}")
  }
}

test pairs: pairs(6) == 36
