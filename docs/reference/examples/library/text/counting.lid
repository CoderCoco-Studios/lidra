module Counting "Show the two ways to count a text."

fn main(terminal: system.Terminal) {
  for word in ["tea", "naïve", "👍🏽", "🇫🇷"] {
    const shown = word.padded_end(to: 6, with: " ")
    terminal.print(
      "{shown} characters: {word.characters.count}  bytes: {word.bytes.count}",
    )
  }
}
