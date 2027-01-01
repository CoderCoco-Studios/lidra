module Ages "Read an age that somebody typed."

error NotAnAge(typed: Text) "\"{typed}\" is not an age."
error TooOld(age: Int) "Nobody is {age}."

fn read_age(typed: Text) -> Int fails NotAnAge, TooOld {
  match Int(typed) {
    number => if number > 150 { fail TooOld(number) } else { number }
    NotANumber => fail NotAnAge(typed)
  }
}

fn next_year(typed: Text) -> Int fails NotAnAge, TooOld {
  const now = try read_age(typed)
  now + 1
}

fn run(terminal: system.Terminal) fails NotAnAge, TooOld {
  const first = try next_year("41")
  terminal.print("{first}")
  match next_year("900") {
    number => terminal.print("{number}")
    TooOld as problem => terminal.print("Refused: {problem.message}")
    NotAnAge => terminal.print("Not a number")
  }
  const last = try next_year("old")
  terminal.print("{last} is never printed")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NotAnAge | TooOld as problem => system.exit(1, saying: problem.message)
  }
}
