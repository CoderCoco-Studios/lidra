goal Groups "Show the bug of asking for pieces of no size."

module Groups for Groups

fn main(terminal: Terminal, settings: Settings) {
  const size = settings.words.count
  const tables = ["Ann", "Bo", "Mira"].pieces(size)
  terminal.print("{tables.count}")
}
