module Deep "Add up the numbers from 1 to n in two ways."
  rule same "Both ways give the same sum."

recursive fn sum_to(n: Int) -> Int
  ends "At zero."
{
  if n <= 0 { 0 } else { n + sum_to(n - 1) }
}

recursive fn sum_from(n: Int, so_far: Int) -> Int
  ends "At zero."
{
  if n <= 0 { so_far } else { sum_from(n: n - 1, so_far: so_far + n) }
}
test same: sum_to(100) == sum_from(n: 100, so_far: 0)

fn run(terminal: system.Terminal, settings: system.Settings) fails NotANumber {
  const n = try Int(settings.words.first() else "100")
  terminal.print("last step: {sum_from(n, so_far: 0)}")
  terminal.print("not last step: {sum_to(n)}")
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    NotANumber as problem => system.exit(1, saying: problem.message)
  }
}
