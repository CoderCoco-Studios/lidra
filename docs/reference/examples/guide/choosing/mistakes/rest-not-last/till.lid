module Till "Take payment for tea."

fn shape(names: List<Text>) -> Text {
  match names {
    [..rest, last] => "{last} {rest.count}"
    _ => "nobody"
  }
}

fn main(terminal: system.Terminal) { terminal.print(shape([])) }
