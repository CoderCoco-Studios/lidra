module NoType "Show JSON that the checker refuses."

type Job {
  name: Text
  run: fn(Text) -> Text
}

type Maybe {
  twice: Option<Option<Int>>
}

fn run(terminal: system.Terminal) fails BadJson {
  const read = try Json.read("[1, 2]")
  terminal.print(Json.write(Job(
    name: "shout",
    run: fn(text) { text.uppercase() },
  )))
  terminal.print(Json.write(Maybe(twice: None)))
  terminal.print(Json.write(terminal))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    BadJson as problem => system.exit(1, saying: problem.message)
  }
}
