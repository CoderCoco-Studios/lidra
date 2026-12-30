goal Shop "Sell tea."

module Shop for Shop

type Cup {
  size: Int
}

fn price(cup: Cup) -> Int { cup.size * 2 }

test price(Cup.mock()) == 2
test {
  const program = main.start()
  program.read() == ["2"]
}

fn main(terminal: Terminal) { terminal.print("{price(Cup(size: 1))}") }
