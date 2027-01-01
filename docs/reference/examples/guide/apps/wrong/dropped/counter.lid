app Counter "Count the people who come through a door."
  state count: Int = 0

action enter() { count += 1 }

fn main(terminal: Terminal) {
  enter()
  terminal.print("done")
}
