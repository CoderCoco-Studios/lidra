goal Seats "Sell the seats of a small theatre."
  rule never_twice "One seat is never sold twice."
  rule front_first "Best seats means the lowest free numbers."
  choice fixed_price "Every seat costs the same. Dearer front seats lost: the owner wants no arguments."

module Seats for Seats

const price = 12.50
const seats = 20

error SoldOut(left: Int) "Only {left} seats are left."

type Sale {
  seats: List<Int>
  cost: Decimal
}

fn free(sold: List<Int>) -> List<Int>
  keeps front_first
{
  var open: List<Int> = []
  for seat in 1 until seats {
    if !sold.contains(seat) { open.push(seat) }
  }
  return open
}
test front_first: free([1, 2, 4]).take(2) == [3, 5]
test free([]).count == 20

fn sell(sold: List<Int>, count: Int) -> Sale
  keeps never_twice, front_first, fixed_price
{
  const open = free(sold)
  if open.count < count { fail SoldOut(open.count) }
  const chosen = open.slice(0, count)
  Sale(chosen, chosen.count * price)
}
test never_twice: sell(sold: [1, 2], count: 2).seats == [3, 4]
test fixed_price: sell(sold: [], count: 3).cost == 37.50
test sell(sold: free([]), count: 1) fails SoldOut(0)

fn read_seats(line: Text) -> List<Int> {
  line.split(",").map(seat => Int(seat))
}
test read_seats("1, 2,3") == [1, 2, 3]
test read_seats("") == []

fn main(terminal: Terminal, settings: Settings) {
  const sold = read_seats(settings.words[0] else "")
  const sale = sell(sold, count: Int(settings.words[1] else "1"))
  terminal.print("Seats {sale.seats}: {sale.cost.to_text(places: 2)}")
}
