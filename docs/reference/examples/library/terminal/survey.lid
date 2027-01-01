module Survey "Ask a person some questions in the terminal."

fn greet(terminal: system.Terminal) {
  match terminal.ask("Your name? ") {
    Some(name) => terminal.print("Hello, {name}.")
    None => terminal.complain("Nobody answered.")
  }
}
test {
  const terminal = system.Terminal.mock(typed: ["Ann"])
  greet(terminal)
  terminal.printed() == ["Your name? ", "Hello, Ann."]
  terminal.complained() == []
}
test {
  const terminal = system.Terminal.mock()
  greet(terminal)
  terminal.complained() == ["Nobody answered."]
}

fn total(terminal: system.Terminal) -> Int {
  var sum = 0
  for line in terminal.lines() {
    match Int(line) {
      number => sum += number
      NotANumber as problem => terminal.complain(problem.message)
    }
  }
  sum
}
test total(system.Terminal.mock(typed: ["1", "two", "", "3"])) == 4

fn main(terminal: system.Terminal) {
  greet(terminal)
  terminal.print("Type numbers, one to a line.")
  terminal.print("Sum: {total(terminal)}")
}
