module Library "Keep books with a Rust file of our own."

import Book,
  Spot,
  Form,
  most,
  turned,
  area,
  initials,
  first_letter,
  halves,
  later from rust "shelf.rs"

fn run(terminal: system.Terminal) fails RustError {
  terminal.print("most: {try most()}")

  const spot = try turned(Spot(x: 1.0, y: 2.0, label: Some("door")))
  const label = spot.label else "no label"
  terminal.print("{spot.x} {spot.y} {label}")
  terminal.print(
    "{try area(Box(wide: 2.0, high: 3.0))} {try area(Circle(1.0))} {try area(Empty)}",
  )

  terminal.print((try initials("ada lovelace")).join(""))
  terminal.print((try first_letter("")) else "nothing")
  const both = try halves("teapot")
  terminal.print("{both.first} and {both.second}")

  const book = try Book.new(title: "Emma", pages: 474)
  try book.add_pages(6)
  terminal.print("{try book.title()}, {try book.pages()}: {try book.to_text()}")

  terminal.print("{try later(21)}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}
