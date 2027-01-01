module X "Try things."

fn field(line: Text) -> Text {
  match line {
    "{user.name}" => "x"
    _ => "?"
  }
}
