goal Shop "Take a share off a price."

module Shop for Shop

type Percent: Int "A share of 100."
  rule in_range "From 0 to 100." { value >= 0 and value <= 100 }

fn off(price: Int, share: Percent) -> Int {
  price - (price * share.value).quotient(100)
}
test off(price: 200, share: Percent(150)) == 100
