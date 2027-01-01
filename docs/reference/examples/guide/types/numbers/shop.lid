module Shop "Take orders for tea."

fn run(terminal: system.Terminal, settings: system.Settings)
  fails DivideByZero, TooBig
{
  const people = settings.words.count + 2
  const whole = 7
  const exact = 0.1 + 0.2
  const quick: Float = 0.1
  const sum = quick + 0.2
  const half = 7 / 2
  const each = try 7 / people
  const small: Int8 = 100
  const wider = small + small
  const byte = try UInt8(people)
  const level: UInt8 = (people * 200).clamp()
  terminal.print("{whole} {exact} {sum} {half} {each} {wider} {byte} {level}")
  terminal.print("{7.quotient(2)} {7.remainder(2)} {2.power(10)}")
  const as_float = Float(whole)
  const back = try 2.75.whole()
  const mixed = whole + 0.5
  terminal.print("{as_float} {back} {mixed}")
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    DivideByZero | TooBig as problem => system.exit(1, saying: problem.message)
  }
}
