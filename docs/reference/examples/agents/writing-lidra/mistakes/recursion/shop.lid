goal Shop "Sell tea."

module Shop for Shop

fn count_down(n: Int) -> Int {
  if n <= 0 { return 0 }
  count_down(n - 1)
}
