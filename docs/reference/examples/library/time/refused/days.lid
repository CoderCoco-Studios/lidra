goal Days "Show that a day is no length of time."

module Days for Days

fn main(terminal: Terminal, clock: Clock) {
  terminal.print((clock.now() + 1.days).to_text())
}
