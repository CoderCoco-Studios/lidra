goal Ranks "Keep the order of a leaderboard in one place and use it twice."

module Ranks for Ranks

type Player {
  name: Text
  score: Int
  team: Text
}

fn board() -> List<Rank<Player>> {
  [
    falling(fn(player: Player) { player.score }),
    rising(fn(player: Player) { player.name }),
  ]
}

fn names(players: List<Player>) -> Text {
  players.map(fn(player) { "{player.name} {player.score}" }).join(", ")
}

fn main(terminal: Terminal) {
  const players = [
    Player(name: "Mira", score: 30, team: "red"),
    Player(name: "Ann", score: 45, team: "blue"),
    Player(name: "Bo", score: 30, team: "blue"),
    Player(name: "Zoe", score: 45, team: "red"),
  ]
  terminal.print("All: {names(players.sorted_by_each(board()))}")
  for team, its in players.grouped_by(fn(player) { player.team }) {
    terminal.print("{team}: {names(its.sorted_by_each(board()))}")
  }
}
