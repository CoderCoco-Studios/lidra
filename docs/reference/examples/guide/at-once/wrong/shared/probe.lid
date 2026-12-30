goal Probe "Count."

module Probe for Probe

export fn count(lines: List<Text>) -> Int {
  const seen = Shared(start: 0, why: "Every task counts here.")
  lines.each_together(fn(_) {
    seen.change(fn(n) { n + 1 })
  })
  seen.value
}
