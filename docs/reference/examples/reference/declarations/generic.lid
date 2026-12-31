goal Generic "Show functions that work for many types."

module Generic for Generic

error Empty "There is nothing to pick from."

fn last_or<T>(items: List<T>, fallback: T) -> T { items.last() else fallback }

fn largest<T: Ordered>(items: List<T>) -> T fails Empty {
  var best = items[0] else fail Empty
  for item in items {
    if item > best { best = item }
  }
  best
}

fn each_twice<T, E>(items: List<T>, change: fn(T) -> T fails E) -> List<T>
  fails E
{
  var changed: List<T> = []
  for item in items {
    const once = try change(item)
    changed = changed.add(try change(once))
  }
  changed
}

fn main(terminal: Terminal) {
  const word = last_or(items: [], fallback: "none")
  terminal.print("{last_or(items: [1, 2, 3], fallback: 0)} {word}")
  match largest([3, 9, 4]) {
    most => terminal.print("{most}")
    Empty as problem => terminal.print(problem.message)
  }
  const doubled = each_twice(
    items: [1, 2],
    change: fn(n) { n * 2 },
  )
  terminal.print("{doubled.count} {doubled[1] else 0}")
}
