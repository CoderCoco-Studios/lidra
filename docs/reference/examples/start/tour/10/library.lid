module Library "Keep track of books."

type Book {
  title: Text
  pages: Int
  read: Bool
}

fn main(terminal: system.Terminal) {
  const book = Book(title: "Emma", pages: 474, read: false)
  const finished = book.copy(read: true)
  terminal.print("{book.title}: {book.pages} pages")
  terminal.print(Json.write(finished))
  if book != finished { terminal.print("The first book is unchanged.") }
}
