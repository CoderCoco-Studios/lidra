module Forms "Show dates and times written in other forms."

const us = "month/day/year"

fn run(terminal: system.Terminal) fails NotADate, NotATime {
  const due = try Date.read("5/1/2027", as: "day/month/year")
  terminal.print(due.to_text())
  terminal.print(due.to_text(as: "month_name day, year"))
  terminal.print(due.to_text(as: us))
  terminal.print(due.to_text(as: "weekday, month_name nth_day, year"))
  terminal.print(
    due.to_text(as: "short_weekday padded_day short_month short_year"),
  )
  terminal.print(due.to_text(as: "year''padded_month''padded_day"))
  terminal.print(due.to_text(as: "day 'of' month_name"))
  terminal.print(
    due.to_text(as: "week_year-'W'week, 'quarter' quarter, 'day' day_of_year"),
  )
  const time = TimeOfDay(hour: 15, minute: 4, second: 5.123)
  terminal.print(time.to_text(as: "hour_12:minute am_pm"))
  terminal.print(time.to_text(as: "padded_hour:minute:second.millisecond"))
  terminal.print(TimeOfDay(
    hour: 8,
    minute: 5,
  ).to_text(as: "hour:minute, padded_hour"))
  const local = try LocalTime.read(
    "Jan 5, 2027 3:04 pm",
    as: "short_month day, year hour_12:minute am_pm",
  )
  terminal.print(local.to_text())
  const zoned = try ZonedTime.read(
    "2027-01-05 09:30 +01:00",
    as: "year-padded_month-padded_day padded_hour:minute offset",
  )
  terminal.print(zoned.time.to_text())
  terminal.print(
    zoned.to_text(as: "day month_name year, hour:minute (zone, offset)"),
  )
  terminal.print((try TimeOfDay.read("7:05", as: "hour:minute")).to_text())
  terminal.print(
    (try Date.read("5 JANUARY 27", as: "day month_name short_year")).to_text(),
  )
  match Date.read("31/02/2027", as: "day/month/year") {
    date => terminal.print(date.to_text())
    NotADate(text, like) => terminal.print("{text} is not like {like}")
  }
  match Date.read("Monday 5/1/2027", as: "weekday day/month/year") {
    date => terminal.print(date.to_text())
    NotADate as problem => terminal.print(problem.message)
  }
  match Date.read("5/1/2027") {
    date => terminal.print(date.to_text())
    NotADate as problem => terminal.print(problem.message)
  }
  match TimeOfDay.read("9.30") {
    read => terminal.print(read.to_text())
    NotATime as problem => terminal.print(problem.message)
  }
  match Time.read("yesterday") {
    read => terminal.print(read.to_text())
    NotATime as problem => terminal.print(problem.message)
  }
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NotADate | NotATime as problem => system.exit(1, saying: problem.message)
  }
}
