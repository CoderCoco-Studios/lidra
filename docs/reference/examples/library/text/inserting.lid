goal Inserting "Show what a text holds after values are put into it."

module Inserting for Inserting

fn main(terminal: Terminal) {
  const name = "Mira"
  const count = 3
  const price = 2.50
  const ratio = Float(1) / Float(3)
  terminal.print("{name} bought {count} cups for {price * count}.")
  terminal.print("Each costs {price.to_text(places: 2)}, a share of {ratio}.")
  terminal.print(
    "A tab:\t| a quote: \" | a backslash: \\ | braces: \{ \} | \u{1F375}",
  )
  const letter = """
  Dear {name},
    your {count} cups are ready.
  """
  terminal.print(letter)
}
