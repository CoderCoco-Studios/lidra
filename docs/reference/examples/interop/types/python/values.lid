module Values "Show what each Lidra type becomes in Python."

import describe,
  show,
  swap,
  Person,
  other,
  Color,
  pair,
  third,
  week_later,
  twice,
  next_day,
  by_size,
  odd from python "values.py"

fn run(terminal: system.Terminal) fails PythonError {
  const nothing: Option<Text> = None
  const price: Decimal = 0.10
  terminal.print(try describe(7))
  terminal.print(try describe(2.5))
  terminal.print(try describe("seven"))
  terminal.print(try describe(true))
  terminal.print(try describe(nothing))
  terminal.print(try describe([1, 2]))
  terminal.print(try describe(["a": 1]))
  terminal.print(try describe(Set([1, 2])))
  terminal.print(try describe("abc".bytes))
  terminal.print(try describe(Time(0)))
  terminal.print(try describe(Date(year: 2027, month: 1, day: 30)))
  terminal.print(try describe(90.seconds))
  terminal.print(try describe(price))
  terminal.print(try show(price))
  terminal.print(try show(9007199254740993))
  terminal.print(try show(Time(0)))
  const it = try swap(Person(first_name: "Ann", last_name: Some("Lee")))
  const last = it.last_name else "nobody"
  terminal.print("{it.first_name} {last}")
  match try other(Red) {
    Red => terminal.print("red")
    DarkBlue => terminal.print("dark blue")
  }
  const both = try pair(name: "tea", count: 2)
  terminal.print("{both.first} {both.second}")
  terminal.print("{try third(price)}")
  terminal.print(
    (try week_later(Date(year: 2027, month: 1, day: 30))).to_text(),
  )
  terminal.print("{(try twice(90.seconds)).whole_seconds()}")
  terminal.print((try next_day(Time(0))).to_text())
  const sized = try by_size(["a", "bcd"])
  terminal.print(sized[3] else "none")
  terminal.print("{(try odd(Set([1, 2, 3]))).count}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    PythonError as problem => system.exit(1, saying: problem.message)
  }
}
