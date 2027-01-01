module WrongRecords "Show a mistake that the checker refuses."

type Player {
  name: Text
  score: Int
}

fn main(terminal: system.Terminal) {
  const players = [
    Player(name: "Mira", score: 30),
    Player(name: "Ann", score: 45),
  ]
  for player in players.sorted() { terminal.print(player.name) }
}
