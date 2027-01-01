module Tree "Hold a chain a million links long, and let it go."

type Chain = End | Link(value: Int, rest: Chain)

fn chain(length: Int) -> Chain {
  var made = End
  for n in 1 to length { made = Link(value: n, rest: made) }
  made
}

fn head(of: Chain) -> Int {
  match of {
    End => 0
    Link(value, rest: _) => value
  }
}
test head(chain(3)) == 3

fn main(terminal: system.Terminal) {
  const long = chain(1000000)
  terminal.print("The chain starts with {head(long)}.")
}
