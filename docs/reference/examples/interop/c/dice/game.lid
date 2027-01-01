module Game "Say how two dice can fall."
  rule pairs "Two dice of six sides fall in 36 ways."

import ways, die_name, highest from c "dice.h"

fn pairs(sides: Int32) -> Int32 fails CError { try ways(sides, dice: 2) }

fn run(terminal: system.Terminal) fails CError {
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

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    CError as problem => system.exit(1, saying: problem.message)
  }
}

test pairs: pairs(6) == 36
