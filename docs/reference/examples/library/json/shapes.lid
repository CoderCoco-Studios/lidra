module Shapes "Show JSON of any shape, and what reading accepts."

type User {
  name: Text
  age: Option<Int>
}

fn said(json: Json) -> Text {
  match json {
    Null => "nothing"
    Flag(on) => if on { "yes" } else { "no" }
    Number(value) => "the number {value}"
    Words(text) => "the text {text}"
    Items(items) => "{items.count} items"
    Fields(fields) => "{fields.count} fields"
  }
}

fn user_in(text: Text) -> Text {
  const read: User = match Json.read(text) {
    user => user
    BadJson as problem => return problem.message
  }
  "{read.name}, {read.age else 0}"
}

fn run(terminal: system.Terminal) fails BadJson {
  const answer: Json = try Json.read(
    "\{\"user\": \{\"name\": \"Ann\", \"age\": 9\}, \"tags\": [\"a\", true, null, 2.50]\}",
  )
  terminal.print(said(answer))
  terminal.print(said(answer.at("user")))
  terminal.print(said(answer.at("user").at("name")))
  terminal.print(said(answer.at("tags").at_place(1)))
  terminal.print(said(answer.at("tags").at_place(2)))
  terminal.print(said(answer.at("tags").at_place(3)))
  terminal.print(said(answer.at("tags").at_place(9)))
  terminal.print(said(answer.at("nobody").at("name")))
  const user: User = try Json.read(from: answer.at("user"))
  terminal.print(user.name)
  terminal.print(Json.write(answer.at("tags")))
  terminal.print(Json.write(Fields(["ok": Flag(true), "n": Number(1.5)])))
  terminal.print(user_in("\{\"name\": \"Bo\"\}"))
  terminal.print(user_in("\{\"name\": \"Bo\", \"age\": null\}"))
  terminal.print(user_in("\{\"name\": \"Bo\", \"age\": 3.0\}"))
  terminal.print(user_in("\{\"name\": \"Bo\", \"age\": 3.5\}"))
  terminal.print(user_in("\{\"name\": \"Bo\", \"age\": 99999999999999999999\}"))
  terminal.print(user_in("\{\"name\": \"Bo\", \"name\": \"Cy\"\}"))
  terminal.print(user_in("\{\"name\": \"Bo\"\} and more"))
  terminal.print(user_in("\{\"name\": 5\}"))
  terminal.print(user_in("\{\"name\": \"Bo\""))
  terminal.print(user_in("hello"))
  terminal.print(user_in(""))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    BadJson as problem => system.exit(1, saying: problem.message)
  }
}
