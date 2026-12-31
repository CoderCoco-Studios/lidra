goal Tea "Tell people what their tea costs."

module Tea for Tea

const vat = 0.2
const prices = ["green": 2.50, "black": 2.00]
const dearest = dear()

fn dear() -> Decimal {
  var most: Decimal = 0
  for _, price in prices {
    if price > most { most = price }
  }
  most
}

export fn price(tea: Text) -> Option<Decimal> {
  const before = prices[tea] else return None
  Some(before * (1 + vat))
}
test price("green") == Some(3)
test price("mint") == None
test dearest == 2.5
