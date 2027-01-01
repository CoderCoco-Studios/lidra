module Till "Take payment for tea."

fn main(terminal: system.Terminal) {
  const limit = 3
  const n = 5
  match n {
    limit => terminal.print("fits {limit}")
  }
}
