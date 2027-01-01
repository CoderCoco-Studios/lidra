module Shop "Sell tea."

error Sold "That seat is sold."

fn sell(seat: Int) -> Int fails Sold {
  if seat == 1 { fail Sold }
  seat
}
fn again(seat: Int) -> Int fails Sold { throw Sold }
