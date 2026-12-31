goal Till "Take payment for tea."

module Till for Till

fn shape(names: List<Text>) -> Text {
  match names {
    [..rest, last] => "{last} {rest.count}"
    _ => "nobody"
  }
}

fn main(terminal: Terminal) { terminal.print(shape([])) }
