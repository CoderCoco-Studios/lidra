goal Own "Show a name of the standard library declared again."

module Own for Own

fn least(a: Int, b: Int) -> Int {
  if a < b { a } else { b }
}
test least(a: 4, b: 2) == 2

type Option = Yes | No
