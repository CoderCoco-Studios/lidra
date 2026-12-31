goal Till "Take payment for tea."

module Till for Till

fn reply(line: Text) -> Text {
  match line {
    "{a}{b}" => "{a} {b}"
    _ => "x"
  }
}

fn main(terminal: Terminal) { terminal.print(reply("help")) }
