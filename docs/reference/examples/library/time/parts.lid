module Parts "Show ranges of days and the parts of a date."

fn made(year: Int, month: Int, day: Int) -> Text {
  match Date(year, month, day) {
    date => date.to_text()
    NoSuchDate as problem => problem.message
  }
}

fn run(terminal: system.Terminal) fails NotADate {
  const start = Date(year: 2027, month: 1, day: 4)
  const trip = start.up_to(start.add_days(4))
  terminal.print("{trip.count}")
  terminal.print(trip.days().map(fn(day) { day.weekday.name() }).join(" "))
  if trip.contains(Date(year: 2027, month: 1, day: 8)) {
    terminal.print("the 8th is in it")
  }
  if not trip.overlaps(Date(year: 2027, month: 1, day: 9).up_to(Date(
    year: 2027,
    month: 1,
    day: 12,
  ))) {
    terminal.print("no overlap")
  }
  terminal.print("{start.up_to(start.add_days(-1)).count}")
  terminal.print("{trip.start.day} {trip.finish.day}")
  const month = start.year_month()
  terminal.print(month.to_text())
  terminal.print(month.first_day().to_text())
  terminal.print(month.last_day().to_text())
  terminal.print(month.add_months(13).to_text())
  terminal.print((try YearMonth.read("2030-12")).to_text())
  const birthday = Date(year: 2024, month: 2, day: 29).month_day()
  terminal.print(birthday.to_text())
  terminal.print(birthday.in_year(2027).to_text())
  terminal.print(birthday.in_year(2028).to_text())
  terminal.print((try MonthDay.read("12-25")).in_year(2027).weekday.name())
  const week = Date(year: 2027, month: 1, day: 1).year_week()
  terminal.print(week.to_text())
  terminal.print(week.day(Monday).to_text())
  terminal.print((try YearWeek.read("2027-W01")).day(Sunday).to_text())
  terminal.print("{YearWeek(year: 2026, week: 53).week}")
  terminal.print(made(year: 2027, month: 2, day: 29))
  terminal.print(made(year: 2028, month: 2, day: 29))
  match YearMonth.read("2027-13") {
    read => terminal.print(read.to_text())
    NotADate as problem => terminal.print(problem.message)
  }
  if YearMonth(year: 2027, month: 1) < YearMonth(year: 2027, month: 2) {
    terminal.print("January is first")
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NotADate as problem => system.exit(1, saying: problem.message)
  }
}
