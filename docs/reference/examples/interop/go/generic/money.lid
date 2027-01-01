module Money "Invite each guest once."

import sum from go "github.com/samber/lo"

fn run(terminal: system.Terminal) fails GoError {
  const prices: List<Decimal> = [1.20, 2.30]
  terminal.print("{try sum(prices)}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}
