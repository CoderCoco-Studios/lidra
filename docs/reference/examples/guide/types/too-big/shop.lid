module Shop "Take orders for tea."

fn run(terminal: system.Terminal, settings: system.Settings) fails TooBig {
  const count = settings.words.count + 300
  const small = try UInt8(count)
  terminal.print("{small}")
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    TooBig as problem => system.exit(1, saying: problem.message)
  }
}
