goal Shop "Sell tea."

module Shop for Shop

error Sold "That seat is sold."

fn sell(seat: Int) -> Int fails Sold {
  if seat == 1 { fail Sold }
  seat
}

error Closed "The shop is closed."

fn open_sell(seat: Int) -> Int fails Sold, Closed {
  if seat == 0 { fail Closed }
  try sell(seat)
}

fn cost(seat: Int) -> Int {
  match open_sell(seat) {
    sold => sold * 10
    Sold => 0
  }
}
