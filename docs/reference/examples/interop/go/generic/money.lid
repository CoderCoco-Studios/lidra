module Money "Invite each guest once."

import sum from go "github.com/samber/lo"

fn main(terminal: Terminal) fails GoError {
  const prices: List<Decimal> = [1.20, 2.30]
  terminal.print("{try sum(prices)}")
}
