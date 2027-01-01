---
prefix: TIME
---
# Time

Status: approved by the owner.

## Context and Design Philosophy

Most mistakes with time come from one type doing several jobs: a birthday stored
as a moment moves by a day when someone travels. Lidra has a type for each idea,
and the checker keeps them apart.

A function that is given only data must give the same answer every time. So the
time now, and the rules of a time zone, which governments change, come only from
a `system.Clock`.

## The types

| Type | Is | Written |
|---|---|---|
| `Date` | A day on the calendar | `Date(year: 2027, month: 1, day: 5)` |
| `TimeOfDay` | What a wall clock shows | `TimeOfDay(hour: 9, minute: 30)` |
| `LocalTime` | The two together, in no particular place | `LocalTime(date, time)` |
| `Time` | One moment, the same for everybody | From a clock, or read from text |
| `Duration` | A length of time | `5.seconds`, `90.minutes` |
| `Zone` | A place's rules for its clocks | From a clock, or `Zone.utc` |
| `ZonedTime` | A moment that remembers its zone | `clock.now().in_zone(paris)` |
| `Period` | Years, months and days together | `Period(years: 1, months: 2)` |
| `DateRange` | From one day to another, both included | `start.up_to(finish)` |
| `YearMonth` | A month of one year, as on a bank card | `YearMonth(year: 2027, month: 1)` |
| `MonthDay` | A day of every year, as a birthday | `MonthDay(month: 1, day: 5)` |
| `YearWeek` | A numbered week | `YearWeek(year: 2027, week: 1)` |

`Date(year: 2027, month: 2, day: 30)` with fixed numbers is an error while
building. With numbers that are not known then, the call fails with `NoSuchDate`.

All but `Zone`, `ZonedTime`, `Period` and `DateRange` compare with `<` and can be sorted. All
without a zone can be keys of a map.

## What can be done

| Code | Gives |
|---|---|
| `finish - start` on two `Time`s | `Duration` |
| `start + 90.minutes`, `start - 1.hours` | `Time` |
| `a + b`, `a - b`, `a * 3` on `Duration` | `Duration` |
| `duration.in_seconds()`, `in_minutes()`, `in_hours()` | `Decimal` |
| `duration.whole_seconds()` | `Int`, with the part of a second dropped |
| `due.days_since(today)` on `Date` | `Int` |
| `date.add_days(30)`, `date.add_months(1)`, `date.add_years(1)` | `Date` |
| `date.year`, `month`, `day`, `weekday` | `Int`; `weekday` is `Monday` to `Sunday` |
| `time.at(zone)` | `LocalTime`: what clocks there show |
| `local.at(zone)` | `Time` |

There is no `1.days` as a `Duration`. A day is 23 or 25 hours long when clocks
change, so days are added to a `Date`, and hours to a `Time`.

**The end of a month.** `add_months(1)` on 31 January gives the last day of
February, as calendars and other languages do.

**When clocks change.** One hour a year does not exist, and one comes twice. For a
missing hour `local.at(zone)` gives the moment as if the clock had not yet moved, so
2:30 becomes 3:30. For a repeated one it gives the first. Web browsers' newer
`Temporal` does the same by default [R1].

Leap seconds are ignored, as computers' own clocks do.

## Working with days

| To | Write |
|---|---|
| Move by weeks or quarters | `date.add_weeks(2)`, `date.add_quarters(1)` |
| Move by several at once | `due + Period(years: 1, months: 2)`, `due - Period(days: 3)`. Months move first, then days |
| Go to the start or end | `date.start_of(Month)`, `date.end_of(Quarter)`; also `Week` and `Year` |
| Find a weekday | `date.next(Friday)`, `date.previous(Monday)`, never the day itself |
| Skip weekends | `date.add_working_days(5, holidays: list)`, `date.is_weekend()` |
| Count whole years | `birthday.years_until(today)`, also `months_until`, `weeks_until` and `days_until` |
| Get the exact gap | `start.period_until(finish)`, for which `start` plus the gap is `finish` |
| Say it in words | `due.compared_to(today)` gives `in 3 days`, `tomorrow` or `2 weeks ago` |
| Work with a range | `range.contains(date)`, `range.overlaps(other)`, `range.days()`, `range.count` |
| Take a part | `date.year_month()`, `date.month_day()`, `date.year_week()`, `date.quarter`, `date.day_of_year` |
| Get days back | `month.first_day()`, `month.last_day()`, `birthday.in_year(2027)`, `week.day(Monday)` |

A week starts on Monday unless `week_starts: Sunday` is given to `start_of` or `end_of`. Weeks
are numbered as ISO 8601 does: week 1 is the one with the year's first Thursday, so
1 January can be in the last week of the year before.

A birthday on 29 February is on 28 February in a year without one, as `add_years` has it.

`compared_to` counts days up to 13, then weeks up to 2 months, months up to 2 years, and then years.

`time.rounded(to: 15.minutes)` gives the nearest quarter of an hour, a half going up.
`Time.from_unix(seconds)` and `time.unix_seconds()` change to and from the count that computers keep.

## The clock

| Code | Gives |
|---|---|
| `clock.now()` | `Time` |
| `clock.today()` | `Date`, where the person is |
| `clock.zone()` | The person's `Zone` |
| `clock.zone_of("Europe/Paris")` | A `Zone`, or `fail NoSuchZone` |
| `clock.wait(5.seconds)`, `clock.within(limit:, do:)` | As the [together design](../together/together-design.md) says |

The zone rules are the system's own, which its updates keep right: the files in
`zoneinfo` on Linux and macOS, and the system's ICU library on Windows [R2]. They are read once,
into the `Zone`. After that, `time.at(zone)` is a plain function of its values.

In a test, `system.Clock.mock(now: noon, zone: Zone.fixed(hours: 2))` starts where it is
told and moves only when every task waits. Without `now` it starts at noon UTC on 1 January 2000.

## As text

`to_text()` gives the form every other program reads, and `read` takes it back:

| Type | Text |
|---|---|
| `Date` | `2027-01-05` |
| `TimeOfDay` | `09:30:00` |
| `LocalTime` | `2027-01-05T09:30:00` |
| `Time` | `2027-01-05T08:30:00Z`. `read` also takes `+01:00` in place of `Z` |

| `YearMonth`, `MonthDay`, `YearWeek` | `2027-01`, `01-05`, `2027-W01` |

`ZonedTime` is written as `2027-01-05T09:30:00+01:00`, and `Period` in words, as `1 year, 2 months`.

`Date.read("5/1/2027")` fails with `NotADate`: whether that is May or January depends on
the reader. So any other form is given in words, to `to_text` and `read` alike:

```
const due = try Date.read("5/1/2027", as: "day/month/year")
const shown = due.to_text(as: "month_name day, year")
```

| Part | Stands for |
|---|---|
| `year`, `short_year` | 2027, 27 |
| `month`, `padded_month`, `month_name`, `short_month` | 1, 01, January, Jan |
| `day`, `padded_day`, `nth_day` | 5, 05, 5th |
| `weekday`, `short_weekday` | Tuesday, Tue |
| `hour`, `padded_hour`, or `hour_12` with `am_pm` | 8, 08, or 8 and AM |
| `minute`, `second`, `millisecond` | 05, 00, 123 |
| `week`, `week_year` | The number of the week, and the year it counts for |
| `quarter`, `day_of_year` | 1 to 4, 1 to 366 |
| `offset`, `zone` | +01:00, Europe/Paris. Only a `ZonedTime` has them |

- **Everything else stands for itself.** Letters that are no part go in single quotes:
  `"day month_name 'at' hour:minute"`. Two quotes with nothing between keep two parts apart:
  `"year''padded_month''padded_day"` gives `20270105`.
- **The form is a fixed text**, written in the call or in a `const` at the top of a file. So the
  checker finds a misspelled part, a part that the type does not have, and a form that cannot
  be read back, such as one without a year.
- **Reading takes `5` as well as `05`**, and names in capitals or small letters. A `short_year` from 69 to 99 is
  in the 1900s, as C has it. What is given twice must agree: `Monday 5/1/2027` is not a date.
- **`zone` is only written.** A place's rules come from a clock.
- **Names are English** until Lidra can write other languages.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Number of types | One for each idea | One date type, as in JavaScript | A day, a moment and a wall clock are different things, and mixing them is the common bug |
| Zone rules | The system's, read through a clock | Packed into every program | Rules change several times a year, and a program would go stale |
| | | Reached by any function | The same test could pass today and fail after an update |
| Days as a length of time | Not offered | 24 hours | Wrong twice a year, and nobody notices until then |
| Missing and repeated hours | A fixed answer | An error | Nearly no code would handle the error well, and the answer is the one people expect |
| Reading dates | The form is said, or is the one of ISO 8601 | Guess the order | A wrong guess looks right |
| Parts of a form | Whole words | `dd/MM/yyyy` | In that, `mm` and `MM`, or `yyyy` and `YYYY`, are different things, and mixing them up is a common bug that shows in one week of the year |
| Letters in a form | Quoted | Taken as they are | A misspelled part would be printed as it is |
| A range of days | Both ends included | Without the last | It is what people mean by a holiday from Monday to Friday |

## Open Questions & Future Decisions

### Deferred
1. Calendars other than the Gregorian one.
2. Names of months and days in other languages, with other formatting.
3. Events that repeat, such as every second Tuesday.

## References

- R1: https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Global_Objects/Temporal/ZonedDateTime/add
- R2: https://learn.microsoft.com/en-us/globalization/reference/icu
