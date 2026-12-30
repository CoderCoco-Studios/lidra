goal Shop "Sell tea."

module Shop for Shop

error Sold "That seat is sold."

fn sell(seat: Int) -> Int fails Sold {
  if seat == 1 { fail Sold }
  seat
}

fn free(seat: Int) -> Bool { sell(seat) is Sold }
