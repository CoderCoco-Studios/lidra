goal Literals "Show the values written in code."

module Literals for Literals

fn kinds() -> Text {
  const whole = 1_000
  const exact = 0.25
  const quick: Float = 0.25
  const small: UInt8 = 255
  const mask = 0xFF
  const bits = 0b1010
  const large = 1.5e3
  "{whole} {exact} {quick} {small} {mask} {bits} {large}"
}

fn collections() -> Decimal {
  const names = ["Ann", "Bo"]
  const mixed = [1, 2.5]
  const ages = ["Ann": 31, "Bo": 27]
  const none: List<Text> = []
  const empty: Map<Text, Int> = [:]
  const first = mixed[0] else 0
  const age = ages["Ann"] else 0
  names.count + none.count + empty.count + age + first
}

fn letter(name: Text) -> Text {
  """
  Dear {name},
    thank you \{twice\}.
  """
}

test kinds() == "1000 0.25 0.25 255 255 10 1500"
test collections() == 34
test letter("Ann") == "Dear Ann,\n  thank you \{twice\}."
test "\u{41}\t{ 1 + 1 }" == "A\t2"
