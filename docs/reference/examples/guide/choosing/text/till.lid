goal Till "Take payment for tea."

module Till for Till

fn reply(line: Text) -> Text {
  match line {
    "help" | "?" => "Type: add <title>, or done <number>"
    "add {title}" => "Added {title}"
    "move {title} to {place}" => "Moved {title} to {place}"
    "{name}@{host}" => "Mail for {name} at {host}"
    "" => "Type something"
    other => "Did not understand {other}"
  }
}

fn main(terminal: Terminal) {
  terminal.print(reply("help"))
  terminal.print(reply("add buy tea"))
  terminal.print(reply("move buy tea to tomorrow to see"))
  terminal.print(reply("ann@example.com"))
  terminal.print(reply("dance"))
}
