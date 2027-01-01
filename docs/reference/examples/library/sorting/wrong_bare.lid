module WrongBare "Show a mistake that the checker refuses."

type Player {
  name: Text
  score: Int
}

fn main(terminal: system.Terminal) {
  const players = [Player(name: "Mira", score: 30)]
  const sorted = players.sorted_by_each([fn(player) { player.score }])
  terminal.print("{sorted.count}")
}
