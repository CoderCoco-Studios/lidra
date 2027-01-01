module Days "Show that a day is no length of time."

fn main(terminal: Terminal, clock: Clock) {
  terminal.print((clock.now() + 1.days).to_text())
}
