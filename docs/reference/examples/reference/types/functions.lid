goal Functions "Show function types and type parameters."

module Functions for Functions

error Bad "That did not work."

fn apply(amount: Int, change: fn(Int) -> Int) -> Int { change(amount) }

fn both(amount: Int, join: fn(left: Int, right: Int) -> Int) -> Int {
  join(left: amount, right: amount)
}

fn safely(job: fn() -> Int fails Bad) -> Int {
  match job() {
    amount => amount
    Bad => 0
  }
}

fn largest<T: Ordered>(first: T, second: T) -> T {
  if first > second { first } else { second }
}

fn count_of<T>(items: List<T>) -> Int { items.count }

fn main(terminal: Terminal) {
  const tenfold = apply(
    amount: 2,
    change: fn(n) { n * 10 },
  )
  const doubled = both(
    amount: 3,
    join: fn(left, right) { left + right },
  )
  const saved = safely(fn() { fail Bad })
  terminal.print("{tenfold} {doubled} {saved}")
  const fruit = largest(first: "pear", second: "apple")
  terminal.print("{largest(first: 3, second: 8)} {fruit}")
  terminal.print("{count_of([true, false])}")
}
