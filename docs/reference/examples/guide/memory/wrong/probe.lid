module Probe "Count calls."

export fn counter() -> fn() -> Int {
  var count = 0
  count += 1
  fn() { count }
}
