module Probe "Count."

export fn count(lines: List<Text>) -> Int {
  const seen = Locked(start: 0, why: "")
  lines.each_together(fn(_) {
    seen.change(fn(n) { n + 1 })
  })
  seen.value
}
