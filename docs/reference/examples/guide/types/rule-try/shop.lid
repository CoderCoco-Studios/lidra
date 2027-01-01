module Shop "Take orders for tea."

type Percent: Int "A share of 100."
  rule in_range "From 0 to 100." { value >= 0 and value <= 100 }

fn run(terminal: system.Terminal, settings: system.Settings)
  fails Percent.in_range
{
  const share = try Percent(settings.words.count + 200)
  terminal.print("{share.value}")
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    Percent.in_range as problem => system.exit(1, saying: problem.message)
  }
}
