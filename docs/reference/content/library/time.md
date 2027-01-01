---
title: Time and dates
summary: Every date and time type in the standard library, with its math, its text forms, its zones and its errors.
---

Lidra has one type for each idea of time: a day on the calendar, a moment, what a wall clock shows, a length of time, and so on. The checker keeps them apart, so a birthday is never stored as a moment and a number of minutes is never taken for a number of seconds.

Everything on this page is plain data and plain functions: the same inputs give the same result on every run and every system. The two things that are not, the time now and the rules of a named time zone, come only from a [`system.Clock`](system.md#clock), which is an access that `main` hands on.

:::why
Most mistakes with time come from one type doing several jobs. A date stored as a moment moves by a day when someone travels. With a type for each idea, the checker refuses the mix before the program runs.
:::

## How to read the signatures

Signatures are shown as the library declares them in `core.lid`.

| Declared as | Means | You write |
| --- | --- | --- |
| `fn Date.add_days(days: Int) -> Date` | A method of a value | `due.add_days(30)` |
| `fn Date.weekday -> Weekday` | A value read without parentheses | `due.weekday` |
| `fn Date..read(text: Text, as: Text = "") -> Date` | A function of the type itself (two dots) | `Date.read("2027-01-05")` |

An input with `= value` can be left out. A function that lists errors after `fails` needs `try` or `match` at the call, as [Errors](../guide/errors.md) describes.

## Summary

| Type | Is | Made with | As text |
| --- | --- | --- | --- |
| [`Duration`](#duration) | A length of time | `5.seconds`, `1.5.hours` | None. In JSON, a number of seconds |
| [`Date`](#date) | A day on the calendar | `Date(year: 2027, month: 1, day: 5)` | `2027-01-05` |
| [`TimeOfDay`](#timeofday) | What a wall clock shows | `TimeOfDay(hour: 9, minute: 30)` | `09:30:00` |
| [`LocalTime`](#localtime) | A date and a time of day, in no particular place | `LocalTime(date, time)` | `2027-01-05T09:30:00` |
| [`Time`](#time) | One moment, the same for everybody | `clock.now()`, `Time.read(text)` | `2027-01-05T08:30:00Z` |
| [`Zone`](#zone) | A place's rules for its clocks | `Zone.utc`, `Zone.fixed(hours: 2)`, `clock.zone_of(name)` | Its `name` |
| [`ZonedTime`](#zonedtime) | A moment that remembers its zone | `time.in_zone(zone)` | `2027-01-05T09:30:00+01:00` |
| [`Period`](#period) | Years, months and days together | `Period(years: 1, months: 2)` | `1 year, 2 months` |
| [`DateRange`](#daterange) | From one day to another, both included | `start.up_to(finish)` | |
| [`YearMonth`](#yearmonth) | A month of one year | `date.year_month()` | `2027-01` |
| [`MonthDay`](#monthday) | A day of every year, such as a birthday | `date.month_day()` | `01-05` |
| [`YearWeek`](#yearweek) | A numbered week | `date.year_week()` | `2027-W01` |
| [`Weekday`](#weekday) | `Monday` to `Sunday` | The case's name | |
| [`CalendarPart`](#calendarpart) | `Week`, `Month`, `Quarter` or `Year` | The case's name | |

In [JSON](json.md), `Date`, `TimeOfDay`, `LocalTime`, `Time`, `YearMonth`, `MonthDay` and `YearWeek` are written as the text in the last column. A `Zone` is not data, so a `Zone` and a `ZonedTime` cannot be written as JSON or compared with `==`.

| Operator | Gives |
| --- | --- |
| `Duration + Duration`, `Duration - Duration` | `Duration` |
| `Duration * number`, `number * Duration` | `Duration` |
| `Time - Time` | `Duration` |
| `Time + Duration`, `Time - Duration` | `Time` |
| `Date + Period`, `Date - Period` | `Date` |
| `<`, `<=`, `>`, `>=`, `==`, `!=` | `Bool`, on every type here except `Zone`, `ZonedTime`, `Period` and `DateRange`, which have no order |

The checker refuses every other sum with these types (`TIME-003`). There is no division of a `Duration`: divide the number first, or use `in_seconds()`.

| Error | Fields | Given by |
| --- | --- | --- |
| [`NotADate`](#notadate) | `text`, `like` | `read` on `Date`, `YearMonth`, `MonthDay`, `YearWeek` |
| [`NotATime`](#notatime) | `text`, `like` | `read` on `TimeOfDay`, `LocalTime`, `Time`, `ZonedTime` |
| [`NoSuchZone`](#nosuchzone) | `name` | `clock.zone_of` |
| `NoSuchDate`, `NoSuchTime`, `NoSuchMonth`, `NoSuchDay`, `NoSuchWeek` | none | Making a `Date`, `TimeOfDay`, `YearMonth`, `MonthDay` or `YearWeek` from numbers that no calendar or clock has |

The examples on this page are fragments of five programs: `durations.lid`, `dates.lid`, `moments.lid`, `forms.lid` and `parts.lid`. Each fragment is followed by what it prints. In them, `due` is 31 January 2027 and `start` is 5 January 2027:

```lidra
const due = Date(year: 2027, month: 1, day: 31)
const start = try Date.read("2027-01-05")
```

## Duration

```lidra
export type Duration: Decimal "A length of time, in seconds, so that a number of minutes is never taken for one."
```

A `Duration` is a length of time. It is a named type over `Decimal`, counted in seconds, so it is exact.

You make one from a number with `milliseconds`, `seconds`, `minutes` or `hours`. Durations add, subtract, multiply by a number and compare. As JSON a `Duration` is its number of seconds.

```lidra
if 90.minutes > 1.hours { terminal.print("longer than an hour") }
if 60.seconds == 1.minutes { terminal.print("the same length") }
```

```text
longer than an hour
the same length
```

There is no `days`. A day has 23 or 25 hours when clocks change, so days are added to a [`Date`](#dateadd_days) and hours to a [`Time`](#time). The checker says so:

```console
$ lidra check days.lid
days.lid:4:35: an Int has no days
    terminal.print((clock.now() + 1.days).to_text())
                                    ^
  try: add_days on a Date, since a day can have 23 or 25 hours
  module Days: Show that a day is no length of time.
```

### Decimal.milliseconds

```lidra
fn Decimal.milliseconds -> Duration
```

Gives the number as a length of time in milliseconds. It is read without parentheses, on any number: `250.milliseconds`.

```lidra
terminal.print("{250.milliseconds.in_seconds()}")
```

```text
0.25
```

### Decimal.seconds

```lidra
fn Decimal.seconds -> Duration
```

Gives the number as a length of time in seconds: `5.seconds`, `2.5.seconds`.

```lidra
terminal.print("{2.5.seconds.whole_seconds()}")
```

```text
2
```

### Decimal.minutes

```lidra
fn Decimal.minutes -> Duration
```

Gives the number as a length of time in minutes.

```lidra
terminal.print("{(90.minutes + 30.seconds).in_seconds()}")
```

```text
5430
```

### Decimal.hours

```lidra
fn Decimal.hours -> Duration
```

Gives the number as a length of time in hours.

```lidra
terminal.print("{1.5.hours.in_minutes()}")
```

```text
90
```

### Duration.in_seconds

```lidra
fn Duration.in_seconds() -> Decimal
```

Gives the length in seconds, with its fraction.

### Duration.in_minutes

```lidra
fn Duration.in_minutes() -> Decimal
```

Gives the length in minutes, with its fraction.

### Duration.in_hours

```lidra
fn Duration.in_hours() -> Decimal
```

Gives the length in hours, with its fraction.

```lidra
terminal.print("{(90.minutes * 2).in_hours()}")
```

```text
3
```

### Duration.whole_seconds

```lidra
fn Duration.whole_seconds() -> Int
```

Gives the length in whole seconds, with the part of a second dropped. A length of more seconds than an `Int` holds is a bug.

### sum of a list of durations

```lidra
fn List<Duration>.sum() -> Duration
```

Gives the total of a list of durations, and a duration of 0 for an empty list.

```lidra
terminal.print("{[5.seconds, 2.minutes].sum().in_seconds()}")
```

```text
125
```

## Date

```lidra
export type Date {
  year: Int
  month: Int
  day: Int
  rule NoSuchDate "There is no such day on the calendar." {
    year >= 1 and year <= 9999 and month >= 1 and month <= 12 and day >= 1 and day <= days_in(year, month)
  }
}
```

A `Date` is a day on the Gregorian calendar, in a year from 1 to 9999. It has no time and no zone. Dates compare with `<` and `==`, sort, and can be keys of a map.

`Date(year:, month:, day:)` makes one. With fixed numbers the checker tests the rule while it checks, and the call cannot fail:

```console
$ lidra check no_such_day.lid
no_such_day.lid:4:18: this breaks rule NoSuchDate of Date: There is no such day on the calendar.
    terminal.print(Date(year: 2027, month: 2, day: 30).to_text())
                   ^
  module NoSuchDay: Show a date that no calendar has.
```

With numbers that are known only when the program runs, the call can fail with `NoSuchDate`, and needs `try` or `match` (`TIME-001`):

```lidra
fn made(year: Int, month: Int, day: Int) -> Text {
  match Date(year, month, day) {
    date => date.to_text()
    NoSuchDate as problem => problem.message
  }
}
```

```lidra
terminal.print(made(year: 2027, month: 2, day: 29))
terminal.print(made(year: 2028, month: 2, day: 29))
```

```text
There is no such day on the calendar.
2028-02-29
```

The fields `year`, `month` and `day` are read as on any record. Math that would leave the years 1 to 9999 is a bug.

### Date.to_text

```lidra
fn Date.to_text(as: Text = "") -> Text
```

Gives the date as text: `2027-01-05` (ISO 8601) without `as`, or in the [form](#forms) that `as` names.

```lidra
terminal.print(due.to_text())
```

```text
2027-01-31
```

### Date..read

```lidra
fn Date..read(text: Text, as: Text = "") -> Date fails NotADate
```

Gives the date that a text stands for. Without `as` the text must be exactly `2027-01-05`: four digits, two and two. With `as` it must be in that [form](#forms).

Fails: `NotADate(text, like)` for any other text, and for a day that no calendar has. `like` is an example in the form that was wanted.

```lidra
match Date.read("5/1/2027") {
  date => terminal.print(date.to_text())
  NotADate as problem => terminal.print(problem.message)
}
```

```text
"5/1/2027" is not a date such as 2027-01-05.
```

:::why
`5/1/2027` is in January for one reader and in May for another, and a wrong guess looks right. So `read` takes ISO 8601 alone unless the form is said in words.
:::

### Date.add_days

```lidra
fn Date.add_days(days: Int) -> Date
```

Gives the date that many days later. A number below 0 goes back.

```lidra
terminal.print(due.add_days(30).to_text())
```

```text
2027-03-02
```

### Date.add_weeks

```lidra
fn Date.add_weeks(weeks: Int) -> Date
```

Gives the date that many weeks later: `add_days(weeks * 7)`.

```lidra
terminal.print(due.add_weeks(2).to_text())
```

```text
2027-02-14
```

### Date.add_months

```lidra
fn Date.add_months(months: Int) -> Date
```

Gives the same day of the month that many months later. Where that month is shorter, it gives the month's last day, as calendars and other languages do (`TIME-011`).

```lidra
terminal.print(due.add_months(1).to_text())
```

```text
2027-02-28
```

### Date.add_quarters

```lidra
fn Date.add_quarters(quarters: Int) -> Date
```

Gives the date that many quarters later: `add_months(quarters * 3)`.

```lidra
terminal.print(due.add_quarters(1).to_text())
```

```text
2027-04-30
```

### Date.add_years

```lidra
fn Date.add_years(years: Int) -> Date
```

Gives the same day that many years later. 29 February becomes 28 February in a year without one.

```lidra
terminal.print(due.add_years(-1).to_text())
```

```text
2026-01-31
```

### Date.add_working_days

```lidra
fn Date.add_working_days(days: Int, holidays: List<Date> = []) -> Date
```

Gives the date that many working days later, counting no Saturday, no Sunday and no date in `holidays`. A number below 0 goes back (`TIME-063`).

```lidra
terminal.print(start.add_working_days(5).to_text())
terminal.print(
  start.add_working_days(5, holidays: [Date(year: 2027, month: 1, day: 6)])
    .to_text(),
)
terminal.print(start.add_working_days(-2).to_text())
```

```text
2027-01-12
2027-01-13
2027-01-01
```

### Date.days_since

```lidra
fn Date.days_since(start: Date) -> Int
```

Gives the number of days from `start` to this date, below 0 when `start` is later.

```lidra
terminal.print("{due.days_since(start)} {start.days_since(due)}")
```

```text
26 -26
```

### Date.days_until

```lidra
fn Date.days_until(other: Date) -> Int
```

Gives the number of days from this date to `other`, below 0 when `other` is earlier. It is `days_since` read the other way round.

### Date.weeks_until

```lidra
fn Date.weeks_until(other: Date) -> Int
```

Gives the whole weeks from this date to `other`.

### Date.months_until

```lidra
fn Date.months_until(other: Date) -> Int
```

Gives the whole months from this date to `other`. A month counts once its day is reached, or the last day of a shorter month.

### Date.years_until

```lidra
fn Date.years_until(other: Date) -> Int
```

Gives the whole years from this date to `other`. This is how an age is counted: `birthday.years_until(today)`.

```lidra
terminal.print(
  "{start.days_until(due)} {start.weeks_until(due)} {start.months_until(due)} {start.years_until(due)}",
)
```

```text
26 3 0 0
```

```lidra
const born = Date(year: 1990, month: 2, day: 28)
terminal.print("{born.years_until(start)}")
```

```text
36
```

### Date.period_until

```lidra
fn Date.period_until(other: Date) -> Period
```

Gives the exact gap to `other` as a [`Period`](#period) of years, months and days, all of one sign. Adding the period to this date gives `other` (`TIME-061`).

```lidra
terminal.print(born.period_until(start).to_text())
```

```text
36 years, 10 months, 8 days
```

### Date.compared_to

```lidra
fn Date.compared_to(other: Date) -> Text
```

Gives English words for how far this date is from `other`: `today`, `tomorrow`, `yesterday`, `in 3 days`, `2 weeks ago`. It counts days up to 13, then weeks up to 2 months, months up to 2 years, and then years.

```lidra
terminal.print(start.add_days(1).compared_to(start))
terminal.print(start.add_days(3).compared_to(start))
terminal.print(start.add_days(-15).compared_to(start))
terminal.print(start.add_months(5).compared_to(start))
terminal.print(start.add_years(-3).compared_to(start))
terminal.print(start.compared_to(start))
```

```text
tomorrow
in 3 days
2 weeks ago
in 5 months
3 years ago
today
```

### Date.weekday

```lidra
fn Date.weekday -> Weekday
```

Gives the day of the week, a [`Weekday`](#weekday). Read without parentheses.

```lidra
terminal.print(due.weekday.name())
```

```text
Sunday
```

### Date.month_name

```lidra
fn Date.month_name() -> Text
```

Gives the month's English name.

```lidra
terminal.print(due.month_name())
```

```text
January
```

### Date.quarter

```lidra
fn Date.quarter -> Int
```

Gives the quarter of the year, 1 to 4. Read without parentheses.

### Date.day_of_year

```lidra
fn Date.day_of_year -> Int
```

Gives the day's number in its year, 1 to 366. Read without parentheses.

```lidra
terminal.print(
  "{due.year} {due.month} {due.day} {due.quarter} {due.day_of_year}",
)
```

```text
2027 1 31 1 31
```

### Date.is_weekend

```lidra
fn Date.is_weekend() -> Bool
```

Says whether the date is a Saturday or a Sunday.

```lidra
if due.is_weekend() { terminal.print("due is on a weekend") }
```

```text
due is on a weekend
```

### Date.start_of

```lidra
fn Date.start_of(part: CalendarPart, week_starts: Weekday = Monday) -> Date
```

Gives the first day of the week, month, quarter or year that holds this date. A week starts on Monday unless `week_starts` says otherwise.

```lidra
terminal.print(start.start_of(Week).to_text())
terminal.print(start.start_of(Week, week_starts: Sunday).to_text())
terminal.print(start.start_of(Month).to_text())
terminal.print(start.start_of(Quarter).to_text())
terminal.print(start.start_of(Year).to_text())
```

```text
2027-01-04
2027-01-03
2027-01-01
2027-01-01
2027-01-01
```

### Date.end_of

```lidra
fn Date.end_of(part: CalendarPart, week_starts: Weekday = Monday) -> Date
```

Gives the last day of the week, month, quarter or year that holds this date.

```lidra
terminal.print(start.end_of(Week).to_text())
terminal.print(start.end_of(Month).to_text())
terminal.print(start.end_of(Quarter).to_text())
terminal.print(start.end_of(Year).to_text())
```

```text
2027-01-10
2027-01-31
2027-03-31
2027-12-31
```

### Date.next

```lidra
fn Date.next(day: Weekday) -> Date
```

Gives the first date after this one that falls on `day`. It is never the date itself: on a Tuesday, `next(Tuesday)` is a week later.

```lidra
terminal.print(start.next(Friday).to_text())
terminal.print(start.next(Tuesday).to_text())
```

```text
2027-01-08
2027-01-12
```

### Date.previous

```lidra
fn Date.previous(day: Weekday) -> Date
```

Gives the last date before this one that falls on `day`, never the date itself.

```lidra
terminal.print(start.previous(Monday).to_text())
terminal.print(start.previous(Tuesday).to_text())
```

```text
2027-01-04
2026-12-29
```

### Date.up_to

```lidra
fn Date.up_to(finish: Date) -> DateRange
```

Gives the [`DateRange`](#daterange) from this date to `finish`, both included.

### Date.year_month

```lidra
fn Date.year_month() -> YearMonth
```

Gives the date's [`YearMonth`](#yearmonth).

### Date.month_day

```lidra
fn Date.month_day() -> MonthDay
```

Gives the date's [`MonthDay`](#monthday).

### Date.year_week

```lidra
fn Date.year_week() -> YearWeek
```

Gives the numbered week that holds the date, a [`YearWeek`](#yearweek).

## Weekday

```lidra
export type Weekday = Monday | Tuesday | Wednesday | Thursday | Friday | Saturday | Sunday
```

A day of the week, a choice type with seven cases. You write a case by its name: `date.next(Friday)`.

### Weekday.name

```lidra
fn Weekday.name() -> Text
```

Gives the day's English name, such as `Sunday`.

## CalendarPart

```lidra
export type CalendarPart = Week | Month | Quarter | Year
```

Names the part of the calendar that [`start_of`](#datestart_of) and [`end_of`](#dateend_of) go to.

## Period

```lidra
export type Period {
  years: Int
  months: Int
  days: Int
}
```

A `Period` is a number of years, months and days together, as people count them: "one year and two months". Each input starts at 0, so you name only what you need: `Period(months: 2, days: 3)`.

`date + period` and `date - period` move a date. The months of both `years` and `months` move first, stopping at the end of a shorter month, and then the days (`TIME-060`).

```lidra
terminal.print((start + Period(years: 1, months: 2)).to_text())
terminal.print((start - Period(days: 3)).to_text())
```

```text
2028-03-05
2027-01-02
```

A `Period` has no order, because whether one month is longer than 30 days depends on the month.

### Period.to_text

```lidra
fn Period.to_text() -> Text
```

Gives the period in English words, leaving out what is 0.

```lidra
terminal.print(Period(days: 1).to_text())
terminal.print(Period().to_text())
```

```text
1 day
0 days
```

## DateRange

```lidra
export type DateRange {
  start: Date
  finish: Date
}
```

A `DateRange` runs from one day to another, and holds both ends. A range whose `finish` is before its `start` holds no day. [`date.up_to(finish)`](#dateup_to) makes one.

The examples use a trip from Monday 4 January 2027 to the Friday of that week:

```lidra
const start = Date(year: 2027, month: 1, day: 4)
const trip = start.up_to(start.add_days(4))
```

:::why
Both ends are included because that is what people mean by a holiday from Monday to Friday.
:::

### DateRange.count

```lidra
fn DateRange.count -> Int
```

Gives the number of days in the range, 0 for one that ends before it starts. Read without parentheses.

```lidra
terminal.print("{trip.count}")
terminal.print("{start.up_to(start.add_days(-1)).count}")
```

```text
5
0
```

### DateRange.contains

```lidra
fn DateRange.contains(date: Date) -> Bool
```

Says whether a date is in the range.

```lidra
if trip.contains(Date(year: 2027, month: 1, day: 8)) {
  terminal.print("the 8th is in it")
}
```

```text
the 8th is in it
```

### DateRange.overlaps

```lidra
fn DateRange.overlaps(other: DateRange) -> Bool
```

Says whether two ranges share at least one day. A range with no day overlaps nothing.

### DateRange.days

```lidra
fn DateRange.days() -> List<Date>
```

Gives every date of the range, in order.

```lidra
terminal.print(trip.days()
  .map(fn(day) { day.weekday.name() })
  .join(" "))
```

```text
Monday Tuesday Wednesday Thursday Friday
```

## YearMonth

```lidra
export type YearMonth {
  year: Int
  month: Int
  rule NoSuchMonth "A month is from 1 to 12, in a year from 1 to 9999." { year >= 1 and year <= 9999 and month >= 1 and month <= 12 }
}
```

A month of one year, as on a bank card. It compares with `<`, and is written `2027-01` as text and as JSON. Making one from numbers that are not fixed can fail with `NoSuchMonth`.

### YearMonth.first_day

```lidra
fn YearMonth.first_day() -> Date
```

Gives the first date of the month.

### YearMonth.last_day

```lidra
fn YearMonth.last_day() -> Date
```

Gives the last date of the month.

### YearMonth.add_months

```lidra
fn YearMonth.add_months(months: Int) -> YearMonth
```

Gives the month that many months later.

### YearMonth.to_text

```lidra
fn YearMonth.to_text() -> Text
```

Gives the month as `2027-01`.

### YearMonth..read

```lidra
fn YearMonth..read(text: Text) -> YearMonth fails NotADate
```

Gives the month that a text such as `2027-01` stands for.

Fails: `NotADate(text, like: "2027-01")`.

```lidra
const month = start.year_month()
terminal.print(month.to_text())
terminal.print(month.first_day().to_text())
terminal.print(month.last_day().to_text())
terminal.print(month.add_months(13).to_text())
terminal.print((try YearMonth.read("2030-12")).to_text())
```

```text
2027-01
2027-01-01
2027-01-31
2028-02
2030-12
```

```lidra
match YearMonth.read("2027-13") {
  read => terminal.print(read.to_text())
  NotADate as problem => terminal.print(problem.message)
}
```

```text
"2027-13" is not a date such as 2027-01.
```

## MonthDay

```lidra
export type MonthDay {
  month: Int
  day: Int
  rule NoSuchDay "No year has that day." { month >= 1 and month <= 12 and day >= 1 and day <= days_in(year: 2000, month: month) }
}
```

A day of every year, such as a birthday. 29 February is one. It compares with `<`, and is written `01-05`.

### MonthDay.in_year

```lidra
fn MonthDay.in_year(year: Int) -> Date
```

Gives the date of this day in a year. 29 February gives 28 February in a year without one.

### MonthDay.to_text

```lidra
fn MonthDay.to_text() -> Text
```

Gives the day as `02-29`.

### MonthDay..read

```lidra
fn MonthDay..read(text: Text) -> MonthDay fails NotADate
```

Gives the day that a text such as `01-05` stands for.

Fails: `NotADate(text, like: "01-05")`.

```lidra
const birthday = Date(year: 2024, month: 2, day: 29).month_day()
terminal.print(birthday.to_text())
terminal.print(birthday.in_year(2027).to_text())
terminal.print(birthday.in_year(2028).to_text())
terminal.print((try MonthDay.read("12-25")).in_year(2027).weekday.name())
```

```text
02-29
2027-02-28
2028-02-29
Saturday
```

## YearWeek

```lidra
export type YearWeek {
  year: Int
  week: Int
  rule NoSuchWeek "That year has no such week." { year >= 1 and year <= 9999 and week >= 1 and week <= weeks_in(year) }
}
```

A numbered week, counted as ISO 8601 does: weeks start on Monday, and week 1 is the one with the year's first Thursday. So 1 January can belong to the last week of the year before, and some years have 53 weeks. It is written `2027-W01`.

### YearWeek.day

```lidra
fn YearWeek.day(day: Weekday) -> Date
```

Gives the date of a weekday in this week.

### YearWeek.to_text

```lidra
fn YearWeek.to_text() -> Text
```

Gives the week as `2027-W01`.

### YearWeek..read

```lidra
fn YearWeek..read(text: Text) -> YearWeek fails NotADate
```

Gives the week that a text such as `2027-W01` stands for.

Fails: `NotADate(text, like: "2027-W01")`.

```lidra
const week = Date(year: 2027, month: 1, day: 1).year_week()
terminal.print(week.to_text())
terminal.print(week.day(Monday).to_text())
terminal.print((try YearWeek.read("2027-W01")).day(Sunday).to_text())
```

```text
2026-W53
2026-12-28
2027-01-10
```

## TimeOfDay

```lidra
export type TimeOfDay {
  hour: Int
  minute: Int
  second: Decimal
  rule NoSuchTime "No clock shows that time." {
    hour >= 0 and hour <= 23 and minute >= 0 and minute <= 59 and second >= 0 and second < 60
  }
}
```

What a wall clock shows, on a 24-hour clock. `second` starts at 0, so `TimeOfDay(hour: 9, minute: 30)` is enough. Leap seconds are ignored, as computers' own clocks do. With numbers that are not fixed, making one can fail with `NoSuchTime`.

### TimeOfDay.to_text

```lidra
fn TimeOfDay.to_text(as: Text = "") -> Text
```

Gives the time as `09:30:00`, with a fraction of a second only when there is one, or in the [form](#forms) that `as` names.

```lidra
terminal.print(TimeOfDay(hour: 9, minute: 30).to_text())
terminal.print(TimeOfDay(hour: 9, minute: 30, second: 1.5).to_text())
```

```text
09:30:00
09:30:01.5
```

### TimeOfDay..read

```lidra
fn TimeOfDay..read(text: Text, as: Text = "") -> TimeOfDay fails NotATime
```

Gives the time of day that a text stands for: `09:30:00` without `as`, or a text in the form given.

Fails: `NotATime(text, like)`.

```lidra
match TimeOfDay.read("9.30") {
  read => terminal.print(read.to_text())
  NotATime as problem => terminal.print(problem.message)
}
```

```text
"9.30" is not a time such as 09:30:00.
```

## LocalTime

```lidra
export type LocalTime {
  date: Date
  time: TimeOfDay
}
```

A date and a time of day together, in no particular place: "5 January at 9:30". It becomes a moment only with a zone.

### LocalTime.at

```lidra
fn LocalTime.at(zone: Zone) -> Time
```

Gives the moment at which clocks in that zone show this local time.

When clocks change, one hour a year does not exist and one comes twice. For a missing hour, `at` gives the moment as if the clock had not yet moved, so 2:30 becomes 3:30. For a repeated hour it gives the first of the two (`TIME-021`).

```lidra
const missing = LocalTime(
  date: Date(year: 2027, month: 3, day: 28),
  time: TimeOfDay(hour: 2, minute: 30),
)
terminal.print(missing.at(paris).at(paris).to_text())
```

```text
2027-03-28T03:30:00
```

:::why
A fixed answer was chosen over an error: nearly no code would handle the error well, and this answer is the one people expect. Browsers' `Temporal` does the same by default.
:::

### LocalTime.to_text

```lidra
fn LocalTime.to_text(as: Text = "") -> Text
```

Gives the local time as `2027-01-05T09:30:00`, or in the [form](#forms) that `as` names.

### LocalTime..read

```lidra
fn LocalTime..read(text: Text, as: Text = "") -> LocalTime fails NotATime
```

Gives the local time that a text stands for.

Fails: `NotATime(text, like)`.

```lidra
terminal.print((try LocalTime.read("2027-01-05T09:30:00")).to_text())
```

```text
2027-01-05T09:30:00
```

## Time

```lidra
export type Time: Decimal "One moment, the same for everybody, in seconds since 1970 began in UTC."
```

A `Time` is one moment, the same for everybody wherever they are. You get one from [`clock.now()`](system.md#clocknow), from `Time.read`, or from a `LocalTime` and a zone. Moments compare with `<`. Subtracting two gives a `Duration`, and adding a `Duration` gives another moment.

The examples use:

```lidra
const start = try Time.read("2027-01-05T08:30:00Z")
const finish = try Time.read("2027-01-05T12:45:30+01:00")
```

```lidra
terminal.print((start + 90.minutes).to_text())
terminal.print((start - 1.hours).to_text())
terminal.print("{(finish - start).in_minutes()}")
```

```text
2027-01-05T10:00:00Z
2027-01-05T07:30:00Z
195.5
```

### Time.to_text

```lidra
fn Time.to_text() -> Text
```

Gives the moment in UTC as `2027-01-05T08:30:00Z`.

```lidra
terminal.print(finish.to_text())
```

```text
2027-01-05T11:45:30Z
```

### Time..read

```lidra
fn Time..read(text: Text) -> Time fails NotATime
```

Gives the moment that a text stands for. The text ends in `Z` or in a difference from UTC such as `+01:00`.

Fails: `NotATime(text, like: "2027-01-05T09:30:00Z")`.

```lidra
match Time.read("yesterday") {
  read => terminal.print(read.to_text())
  NotATime as problem => terminal.print(problem.message)
}
```

```text
"yesterday" is not a time such as 2027-01-05T09:30:00Z.
```

### Time.at

```lidra
fn Time.at(zone: Zone) -> LocalTime
```

Gives what clocks in that zone show at this moment.

```lidra
const paris = try clock.zone_of("Europe/Paris")
const local = start.at(paris)
terminal.print(local.to_text())
terminal.print(
  "{local.date.day} {local.time.hour} {local.time.minute} {local.time.second}",
)
```

```text
2027-01-05T09:30:00
5 9 30 0
```

### Time.in_zone

```lidra
fn Time.in_zone(zone: Zone) -> ZonedTime
```

Gives a [`ZonedTime`](#zonedtime): this moment, remembering the zone.

### Time.rounded

```lidra
fn Time.rounded(to: Duration) -> Time
```

Gives the nearest moment that is a whole number of that length after the start of its UTC day, a half going up. A length of 0 or less is a bug.

```lidra
terminal.print(finish.rounded(to: 15.minutes).to_text())
```

```text
2027-01-05T11:45:00Z
```

### Time..from_unix

```lidra
fn Time..from_unix(seconds: Decimal) -> Time
```

Gives the moment that many seconds after 1970 began in UTC, the count that computers keep.

```lidra
terminal.print(Time.from_unix(1.5).to_text())
```

```text
1970-01-01T00:00:01.5Z
```

### Time.unix_seconds

```lidra
fn Time.unix_seconds() -> Int
```

Gives the whole seconds from the start of 1970 in UTC to this moment.

```lidra
terminal.print("{start.unix_seconds()}")
```

```text
1799137800
```

## Zone

```lidra
export type Zone native
```

A `Zone` holds a place's rules for its clocks: its difference from UTC, and when its clocks change. A zone is not data: it cannot be compared, written as JSON or used as a key.

`Zone.utc` and `Zone.fixed` need nothing. A named zone such as `Europe/Paris` comes from [`clock.zone_of(name)`](system.md#clockzone_of), and the person's own zone from [`clock.zone()`](system.md#clockzone). The rules are the system's own, read once into the `Zone`. After that, `time.at(zone)` is a plain function of its values.

:::why
Governments change zone rules several times a year. Rules packed into a program would go stale, and rules reachable from any function would let the same test pass today and fail after a system update. So they come through a `system.Clock`, which tests replace.
:::

Runs on: `Zone.utc` and `Zone.fixed` everywhere. For named zones, see [`clock.zone_of`](system.md#clockzone_of).

### Zone..utc

```lidra
fn Zone..utc -> Zone
```

Gives the zone with no difference from UTC. Read without parentheses: `Zone.utc`.

### Zone..fixed

```lidra
fn Zone..fixed(hours: Int, minutes: Int = 0) -> Zone
```

Gives a zone that is always that far from UTC, and never changes its clocks.

### Zone.name

```lidra
fn Zone.name -> Text
```

Gives the zone's name, or its difference from UTC when it has none. Read without parentheses.

```lidra
terminal.print(paris.name)
terminal.print(Zone.utc.name)
terminal.print(Zone.fixed(hours: 5, minutes: 30).name)
terminal.print(Zone.fixed(hours: -8).name)
```

```text
Europe/Paris
UTC
+05:30
-08:00
```

## ZonedTime

```lidra
export type ZonedTime {
  time: Time
  zone: Zone
}
```

A moment that remembers its zone, for showing a time to a person where they are. [`time.in_zone(zone)`](#timein_zone) makes one. It has the fields `time` and `zone`. Because it holds a `Zone`, it is not data: it has no order, cannot be written as JSON, and is not a key of a map. Keep the `Time` and the zone's name instead.

### ZonedTime.local

```lidra
fn ZonedTime.local() -> LocalTime
```

Gives what clocks in its zone show at its moment.

### ZonedTime.to_text

```lidra
fn ZonedTime.to_text(as: Text = "") -> Text
```

Gives the local time followed by the difference from UTC, as `2027-01-05T09:30:00+01:00`, or the [form](#forms) that `as` names. Only a `ZonedTime` can write the parts `offset` and `zone`.

```lidra
const zoned = start.in_zone(paris)
terminal.print(zoned.to_text())
terminal.print(zoned.local().to_text())
terminal.print(zoned.zone.name)
terminal.print(zoned.time.to_text())
```

```text
2027-01-05T09:30:00+01:00
2027-01-05T09:30:00
Europe/Paris
2027-01-05T08:30:00Z
```

### ZonedTime..read

```lidra
fn ZonedTime..read(text: Text, as: Text = "") -> ZonedTime fails NotATime
```

Gives the moment that a text stands for, in a fixed zone with the difference from UTC that the text holds. A text cannot say which place's rules apply, so the zone read is never a named one.

Fails: `NotATime(text, like)`.

```lidra
terminal.print((try ZonedTime.read("2027-01-05T09:30:00+01:00")).zone.name)
```

```text
+01:00
```

## Forms

Without `as`, `to_text` and `read` use ISO 8601. Any other form is given in words, to `to_text` and `read` alike, on `Date`, `TimeOfDay`, `LocalTime` and `ZonedTime`.

| Part | Stands for |
| --- | --- |
| `year`, `short_year` | `2027`, `27` |
| `month`, `padded_month`, `month_name`, `short_month` | `1`, `01`, `January`, `Jan` |
| `day`, `padded_day`, `nth_day` | `5`, `05`, `5th` |
| `weekday`, `short_weekday` | `Tuesday`, `Tue` |
| `hour`, `padded_hour` | `8`, `08`, on a 24-hour clock |
| `hour_12`, `am_pm` | `8`, `AM`, on a 12-hour clock |
| `minute`, `second`, `millisecond` | `05`, `00`, `123` |
| `week`, `week_year` | The number of the ISO week, and the year it counts for |
| `quarter`, `day_of_year` | `1` to `4`, `1` to `366` |
| `offset`, `zone` | `+01:00`, `Europe/Paris`. Only a `ZonedTime` has them |

The rules:

- Everything that is no letter stands for itself: spaces, `/`, `,`, `:`.
- Letters that are no part go in single quotes: `"day 'of' month_name"`.
- Two single quotes with nothing between keep two parts apart: `"year''padded_month''padded_day"`.
- The form is a fixed text, written in the call or in a `const` at the top of the file, so that the checker can test it.
- Names are English.

```lidra
const us = "month/day/year"
```

```lidra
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
```

```text
2027-01-05
January 5, 2027
1/5/2027
Tuesday, January 5th, 2027
Tue 05 Jan 27
20270105
5 of January
2027-W1, quarter 1, day 5
```

```lidra
const time = TimeOfDay(hour: 15, minute: 4, second: 5.123)
terminal.print(time.to_text(as: "hour_12:minute am_pm"))
terminal.print(time.to_text(as: "padded_hour:minute:second.millisecond"))
```

```text
3:04 PM
15:04:05.123
```

### Reading a form

Reading is more forgiving than writing (`TIME-051`):

- A number is taken with or without its first zeros: `5` as well as `05`.
- Names are taken in capitals or small letters.
- A `short_year` from 69 to 99 is in the 1900s, and one from 0 to 68 in the 2000s.
- What is given twice must agree. `Monday 5/1/2027` is not a date, because that day is a Tuesday.
- `zone` can be written but not read. A place's rules come from a clock.

```lidra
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
```

```text
2027-01-05T15:04:00
2027-01-05T08:30:00Z
5 January 2027, 9:30 (+01:00, +01:00)
07:05:00
2027-01-05
```

When the text does not fit, the error shows an example in the form that was wanted:

```lidra
match Date.read("Monday 5/1/2027", as: "weekday day/month/year") {
  date => terminal.print(date.to_text())
  NotADate as problem => terminal.print(problem.message)
}
```

```text
"Monday 5/1/2027" is not a date such as Tuesday 5/1/2027.
```

### What the checker refuses in a form

Because a form is a fixed text, `lidra check` finds a wrong one before the program runs (`TIME-052`, `TIME-053`). Each message below is for one line of `form.lid`:

| Written | Message |
| --- | --- |
| `due.to_text(as: "mnth_name day, year")` | `a form has no part called mnth_name. Letters that are no part go in single quotes`, with `try: month_name` |
| `due.to_text(as: "hour:minute")` on a `Date` | `a Date has no hour` |
| `due.to_text(as: settings.words.first() else "year")` | `a form is a fixed text, so that it can be checked. Write it here, or in a const at the top of a file` |
| `Date.read("January 5", as: "month_name day")` | `a Date cannot be read from this form, which has no year` |
| `Date.read("2027015", as: "year''month''day")` | `month is one or two digits and stands right before day, so nothing says where it ends. Use padded_month` |

:::why
Forms use whole words, not letters such as `dd/MM/yyyy`. In those, `mm` and `MM`, or `yyyy` and `YYYY`, mean different things, and mixing them up is a bug that shows in one week of the year. Letters must be quoted so that a misspelled part is refused, not printed as it is.
:::

## Errors

### NotADate

```lidra
export error NotADate(text: Text, like: Text) "\"{text}\" is not a date such as {like}."
```

Given by `read` on `Date`, `YearMonth`, `MonthDay` and `YearWeek`. `text` is what was given, and `like` an example of the form that was wanted.

```lidra
match Date.read("31/02/2027", as: "day/month/year") {
  date => terminal.print(date.to_text())
  NotADate(text, like) => terminal.print("{text} is not like {like}")
}
```

```text
31/02/2027 is not like 5/1/2027
```

### NotATime

```lidra
export error NotATime(text: Text, like: Text) "\"{text}\" is not a time such as {like}."
```

Given by `read` on `TimeOfDay`, `LocalTime`, `Time` and `ZonedTime`, with the same two fields.

### NoSuchZone

```lidra
export error NoSuchZone(name: Text) "There is no time zone called {name}. One is called Europe/Paris."
```

Given by [`clock.zone_of`](system.md#clockzone_of) when the system has no zone of that name.

```lidra
match clock.zone_of("Mars/Olympus") {
  zone => terminal.print(zone.name)
  NoSuchZone(name) => terminal.print("no zone {name}")
}
```

```text
no zone Mars/Olympus
```

### NoSuchDate, NoSuchTime, NoSuchMonth, NoSuchDay, NoSuchWeek

These are the rules of `Date`, `TimeOfDay`, `YearMonth`, `MonthDay` and `YearWeek`. Making one of those types from numbers that are not fixed can fail with its rule's name, as the example under [Date](#date) shows. A rule's words are its message: `There is no such day on the calendar.`

## Not in the library

:::planned
Not in Lidra 0.2.0: calendars other than the Gregorian one, names of months and days in languages other than English, and events that repeat, such as every second Tuesday. Today you compute repeating dates with `next`, `add_weeks` and `add_months`.
:::

## See also

- [Clock, random, environment and the rest](system.md): the `system.Clock` that gives the time now, zones, waiting and limits
- [JSON](json.md): how dates and times are written in JSON
- [Stand-ins for files, clock and network](../testing/stand-ins.md): `system.Clock.mock` in tests
- [Numbers](numbers.md): `Decimal`, which `Duration` and `Time` are made of
- [Types](../guide/types.md): named types and rules, which these types use
