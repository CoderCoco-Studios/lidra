goal Shop "Sell tea."

module Shop for Shop

error Sold "That seat is sold."

fn sell(seat: Int) -> Int fails Sold {
  if seat == 1 { fail Sold }
  seat
}

fn twice(seat: Int) -> Int fails Sold { sell(seat) * 2 }
