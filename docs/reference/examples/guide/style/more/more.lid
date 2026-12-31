goal More "More layout."

module More for More

type Weather =
  | Sunny
  | Cloudy(cover: Decimal)
  | Rain(millimeters: Decimal)
  | Snow(centimeters: Decimal)
  | Storm(name: Text)

fn letter() -> Text {
  const body = """
  Dear reader,
    thank you.
  """
  body
}
test letter() == "Dear reader,\n  thank you."

fn main(terminal: Terminal) { terminal.print(letter()) }
