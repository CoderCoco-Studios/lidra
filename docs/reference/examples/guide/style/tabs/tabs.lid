goal Tabs "Indent with tabs."

module Tabs for Tabs

export fn two() -> Int {
  const one = 1

  one + one
}
test two() == 2

const note = """
Dear reader,
  thank you.
"""
test note.lines().count == 2

fn pick(n: Int) -> Text {
  if n > 0 {
    "more"
  } else {
    const m = 0 - n
    "{m} less"
  }
}
test pick(1) == "more"
