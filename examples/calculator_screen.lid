goal CalculatorScreen "Quick sums on a keypad, with a running total."
  rule safe_divide "Dividing by zero shows a message and keeps the total."
  choice in_order "2, then + 3, then × 4 gives 20. Math-class order (14) lost: people expect a running total."
  choice ten_places "Shows up to 10 decimal places. All 34 digits lost: too long to read. The total still keeps them."
  choice later_sign "A sign pressed straight after a sign takes its place. A minus that makes the next number negative lost: + then - would mean two things."
  choice equals_once "Pressing = again changes nothing. Repeating the last step lost: it is too easy to do by accident."
  choice fresh_start "After =, a digit starts a new sum and a sign carries on from the total. Always carrying on lost: only Clear could start again."

app CalculatorScreen for CalculatorScreen
  state total: Decimal = 0
  state pending: Sign = Fresh
  state typed: Text = ""

type Sign = Fresh | Plus | Minus | Times | Over

error CannotDivide(total: Text) "Can't divide by 0. Still {total}."

action digit(key: Text) {
  if typed == "0" { typed = key } else { typed = "{typed}{key}" }
}

action point() {
  if typed == "" {
    typed = "0."
  } else if not typed.contains(".") {
    typed = "{typed}."
  }
}

action choose(sign: Sign) fails CannotDivide, NotANumber
  keeps safe_divide, in_order, later_sign
{
  if typed != "" {
    total = try worked(so_far: total, sign: pending, entry: typed)
  }
  typed = ""
  pending = sign
}

action equals() fails CannotDivide, NotANumber
  keeps safe_divide, equals_once, fresh_start
{
  if typed != "" {
    total = try worked(so_far: total, sign: pending, entry: typed)
  }
  typed = ""
  pending = Fresh
}

action clear() {
  total = 0
  typed = ""
  pending = Fresh
}

fn worked(so_far: Decimal, sign: Sign, entry: Text) -> Decimal
  fails CannotDivide, NotANumber
  keeps safe_divide, in_order
{
  const number = try entered(entry)
  match sign {
    Fresh => number
    Plus => so_far + number
    Minus => so_far - number
    Times => so_far * number
    Over => {
      if number == 0 { fail CannotDivide(shown(so_far)) }
      so_far / number
    }
  }
}

fn entered(entry: Text) -> Decimal fails NotANumber {
  const digits = match entry {
    "{whole}." => whole
    _ => entry
  }
  try Decimal(digits)
}
test entered("5.") == 5

fn shown(n: Decimal) -> Text
  keeps ten_places
{
  "{n.round(10)}"
}

fn mark(sign: Sign) -> Text {
  match sign {
    Fresh => ""
    Plus => "+"
    Minus => "-"
    Times => "×"
    Over => "÷"
  }
}

fn waiting(sign: Sign, entry: Text) -> Text {
  [mark(sign), entry].filter(fn(part) { part != "" }).join(" ")
}
test waiting(sign: Over, entry: "0") == "÷ 0"

view Front(calculator: CalculatorScreen) {
  Page(title: "Calculator") {
    Column(gap: Small) {
      Readout(label: "Total", words: shown(calculator.total))
      Readout(
        label: "Next",
        words: waiting(sign: calculator.pending, entry: calculator.typed),
      )
      Keypad()
    }
  }
}
test Front(CalculatorScreen()).read().contains("Total: 0")

view Keypad() {
  Column(gap: Small) {
    KeyRow(keys: ["7", "8", "9"], sign: Over)
    KeyRow(keys: ["4", "5", "6"], sign: Times)
    KeyRow(keys: ["1", "2", "3"], sign: Minus)
    Row(gap: Small) {
      Button(label: "0", press: digit("0"))
      Button(label: ".", press: point())
      Button(label: "=", press: equals(), tone: Strong)
      SignKey(Plus)
    }
    Button(label: "Clear", press: clear(), tone: Danger)
  }
}

view KeyRow(keys: List<Text>, sign: Sign) {
  Row(gap: Small) {
    for key in keys keyed key { Button(label: key, press: digit(key)) }
    SignKey(sign)
  }
}

view SignKey(sign: Sign) { Button(label: mark(sign), press: choose(sign)) }

fn presses(keys: Text) -> List<Step> {
  keys.split(" ").map(fn(key) { Press(key) })
}

fn main(screen: Screen) { screen.run(Front) }

test in_order: doing presses("2 + 3 × 4 =") shows ["Total: 20"]
test safe_divide: doing presses("8 ÷ 0 =") shows [
  "Total: 8",
  "Next: ÷ 0",
  "Can't divide by 0. Still 8.",
]
test safe_divide: doing presses("8 ÷ 0 = 2 =") shows ["Total: 4"]
test ten_places: doing presses("1 ÷ 3 =") shows ["Total: 0.3333333333"]
test ten_places: doing presses("1 ÷ 3 × 3 =") shows ["Total: 1"]
test later_sign: doing presses("2 + × 3 =") shows ["Total: 6"]
test equals_once: doing presses("2 + 3 = =") shows ["Total: 5"]
test fresh_start: doing presses("2 + 3 = 4 =") shows ["Total: 4"]
test fresh_start: doing presses("2 + 3 = × 4 =") shows ["Total: 20"]
test doing presses("0 0 7 . . 5 0 +") shows ["Total: 7.5", "Next: +"]
test after [digit("2"), choose(Plus), digit("3"), equals()] total == 5
