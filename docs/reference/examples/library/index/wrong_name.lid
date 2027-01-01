module WrongName "Show a name that a program cannot take."

type List {
  first: Text
  rest: Text
}

fn main(terminal: system.Terminal) { terminal.print("Hello.") }
