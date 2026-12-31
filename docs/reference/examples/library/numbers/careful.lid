goal Careful "Handle a number that is too big for an Int."

module Careful for Careful

fn doubled(times: Int) -> Int fails TooBig {
  var n = 1
  for _ in 0 until times { n = try n.times(2) }
  n
}
test doubled(10) == 1024
test doubled(64) fails TooBig

fn main(terminal: Terminal) {
  for times in [62, 64] {
    const line = match doubled(times) {
      n => "{n.to_text(grouped: true)}"
      TooBig as problem => problem.message
    }
    terminal.print(line)
  }
}
