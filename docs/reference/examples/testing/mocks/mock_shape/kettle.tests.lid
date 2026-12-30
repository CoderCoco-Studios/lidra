tests for Kettle

mock Maker at "maker.example.com" {
  state orders: Int = 0
}

test Maker().orders == 0
