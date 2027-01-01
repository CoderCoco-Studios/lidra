module Scores "Keep the scores of a game night."
  rule both_kept "Handing a list to a function leaves the caller's list as it was."

type Round = Won(points: Int) | Lost | Skipped(why: Text)

error NoRounds "Nobody has played yet."

fn score(round: Round) -> Int {
  match round {
    Won(points) => points
    Lost => 0
    Skipped(_) => 0
  }
}

fn best(rounds: List<Round>) -> Int fails NoRounds {
  rounds.map(score).largest() else fail NoRounds
}
test best([Won(3), Lost, Won(8)]) == 8
test best([]) fails NoRounds

fn with_bonus(rounds: List<Round>) -> List<Round> { rounds.add(Won(1)) }
test both_kept {
  const played = [Won(3), Lost]
  const longer = with_bonus(played)
  played.count == 2 and longer.count == 3
}

fn record(shared rounds: List<Round>, round: Round) {
  rounds = rounds.add(round)
}

fn run(terminal: system.Terminal) fails NoRounds {
  var rounds = [Won(3), Skipped("rain")]
  record(shared rounds, round: Won(8))
  const top = try best(rounds)
  terminal.print("{rounds.count} rounds, best {top}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NoRounds as problem => system.exit(1, saying: problem.message)
  }
}
