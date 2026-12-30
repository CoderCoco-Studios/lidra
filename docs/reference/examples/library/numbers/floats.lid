goal Floats "Show how Float values behave and are written."

module Floats for Floats

fn main(terminal: Terminal) {
  const zero = Float(0)
  const one = Float(1)
  const none = zero / zero
  terminal.print("{one / zero} {zero - one / zero} {none}")
  terminal.print(
    "{Float(100)} {Float(0.1)} {Float(1.5e300)} {Float(1e21)} {Float(0.000001)}",
  )
  terminal.print(
    "{Float(2).sqrt()} {one.exp()} {Float.angle(up: 1, across: 1)}",
  )
  if (Float(0.1) + Float(0.2)).near(other: Float(0.3), within: 0.000001) {
    terminal.print("Near enough.")
  }
  if not (none < one) and not (none > one) {
    terminal.print("NaN has no order.")
  }
}
