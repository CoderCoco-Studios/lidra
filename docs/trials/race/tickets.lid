goal Tickets "Sell the seats of a show, and never one seat twice."
  rule never_oversold "No more tickets are sold than there are seats."

module Tickets for Tickets

const seats = 1

fn buy(sold: Locked<List<Text>>, name: Text)
  keeps never_oversold
{
  if sold.value.count < seats {
    sold.change(fn(all) { all.add(name) })
  }
}
test never_oversold {
  const sold: Locked<List<Text>> = Locked(
    start: [],
    why: "Every buyer reaches it.",
  )
  together {
    buy(sold, name: "Ana")
    buy(sold, name: "Ben")
  }
  sold.value.count == 1
}

fn main(terminal: Terminal) {
  var twice = 0
  for _ in 1 to 20_000 {
    const sold: Locked<List<Text>> = Locked(
      start: [],
      why: "Every buyer reaches it.",
    )
    together {
      buy(sold, name: "Ana")
      buy(sold, name: "Ben")
    }
    if sold.value.count > seats { twice += 1 }
  }
  terminal.print("sold twice {twice} times in 20,000")
}
