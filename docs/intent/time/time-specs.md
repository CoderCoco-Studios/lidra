# Time specs

Design: [time-design.md](time-design.md). "Reject" means report a problem and not
run the program. All but the last two parts are in phase 4.

- [x] **TIME-001**: `Date(year:, month:, day:)` and `TimeOfDay(hour:, minute:, second:)` shall fail with `NoSuchDate` and `NoSuchTime` for a day or time that does not exist, and the checker shall reject one whose numbers are known while building.
- [x] **TIME-002**: `Date`, `TimeOfDay`, `LocalTime`, `Time` and `Duration` values shall compare with `<` and its kin, the earlier or shorter being less, and count as `Ordered`.
- [x] **TIME-003**: The checker shall accept `+` and `-` on two `Duration`s, `*` on a `Duration` and a number, `-` on two `Time`s giving a `Duration`, and `+` and `-` on a `Time` and a `Duration`, and reject any other sum with them.
- [x] **TIME-004**: Numbers shall have `milliseconds`, `seconds`, `minutes` and `hours`, each giving a `Duration`, and shall have no `days`.
- [x] **TIME-005**: `in_seconds`, `in_minutes` and `in_hours` shall give a `Decimal`, and `whole_seconds` an `Int` with the part of a second dropped.
- [x] **TIME-010**: `days_since` shall give the number of days from one `Date` to another, below 0 when the other is later.
- [x] **TIME-011**: `add_days`, `add_months` and `add_years` shall give a `Date`, taking the last day of a month that has no such day.
- [x] **TIME-012**: A `Date` shall have `weekday`, one of `Monday` to `Sunday`, and `month_name()`, and a `Weekday` shall have `name()`, both in English.
- [x] **TIME-020**: `time.at(zone)` shall give the `LocalTime` that clocks in that zone show at that moment.
- [x] **TIME-021**: `local.at(zone)` shall give the moment, moving a time that does not exist there forward by the hour that was skipped, and taking the first of two.
- [x] **TIME-022**: `Zone.utc` shall have no difference from UTC and `Zone.fixed(hours:, minutes:)` always the one given.
- [x] **TIME-030**: `clock.now()`, `clock.today()` and `clock.zone()` shall give the moment, the date where the person is, and their zone, by the system's settings and zone rules.
- [x] **TIME-031**: `clock.zone_of(name)` shall give the zone with that IANA name, and fail with `NoSuchZone` when the system has none.
- [x] **TIME-032**: `system.Clock.mock(now:, zone:)` shall start at the moment given, or noon UTC on 1 January 2000, in the zone given, or UTC, and its time shall move only when every task waits.
- [x] **TIME-040**: `to_text` on `Date`, `TimeOfDay`, `LocalTime` and `Time` shall give the ISO 8601 forms of the design, with a fraction of a second only when there is one.
- [x] **TIME-041**: `read` on each of those types shall give back the value `to_text` wrote, `Time.read` also taking a difference such as `+01:00`, and shall fail with `NotADate` or `NotATime` for any other text.
- [x] **TIME-042**: The values that `for any` tries for a `Date`, `TimeOfDay`, `LocalTime` or `Time` shall come from the whole calendar and clock, the simplest being 1970-01-01 and midnight.

## Other forms

- [x] **TIME-050**: `to_text(as:)` on a `Date`, `TimeOfDay`, `LocalTime` and `ZonedTime` shall write the form given, each part as the design's table says, what is in single quotes without them, and all else as it is.
- [x] **TIME-051**: `read(text, as:)` on those types shall give the value whose text in that form is the text given, also taking a number without its first zeros and names in any case, and shall fail with `NotADate` or `NotATime` for all else, showing an example in that form.
- [x] **TIME-052**: The checker shall reject a form that is not a fixed text, has no part, has a word that is no part, naming the nearest one, or has a part that the type does not have.
- [x] **TIME-053**: The checker shall reject a form given to `read` that lacks what the type needs, that has `zone`, or in which a number of no fixed length stands right before another.

## More types and math

- [x] **TIME-060**: `Period`'s inputs shall start at 0, and the checker shall accept `+` and `-` on a `Date` and a `Period`, moving by the months of both years and months, then by the days.
- [x] **TIME-061**: `period_until` shall give the `Period` in years, months and days that leads from one date to another, all of one sign.
- [x] **TIME-062**: `add_weeks`, `add_quarters`, `start_of`, `end_of`, `next`, `previous`, `is_weekend`, `quarter` and `day_of_year` on a `Date` shall do what the design says, with weeks from Monday unless `week_starts:` says otherwise.
- [x] **TIME-063**: `add_working_days(days, holidays:)` shall move by that many days, counting none that is on a weekend or in the list, and backwards below 0.
- [x] **TIME-064**: `years_until`, `months_until`, `weeks_until` and `days_until` shall give the whole ones between two dates, below 0 when the other is earlier.
- [x] **TIME-065**: `compared_to` shall say in English words how far a date is from another.
- [x] **TIME-066**: A `DateRange` shall hold both its ends, and none when the last is before the first, with `contains`, `overlaps`, `days` and `count`.
- [x] **TIME-067**: `YearMonth`, `MonthDay` and `YearWeek` shall refuse what no calendar has, compare with `<`, be made from a `Date` and give one back, and be written, read and kept as JSON in the design's forms.
- [x] **TIME-068**: `time.in_zone(zone)` shall give a `ZonedTime` with `time`, `zone` and `local()`, and `zone.name` the zone's name, or its difference from UTC when it has none.
- [x] **TIME-069**: `rounded(to:)` shall give the nearest moment that is a whole number of that length after the start of a UTC day, a half going up. `Time.from_unix` and `unix_seconds` shall change to and from the seconds since 1970 began in UTC.
