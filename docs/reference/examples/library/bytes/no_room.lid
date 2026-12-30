goal NoRoom "Show a number that does not fit its bytes."

module NoRoom for NoRoom

fn main(terminal: Terminal, settings: Settings) {
  terminal.print(
    Bytes.from_number(number: 70000 + settings.words.count, size: 2, order: Big)
      .to_hex(),
  )
}
