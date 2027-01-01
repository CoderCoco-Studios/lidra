module OwnName "Use a name of the library for a type of the program."

type Request {
  book: Text
  days: Int
}

fn main(terminal: system.Terminal) {
  const asked = Request(book: "Emma", days: 14)
  terminal.print("{asked.book} for {asked.days} days")
}
