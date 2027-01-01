module Seats "Tell a guest where they sit."
  rule only_guests "Somebody who is not on the list gets no seat."

type Seat: Int "The number on a chair."

error NotInvited(name: Text) "{name} is not on the list."

const seats = ["Ann": Seat(4), "Bo": Seat(9)]

fn seat(name: Text) -> Seat fails NotInvited
  keeps only_guests
{
  seats[name] else fail NotInvited(name)
}
test seat("Ann") == Seat(4)
test only_guests: seat("Cy") fails NotInvited("Cy")

fn card(name: Text, table: Int) -> Text fails NotInvited {
  const chair = try seat(name)
  "{name}: table {table}, seat {chair.value}"
}

fn run(terminal: system.Terminal) fails NotInvited {
  if seats["Bo"] is Some(found) { terminal.print("Bo sits on {found.value}") }
  terminal.print(try card(name: "Ann", table: 2))
  terminal.print(try card(name: "Cy", table: 2))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NotInvited as problem => system.exit(1, saying: problem.message)
  }
}
