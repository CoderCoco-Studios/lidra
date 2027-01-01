module BadConsts2 "Show consts that are refused."

const limit: Text = 30

const share = 10.quotient(0)

const job = fn() { 1 }

fn raise() -> Int {
  limit = "40"
  1
}
