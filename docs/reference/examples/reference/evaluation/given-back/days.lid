goal Days "Show an error that main gives back."

module Days for Days

error BadDay(day: Int) "Day {day} is not in the week."

fn name(day: Int) -> Text fails BadDay {
  const names = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
  names[day - 1] else fail BadDay(day)
}

fn main(terminal: Terminal) fails BadDay {
  terminal.print(try name(1))
  terminal.print(try name(9))
  terminal.print("never printed")
}
