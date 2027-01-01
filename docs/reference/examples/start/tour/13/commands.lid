module Commands "Understand what somebody typed."

fn answer(line: Text) -> Text {
  match line {
    "add {title}" => "Adding {title}"
    "done {number}" => "Finishing number {number}"
    "clear" => "Clearing"
    _ => "Type add, done or clear"
  }
}

fn main(terminal: system.Terminal) {
  terminal.print(answer("add Buy milk"))
  terminal.print(answer("done 2"))
  terminal.print(answer("dance"))
}
