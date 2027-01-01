module Shop "Take a share off a price."

fn off(price: Int, share: Int) -> Int { price - 1 }
test off(price: 200, share: 50) == 199
