module Values "Show what each Lidra type becomes in JavaScript."

import describe,
  whole,
  big,
  half,
  money,
  reversed,
  next_day,
  sizes,
  swap,
  find,
  kinds,
  show,
  Person from js "./values.js"

fn run(terminal: system.Terminal) fails JSError {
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
  terminal.print(try describe(price))
  terminal.print(try describe(Person(first_name: "Ann", last_name: None)))
  terminal.print("{try whole(7)}")
  terminal.print("{try big()}")
  terminal.print("{try half(5)}")
  terminal.print("{try money(price)}")
  terminal.print((try reversed("abc".bytes)).to_hex())
  terminal.print((try next_day(Time(0))).to_text())
  const all = try sizes(["a", "bcd"])
  const size = all["bcd"] else 0
  terminal.print("{size}")
  const it = try swap(Person(first_name: "Ann", last_name: Some("Lee")))
  const last = it.last_name else "nobody"
  terminal.print("{it.first_name} {last}")
  terminal.print((try find(words: ["tea", "milk"], start: "m")) else "none")
  terminal.print((try find(words: ["tea", "milk"], start: "x")) else "none")
  terminal.print(try show(price))
  terminal.print(try show(UInt8(200)))
  terminal.print(try show(1.0))
  terminal.print(try show(Date(year: 2027, month: 1, day: 30)))
  terminal.print(try show(90.seconds))
  terminal.print(try show(9007199254740991))
  const exact: Decimal = 12345678901234567890.123456789
  terminal.print(try show(exact))
  terminal.print("{try money(exact)}")
  terminal.print((try kinds()).join(" "))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
