module Result "Try what cannot cross."

export fn adder(n: Int) -> fn(Int) -> Int {
  fn(more) { n + more }
}
