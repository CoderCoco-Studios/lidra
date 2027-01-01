module NewId "Print a name that nobody else will make."

fn main(terminal: system.Terminal, random: system.Random) {
  terminal.print(random.id())
}
