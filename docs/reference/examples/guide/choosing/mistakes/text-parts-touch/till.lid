module Till "Take payment for tea."

fn reply(line: Text) -> Text {
  match line {
    "{a}{b}" => "{a} {b}"
    _ => "x"
  }
}

fn main(terminal: system.Terminal) { terminal.print(reply("help")) }
