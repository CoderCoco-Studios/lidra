module Halves "Find the middle of two numbers."
  rule between "The middle is never outside the two numbers."

fn middle(low: Int, high: Int) -> Int fails TooBig
  keeps between
{
  (try low.plus(high)).quotient(2)
}
test middle(low: 2, high: 6) == 4

test between: for any low: Int, high: Int {
  match middle(low, high) {
    mid => low > high or (mid >= low and mid <= high)
    TooBig => true
  }
}

fn run(terminal: system.Terminal) fails TooBig {
  const mid = try middle(low: 2, high: 6)
  terminal.print("{mid}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    TooBig as problem => system.exit(1, saying: problem.message)
  }
}
