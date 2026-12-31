goal Till "Take payment for tea."

module Till for Till

fn shape(names: List<Text>) -> Text {
  match names {
    [] => "nobody"
    [only] => "only {only}"
  }
}

fn main(terminal: Terminal) { terminal.print(shape([])) }
