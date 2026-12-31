goal Probe "Count."

module Probe for Probe

error Odd "Odd."

fn next(n: Int) -> Int fails Odd {
  if n == 3 { fail Odd }
  n + 1
}

export fn count(lines: List<Text>) -> Int fails Odd {
  const seen = Locked(start: 0, why: "Every task counts here.")
  try lines.each_together(fn(_) {
    seen.change(fn(n) { try next(n) })
  })
  seen.value
}
