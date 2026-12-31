goal Matching "Take a command apart with a text pattern."

module Matching for Matching

fn answer(command: Text) -> Text {
  match command {
    "add {title}" => "Adding {title}."
    "remove {title}" => "Removing {title}."
    "list" => "Listing."
    _ => "I do not know that."
  }
}
test answer("add milk") == "Adding milk."
test answer("dance") == "I do not know that."

fn main(terminal: Terminal) {
  terminal.print(answer("add green tea"))
  terminal.print(answer("list"))
}
