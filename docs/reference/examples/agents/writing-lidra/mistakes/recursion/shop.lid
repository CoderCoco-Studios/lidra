module Shop "Sell tea."

fn count_down(n: Int) -> Int {
  if n <= 0 { return 0 }
  count_down(n - 1)
}
