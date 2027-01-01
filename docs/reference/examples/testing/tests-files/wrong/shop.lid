module Shop "Sell tea."

type Cup {
  size: Int
}

fn price(cup: Cup) -> Int { cup.size * 2 }

fn main(terminal: system.Terminal) { terminal.print("{price(Cup(size: 1))}") }
