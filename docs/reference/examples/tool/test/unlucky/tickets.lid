module Tickets "Sell the seats of a show, and never one seat twice."
  rule never_oversold "No more tickets are sold than there are seats."

const seats = 1

fn buy(sold: Locked<List<Text>>, name: Text)
  keeps never_oversold
{
  if sold.value.count < seats {
    sold.change(fn(all) { all.add(name) })
  }
}

fn none_sold() -> Locked<List<Text>> {
  Locked(start: [], why: "Every buyer reaches it.")
}

test never_oversold {
  const sold = none_sold()
  together {
    buy(sold, name: "Ana")
    buy(sold, name: "Ben")
  }
  sold.value.count == 1
}

fn main(terminal: system.Terminal) {
  const sold = none_sold()
  together {
    buy(sold, name: "Ana")
    buy(sold, name: "Ben")
  }
  const names = sold.value.join(" and ")
  terminal.print("Sold to {names}.")
}
