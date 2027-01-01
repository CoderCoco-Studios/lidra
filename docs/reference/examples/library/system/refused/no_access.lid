module NoAccess "Show code that reaches for a clock it was not given."

fn stamp() -> Text { clock.now().to_text() }

fn main(terminal: system.Terminal) { terminal.print(stamp()) }
