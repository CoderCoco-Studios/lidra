goal Probe "Count calls."

module Probe for Probe

export fn counter() -> fn() -> Int {
  var count = 0
  count += 1
  fn() { count }
}
