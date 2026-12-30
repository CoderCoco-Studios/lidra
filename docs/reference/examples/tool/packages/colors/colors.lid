goal Colors "Name colors for people who paint walls."
  rule known "Every shade that is named has a color of the wheel under it."

module Colors for Colors

export fn shade(name: Text) -> Text
  keeps known
{
  match name {
    "sky" => "blue"
    "moss" => "green"
    _ => "grey"
  }
}
test known: shade("sky") == "blue"
