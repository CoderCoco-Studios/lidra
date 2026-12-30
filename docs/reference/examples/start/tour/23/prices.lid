goal Prices "Know what each tea costs."

module Prices for Prices

export fn price(tea: Text) -> Decimal {
  match tea {
    "green" => 2.50
    _ => 3
  }
}
test price("green") == 2.50
