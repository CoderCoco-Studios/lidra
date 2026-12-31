goal Shop "Take a share off a price."

module Shop for Shop

type Percent = Int
  rule in_range "From 0 to 100." { value >= 0 and value <= 100 }

fn off(price: Int, share: Percent) -> Int { price - share.value }
test off(price: 200, share: Percent(50)) == 150
