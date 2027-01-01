module NoRoom "Show a number that does not fit its bytes."

fn main(terminal: system.Terminal, settings: system.Settings) {
  terminal.print(
    Bytes.from_number(number: 70000 + settings.words.count, size: 2, order: Big)
      .to_hex(),
  )
}
