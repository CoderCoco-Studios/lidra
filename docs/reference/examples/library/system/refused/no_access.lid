goal NoAccess "Show code that reaches for a clock it was not given."

module NoAccess for NoAccess

fn stamp() -> Text { clock.now().to_text() }

fn main(terminal: Terminal) { terminal.print(stamp()) }
