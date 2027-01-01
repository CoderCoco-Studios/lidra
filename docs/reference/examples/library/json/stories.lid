module Stories "Show reading and writing JSON."

type Story {
  id: Int
  title: Text
  posted: Date
  by: Option<Text>
  stage: Stage
  tags: Set<Text>
  read_in: Duration
  score: Decimal
}

type Stage = Draft | Done(on: Date, checked_by: Text)

type Seat {
  row: Int
  seat: Int
}

type Email: Text
  rule has_at "An email address has an @." { value.contains("@") }

type Reader {
  posted_on: Date
  email: Email
}

fn stories_in(answer: Text) -> List<Story> fails BadJson {
  try Json.read(answer)
}

fn reader_in(answer: Text) -> Reader fails BadJson {
  try Json.read(answer, names: Camel)
}

fn why_not(answer: Text) -> Text {
  match stories_in(answer) {
    stories => "{stories.count} stories"
    BadJson(at, why) => "at {at}: {why}"
  }
}

fn run(terminal: system.Terminal) fails BadJson {
  const story = Story(
    id: 7,
    title: "Tea",
    posted: Date(year: 2027, month: 1, day: 5),
    by: None,
    stage: Draft,
    tags: Set(["hot"]),
    read_in: 90.seconds,
    score: 4.50,
  )
  terminal.print(Json.write(story))
  const done = Story(
    id: 12345678901234567,
    title: "Milk",
    posted: Date(year: 2027, month: 1, day: 6),
    by: Some("Ann"),
    stage: Done(on: Date(year: 2027, month: 1, day: 7), checked_by: "Bo"),
    tags: Set([]),
    read_in: 2.minutes,
    score: 0.1,
  )
  terminal.print(Json.write(done, tidy: true))
  const back = try stories_in(Json.write([story, done]))
  if back == [story, done] { terminal.print("read back equal") }
  terminal.print(Json.write(["a": 1, "b": 2]))
  terminal.print(Json.write([Seat(row: 1, seat: 2): "Ann"]))
  terminal.print(Json.write("PK".bytes))
  terminal.print(Json.write([true, false]))
  terminal.print(Json.write(TimeOfDay(hour: 9, minute: 30)))
  const reader = try reader_in(
    "\{\"postedOn\": \"2027-01-05\", \"email\": \"ann@example.com\", \"extra\": 1\}",
  )
  terminal.print(Json.write(reader))
  terminal.print(Json.write(reader, names: Camel))
  terminal.print(Json.write(reader, names: Dashed))
  terminal.print(why_not("[]"))
  terminal.print(why_not("[\{\"id\": 1\}]"))
  terminal.print(why_not("\{\"id\": 1\}"))
  terminal.print(why_not("[1, 2"))
  match reader_in(
    "\{\"postedOn\": \"soon\", \"email\": \"ann@example.com\"\}",
  ) {
    read => terminal.print(Json.write(read))
    BadJson as problem => terminal.print(problem.message)
  }
  match reader_in("\{\"postedOn\": \"2027-01-05\", \"email\": \"ann\"\}") {
    read => terminal.print(Json.write(read))
    BadJson as problem => terminal.print(problem.message)
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    BadJson as problem => system.exit(1, saying: problem.message)
  }
}
