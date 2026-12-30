goal Tokens "Show each kind of token."

module Tokens for Tokens

fn main(terminal: Terminal) {
  const million = 1_000_000
  const quarter = 0.25
  const big = 1.5e9
  const small = 2e-3
  const mask = 0xFF
  const bits = 0b1010
  const who = "Ann"
  terminal.print("{million} {quarter} {big} {small} {mask} {bits}")
  terminal.print(
    "Hello, {who}. Braces: \{ and \}. A quote: \". Tab:\tend. \u{1F600}",
  )
  terminal.print("{million + 1} and {who.uppercase()}")
  const note = """
  Dear {who},
    this text keeps its line breaks.
  """
  terminal.print(note)
}
