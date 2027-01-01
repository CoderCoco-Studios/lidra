module Dates "Show what Date and Duration do."

fn run(terminal: system.Terminal) fails NotADate {
  const due = Date(year: 2027, month: 1, day: 31)
  terminal.print(due.to_text())
  terminal.print(due.add_days(30).to_text())
  terminal.print(due.add_months(1).to_text())
  terminal.print(due.add_years(-1).to_text())
  terminal.print(due.add_weeks(2).to_text())
  terminal.print(due.add_quarters(1).to_text())
  terminal.print(due.weekday.name())
  terminal.print(due.month_name())
  terminal.print(
    "{due.year} {due.month} {due.day} {due.quarter} {due.day_of_year}",
  )
  const start = try Date.read("2027-01-05")
  terminal.print("{due.days_since(start)} {start.days_since(due)}")
  terminal.print(
    "{start.days_until(due)} {start.weeks_until(due)} {start.months_until(due)} {start.years_until(due)}",
  )
  if start < due { terminal.print("start is earlier") }
  if due.is_weekend() { terminal.print("due is on a weekend") }
  terminal.print(start.start_of(Week).to_text())
  terminal.print(start.start_of(Week, week_starts: Sunday).to_text())
  terminal.print(start.end_of(Week).to_text())
  terminal.print(start.start_of(Month).to_text())
  terminal.print(start.end_of(Month).to_text())
  terminal.print(start.start_of(Quarter).to_text())
  terminal.print(start.end_of(Quarter).to_text())
  terminal.print(start.start_of(Year).to_text())
  terminal.print(start.end_of(Year).to_text())
  terminal.print(start.next(Friday).to_text())
  terminal.print(start.next(Tuesday).to_text())
  terminal.print(start.previous(Monday).to_text())
  terminal.print(start.previous(Tuesday).to_text())
  terminal.print(start.add_working_days(5).to_text())
  terminal.print(
    start.add_working_days(5, holidays: [Date(year: 2027, month: 1, day: 6)])
      .to_text(),
  )
  terminal.print(start.add_working_days(-2).to_text())
  const born = Date(year: 1990, month: 2, day: 28)
  terminal.print("{born.years_until(start)}")
  terminal.print(born.period_until(start).to_text())
  terminal.print((start + Period(years: 1, months: 2)).to_text())
  terminal.print((start - Period(days: 3)).to_text())
  terminal.print(Period(days: 1).to_text())
  terminal.print(Period().to_text())
  terminal.print(start.add_days(1).compared_to(start))
  terminal.print(start.add_days(3).compared_to(start))
  terminal.print(start.add_days(-15).compared_to(start))
  terminal.print(start.add_months(5).compared_to(start))
  terminal.print(start.add_years(-3).compared_to(start))
  terminal.print(start.compared_to(start))
  terminal.print([due, start].sorted()
    .map(fn(date) { date.to_text() })
    .join(" "))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NotADate as problem => system.exit(1, saying: problem.message)
  }
}
