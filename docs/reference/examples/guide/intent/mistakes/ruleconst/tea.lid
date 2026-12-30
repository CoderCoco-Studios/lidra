goal Tea "Price tea."

module Tea for Tea

const vat = 2
  rule low "The tax is low."

fn price() -> Int { vat }
