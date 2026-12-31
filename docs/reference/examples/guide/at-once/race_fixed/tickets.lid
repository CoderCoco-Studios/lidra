goal Tickets "Sell the seats of a small hall."
  rule never_oversold "No more tickets are sold than there are seats."

module Tickets for Tickets

const seats = 1

fn buy(sold: Locked<List<Text>>, name: Text)
  keeps never_oversold
{
  sold.change(fn(all) {
    if all.count < seats { all.add(name) } else { all }
  })
}
test never_oversold {
  const sold: Locked<List<Text>> = Locked(
    start: [],
    why: "Every buyer's task adds to the one list of sold seats.",
  )
  together {
    buy(sold, name: "Ana")
    buy(sold, name: "Ben")
  }
  sold.value.count == 1
}
