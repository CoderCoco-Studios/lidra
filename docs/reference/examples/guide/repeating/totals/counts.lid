goal Counts "Add up what a tea shop sold."

module Counts for Counts

fn main(terminal: Terminal) {
  const sold = [3, 5, 2]
  var total = 0
  var most = 0
  for count in sold {
    total += count
    if count > most { most = count }
  }
  const doubled = sold.map(fn(count) { count * 2 })
  const big = sold.filter(fn(count) { count > 2 })
  terminal.print("{total} {most} {doubled.sum()} {big.count}")
}
