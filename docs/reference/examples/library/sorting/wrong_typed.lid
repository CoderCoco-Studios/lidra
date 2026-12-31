goal WrongTyped "Show a mistake that the checker refuses."

module WrongTyped for WrongTyped

type Player {
  name: Text
  score: Int
}

fn main(terminal: Terminal) {
  const by_score = falling(fn(player) { player.score })
  const players = [Player(name: "Mira", score: 30)]
  terminal.print("{players.sorted_by_each([by_score]).count}")
}
