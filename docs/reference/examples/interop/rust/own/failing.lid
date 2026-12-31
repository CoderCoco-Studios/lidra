goal Library "Keep books with a Rust file of our own."

module Failing for Library

import Book, give_up from rust "shelf.rs" for Library
  error Empty as NoTitle

error NoTitle "a book needs a title"

fn used() -> Text fails RustError, NoTitle {
  const book = try Book.new(title: "Emma", pages: 474)
  const title = try book.into_title()
  "{title} and {try book.title()}"
}

fn main(terminal: Terminal) {
  match Book.new(title: "", pages: 1) {
    NoTitle => terminal.print("no title")
    RustError(said) => terminal.print(said)
    _ => terminal.print("made")
  }
  match Book.new(
    title: "A very long title that goes on and on and on",
    pages: 1,
  ) {
    NoTitle => terminal.print("no title")
    RustError(name, said) => terminal.print("{name}: {said}")
    _ => terminal.print("made")
  }
  match give_up("late") {
    NoTitle => terminal.print("no title")
    RustError(name, said) => terminal.print("{name}: {said}")
    number => terminal.print("{number}")
  }
  match used() {
    NoTitle => terminal.print("no title")
    RustError(name, said) => terminal.print("{name}: {said}")
    title => terminal.print(title)
  }
}
