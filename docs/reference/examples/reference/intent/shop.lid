module Shop "Sell tea."
  rule fair "Every customer pays the same price."

export fn base() -> Decimal { 2 }
test fair: base() == 2
