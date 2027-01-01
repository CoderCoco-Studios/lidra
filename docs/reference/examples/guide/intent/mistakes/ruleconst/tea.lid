module Tea "Price tea."

const vat = 2
  rule low "The tax is low."

fn price() -> Int { vat }
