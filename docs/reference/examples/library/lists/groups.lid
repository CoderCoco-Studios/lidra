module Groups "Show the bug of asking for pieces of no size."

fn main(terminal: system.Terminal, settings: system.Settings) {
  const size = settings.words.count
  const tables = ["Ann", "Bo", "Mira"].pieces(size)
  terminal.print("{tables.count}")
}
