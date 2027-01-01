module Till "Take payment for tea."

fn shape(names: List<Text>) -> Text {
  match names {
    [] => "nobody"
    [only] => "only {only}"
    [first, second] => "{first} and {second}"
    [first, ..rest] => "{first} and {rest.count} others"
  }
}

fn main(terminal: system.Terminal) {
  terminal.print(shape([]))
  terminal.print(shape(["Ann"]))
  terminal.print(shape(["Ann", "Bo"]))
  terminal.print(shape(["Ann", "Bo", "Cy"]))
}
