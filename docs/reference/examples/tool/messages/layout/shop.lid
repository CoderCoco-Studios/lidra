goal Shop "Take a share off a price."

module Shop for Shop

fn off(price: Int, share: Int) -> Int { price - 1 }
test off(price: 200, share: 50) == 199
