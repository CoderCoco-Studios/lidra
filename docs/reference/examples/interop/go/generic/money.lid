goal Guests "Invite each guest once."

module Money for Guests

import sum from go "github.com/samber/lo" for Guests

fn main(terminal: Terminal) fails GoError {
  const prices: List<Decimal> = [1.20, 2.30]
  terminal.print("{try sum(prices)}")
}
