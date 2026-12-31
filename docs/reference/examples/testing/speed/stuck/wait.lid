goal Wait "Count up to a number, however long it takes."

module Wait for Wait

fn count_to(most: Int) -> Int {
  var n = 0
  while n < most { n += 1 }
  n
}
test count_to(60000000000) == 60000000000

fn main(terminal: Terminal) { terminal.print("{count_to(10)}") }
