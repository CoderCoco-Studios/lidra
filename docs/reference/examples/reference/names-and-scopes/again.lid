goal Again "Show a name declared where it is already visible."

module Again for Again

const limit = 3

fn capped(amount: Int) -> Int {
  const limit = 5
  if amount > limit { limit } else { amount }
}
