module X "Try things."

fn size(count: Int) -> Text {
  match count {
    0 => "none"
    1 to 9 => "few"
  }
}
