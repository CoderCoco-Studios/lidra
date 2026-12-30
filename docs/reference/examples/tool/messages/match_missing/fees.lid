goal Fees "Work out a late fee."

module Fees for Fees

type Kind = Book | Film | Game

fn rate(kind: Kind) -> Int {
  match kind {
    Book => 25
    Film => 50
  }
}
test rate(Book) == 25
