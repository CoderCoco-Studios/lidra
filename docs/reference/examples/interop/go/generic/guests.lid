module Guests "Invite each guest once."
  rule once "Two guests with the same email are one guest."

import uniq_by from go "github.com/samber/lo"
import max, sorted from go "slices"

type Guest {
  name: Text
  email: Text
}

fn each_once(guests: List<Guest>) -> List<Guest> fails GoError {
  try uniq_by(
    collection: guests,
    iteratee: fn(guest) { guest.email },
  )
}

fn run(terminal: system.Terminal) fails GoError {
  const guests = [
    Guest(name: "Ann", email: "ann@tea.example"),
    Guest(name: "Bo", email: "bo@tea.example"),
    Guest(name: "Annie", email: "ann@tea.example"),
  ]
  const invited = try each_once(guests)
  terminal.print(invited.map(fn(guest) { guest.name }).join(", "))
  terminal.print("{try max([3, 9, 4])}")
  terminal.print((try sorted(["pear", "apple", "fig"])).join(" "))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    GoError as problem => system.exit(1, saying: problem.message)
  }
}

test once: each_once([
  Guest(name: "Ann", email: "a@b.c"),
  Guest(name: "Annie", email: "a@b.c"),
]).count == 1
