goal Self "A function value that names itself."

module Self for Self

export fn down(n: Int) -> Int {
  const step = fn(k: Int) {
    if k <= 0 { 0 } else { step(k - 1) }
  }
  step(n)
}
