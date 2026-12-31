goal Facts "State what each sorting function gives."

module Facts for Facts

type Level: Int

type Player {
  name: Text
  score: Int
}

error TooLong(name: Text) "{name} is too long."

fn size(name: Text) -> Int fails TooLong {
  if name.characters.count > 6 { fail TooLong(name) }
  name.characters.count
}

fn names(all: List<Player>) -> List<Text> {
  all.map(fn(player) { player.name })
}

const players = [
  Player(name: "Mira", score: 30),
  Player(name: "Ann", score: 45),
  Player(name: "Bo", score: 30),
  Player(name: "Zoe", score: 45),
  Player(name: "Tom", score: 12),
]

test [3, 1, 2].sorted() == [1, 2, 3]
test [2.5, 1, 2.25].sorted() == [1, 2.25, 2.5]
test ["pear", "Apple", "apple", "Zebra", "10", "9", "éclair"].sorted() == [
  "10",
  "9",
  "Apple",
  "Zebra",
  "apple",
  "pear",
  "éclair",
]
test [Level(3), Level(1)].sorted() == [Level(1), Level(3)]
test [
  Date(year: 2027, month: 3, day: 1),
  Date(year: 2026, month: 12, day: 24),
].sorted() == [
  Date(year: 2026, month: 12, day: 24),
  Date(year: 2027, month: 3, day: 1),
]
test [2.minutes, 5.seconds].sorted() == [5.seconds, 2.minutes]
test [3, 1, 2].sorted().reversed() == [3, 2, 1]
test {
  const none: List<Int> = []
  none.sorted().is_empty()
}
test {
  const first = [3, 1, 2]
  const second = first.sorted()
  first == [3, 1, 2] and second == [1, 2, 3]
}

test names(players.sorted_by(fn(player) { player.score })) == [
  "Tom",
  "Mira",
  "Bo",
  "Ann",
  "Zoe",
]
test names(players.sorted_by(
  fn(player) { player.score },
  largest_first: true,
)) == ["Ann", "Zoe", "Mira", "Bo", "Tom"]
test names(players.sorted_by(fn(player) { player.name })) == [
  "Ann",
  "Bo",
  "Mira",
  "Tom",
  "Zoe",
]
test ["pear", "Apple", "apple", "Zebra"].sorted_by(fn(name) {
  name.lowercase()
}) == ["Apple", "apple", "pear", "Zebra"]
test ["plum", "fig", "apple"].sorted_by(fn(name) { name.characters.count }) == [
  "fig",
  "plum",
  "apple",
]
test [3, -1, -2].sorted_by(fn(n) { n.size() }) == [-1, -2, 3]
test ["plum", "fig"].sorted_by(size) == ["fig", "plum"]
test ["plum", "watermelon", "fig"].sorted_by(size) fails TooLong("watermelon")
test [3, 1, 2].sorted_by(
  fn(n) { n },
  stable: false,
) == [1, 2, 3]

test names(players.sorted_by_each([
  falling(fn(player) { player.score }),
  rising(fn(player) { player.name }),
])) == ["Ann", "Zoe", "Bo", "Mira", "Tom"]
test names(players.sorted_by_each([rising(fn(player) { player.score })])) == [
  "Tom",
  "Mira",
  "Bo",
  "Ann",
  "Zoe",
]
test names(players.sorted_by_each([])) == ["Mira", "Ann", "Bo", "Zoe", "Tom"]
test {
  const by_score = falling(fn(player: Player) { player.score })
  const by_name = rising(fn(player: Player) { player.name })
  names(players.sorted_by_each([
    by_score,
    by_name,
  ])) == names(players.sorted_by_each([by_score, by_name])
    .reversed()
    .sorted_by_each([by_score, by_name]))
}
