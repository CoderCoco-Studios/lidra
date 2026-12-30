goal OwnName "Use a name of the library for a type of the program."

module OwnName for OwnName

type Request {
  book: Text
  days: Int
}

fn main(terminal: Terminal) {
  const asked = Request(book: "Emma", days: 14)
  terminal.print("{asked.book} for {asked.days} days")
}
