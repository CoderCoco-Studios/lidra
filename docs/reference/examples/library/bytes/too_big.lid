goal TooBig "Show a number that is no byte."

module TooBig for TooBig

fn main(terminal: Terminal, settings: Settings) {
  const numbers = [80, 75, 300 + settings.words.count]
  terminal.print(Bytes.from_list(numbers).to_hex())
}
