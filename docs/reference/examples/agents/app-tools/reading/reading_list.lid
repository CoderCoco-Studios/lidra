app ReadingList "Remember which books to read, for a person and for their AI app."
  rule once "A book is on the list once."
  rule asked_first "An agent cannot take a book off the list. A person does that."
  state books: List<Book> = []

type Title: Text "The name of a book."
  rule has_words "A title is not empty." { not value.trimmed().is_empty() }

type Book {
  title: Title
  length: Length
}

type Length = Unknown | Pages(count: Int)

error AlreadyThere(title: Title) "{title.value} is on the list already."
error NotThere(title: Text) "{title} is not on the list."
error NotUnderstood "Type: add <title>, or drop <title>."

action add(title: Title, length: Length = Unknown) fails AlreadyThere
  keeps once
{
  if books.any(fn(book) { book.title == title }) { fail AlreadyThere(title) }
  books = books.add(Book(title, length))
}

action drop(title: Text) fails NotThere {
  const left = books.filter(fn(book) { book.title.value != title })
  if left.count == books.count { fail NotThere(title) }
  books = left
}

fn shorter(list: ReadingList, than: Int) -> List<Title> {
  list.books.filter(fn(book) {
    match book.length {
      Pages(count) => count < than
      Unknown => false
    }
  })
    .map(fn(book) { book.title })
}
test shorter(
  list: ReadingList([Book(title: Title("Emma"), length: Pages(474))]),
  than: 500,
) == [Title("Emma")]

fn read(line: Text) -> Action fails NotUnderstood, Title.has_words {
  match line {
    "add {title}" => add(try Title(title))
    "drop {title}" => drop(title)
    _ => fail NotUnderstood
  }
}

fn show(list: ReadingList) -> Text {
  if list.books.is_empty() { return "Nothing to read." }
  list.books.map(fn(book) { book.title.value }).join("\n")
}

fn load(files: system.Files) -> ReadingList fails FileError, BadJson {
  match files.read_text("books.json") {
    text => ReadingList(try Json.read(text))
    NoSuchFile => ReadingList()
    FileError as problem => fail problem
  }
}

fn save(files: system.Files, list: ReadingList) fails FileError {
  try files.write_text(name: "books.json", text: Json.write(list.books))
}

fn run(
  terminal: system.Terminal,
  agents: system.Agents,
  settings: system.Settings,
  files: system.Files,
)
  fails FileError, BadJson
  keeps asked_first
{
  const start = try load(files)
  const keep = fn(list: ReadingList) { try save(files, list) }
  if settings.words != ["mcp"] {
    terminal.run(read, show, start, save: keep)
    return
  }
  agents.run(
    tools: [
      Tool(do: add, why: "Put a book on the reading list."),
      Tool(do: shorter, why: "Read the titles of books with fewer pages."),
    ],
    show,
    start,
    save: keep,
  )
}

fn main(
  terminal: system.Terminal,
  agents: system.Agents,
  settings: system.Settings,
  files: system.Files,
)
  exits 1
{
  match run(terminal, agents, settings, files) {
    FileError | BadJson as problem => system.exit(1, saying: problem.message)
  }
}

test once: after [add(Title("Emma"))] books.count == 1
test asking [
  add(title: "Emma", length: Pages(474)),
  add(" "),
  shorter(500),
] shows ["Emma", "title: A title is not empty.", "[\"Emma\"]"]
test asked_first: asking [
  drop("Emma"),
] shows ["There is no tool called drop, only add and shorter."]
