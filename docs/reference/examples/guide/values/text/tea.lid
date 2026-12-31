goal Tea "Tell people what their tea costs."

module Tea for Tea

fn main(terminal: Terminal) {
  const name = "Ann"
  const count = 3
  terminal.print("Hello, {name}. You have {count + 1} teas.")
  terminal.print("A quote \" a slash \\ braces \{ \} tab\tend \u{1F600}")
  const letter = """
  Dear {name},
    your tea is ready.
  Bye
  """
  terminal.print(letter)
  terminal.print("{name.uppercase()} {[1, 2].count}")
}
