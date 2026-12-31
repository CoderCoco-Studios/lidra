goal Result "Try what cannot cross."

module Result for Result

export fn adder(n: Int) -> fn(Int) -> Int {
  fn(more) { n + more }
}
