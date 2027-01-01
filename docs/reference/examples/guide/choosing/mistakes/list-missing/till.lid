module Till "Take payment for tea."

fn shape(names: List<Text>) -> Text {
  match names {
    [] => "nobody"
    [only] => "only {only}"
  }
}

fn main(terminal: Terminal) { terminal.print(shape([])) }
