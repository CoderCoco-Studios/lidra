goal NoType "Show JSON that the checker refuses."

module NoType for NoType

type Job {
  name: Text
  run: fn(Text) -> Text
}

type Maybe {
  twice: Option<Option<Int>>
}

fn main(terminal: Terminal) fails BadJson {
  const read = try Json.read("[1, 2]")
  terminal.print(Json.write(Job(
    name: "shout",
    run: fn(text) { text.uppercase() },
  )))
  terminal.print(Json.write(Maybe(twice: None)))
  terminal.print(Json.write(terminal))
}
