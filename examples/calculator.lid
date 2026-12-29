goal Calculator "Quick sums in the terminal, with a running total."
  rule safe_divide "Dividing by zero shows a message and keeps the total."
  choice in_order "2, then + 3, then * 4 gives 20. Math-class order (14) lost: people expect a running total."
  choice ten_places "Shows up to 10 decimal places. All 34 digits lost: too long to read. The total still keeps them."

app Calculator for Calculator
  state total: Decimal = 0

error CannotDivide(total: Text) "Can't divide by 0. Still {total}."

action set(n: Decimal) { total = n }
action add(n: Decimal) { total += n }
action subtract(n: Decimal) { total -= n }
action multiply(n: Decimal) { total *= n }

action divide(n: Decimal) fails CannotDivide
  keeps safe_divide
{
  if n == 0 { fail CannotDivide(shown(total)) }
  total = total / n
}

action clear() { total = 0 }

fn shown(n: Decimal) -> Text
  keeps ten_places
{
  "{n.round(10)}"
}

fn read(line: Text) -> Action fails NotANumber {
  match line {
    "clear" => clear()
    "+{n}" => add(try Decimal(n))
    "-{n}" => subtract(try Decimal(n))
    "*{n}" => multiply(try Decimal(n))
    "/{n}" => divide(try Decimal(n))
    _ => set(try Decimal(line))
  }
}

fn show(calculator: Calculator) -> Text { shown(calculator.total) }

fn main(terminal: Terminal) { terminal.run(read, show) }

test in_order: after [set(2), add(3), multiply(4)] total == 20
test safe_divide: typing ["8", "/ 0"] shows ["8", "Can't divide by 0. Still 8."]
test ten_places: typing ["1", "/ 3", "* 3"] shows ["1", "0.3333333333", "1"]
