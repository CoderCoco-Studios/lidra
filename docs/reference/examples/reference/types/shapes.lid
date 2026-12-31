goal Shapes "Show each kind of type a program can declare."

module Shapes for Shapes

type Trip {
  from_day: Int
  to_day: Int
  rule in_order "A trip never ends before it starts." { from_day <= to_day }
}

type Percent: Int "A share of 100."
  rule in_range "From 0 to 100." { value >= 0 and value <= 100 }

type Payment = Cash | Card(last4: Text) | Transfer(bank: Text, reference: Text)

type Page<T> {
  items: List<T>
  number: Int
}

type Tree<T> = Leaf | Node(left: Tree<T>, item: T, right: Tree<T>)

error TooFar(days: Int) "{days} days is too long."

fn show(payment: Payment) -> Text {
  match payment {
    Cash => "cash"
    Card(last4) => "card {last4}"
    Transfer(bank, reference) => "{bank} {reference}"
  }
}

fn length(from_day: Int, to_day: Int) -> Text {
  match Trip(from_day, to_day) {
    trip => "{trip.to_day - trip.from_day} days"
    Trip.in_order as problem => problem.message
  }
}

fn share(of: Int) -> Text {
  match Percent(of) {
    percent => "{percent.value}%"
    Percent.in_range as problem => problem.message
  }
}

fn words(problem: Error) -> Text { problem.message }

fn excess(problem: TooFar) -> Int { problem.days - 30 }

fn main(terminal: Terminal) {
  terminal.print(show(Card("4242")))
  terminal.print(show(Transfer(bank: "North", reference: "A1")))
  terminal.print(length(from_day: 5, to_day: 3))
  terminal.print(length(from_day: 1, to_day: 8))
  terminal.print(share(150))
  terminal.print(share(15))
  const page = Page(items: ["a", "b"], number: 1)
  terminal.print("{page.items.count} on page {page.number}")
  const tree: Tree<Int> = Node(left: Leaf, item: 1, right: Leaf)
  terminal.print(if tree is Leaf { "leaf" } else { "node" })
  terminal.print("{words(TooFar(40))} By {excess(TooFar(40))}.")
}
