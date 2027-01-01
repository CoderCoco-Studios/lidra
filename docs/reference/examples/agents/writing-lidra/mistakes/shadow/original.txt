module Shop "Sell tea."

type Size = Small | Large(extra: Int)

fn extra(size: Size) -> Int {
  match size {
    Small => 0
    Large(extra) => extra
  }
}
