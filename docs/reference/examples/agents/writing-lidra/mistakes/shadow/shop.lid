goal Shop "Sell tea."

module Shop for Shop

type Size = Small | Large(extra: Int)

fn extra(size: Size) -> Int {
  match size {
    Small => 0
    Large(extra) => extra
  }
}
