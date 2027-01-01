module TooBig "Show a number that is no byte."

fn main(terminal: system.Terminal, settings: system.Settings) {
  const numbers = [80, 75, 300 + settings.words.count]
  terminal.print(Bytes.from_list(numbers).to_hex())
}
