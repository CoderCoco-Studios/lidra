goal Shop "Sell tea."
  rule fair "Every customer pays the same price."

module Shop for Shop

export fn base() -> Decimal { 2 }
test fair: base() == 2
