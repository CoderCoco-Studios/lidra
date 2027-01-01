module Till "Take payment for tea."

fn main(terminal: Terminal) {
  const limit = 3
  const n = 5
  match n {
    limit => terminal.print("fits {limit}")
  }
}
