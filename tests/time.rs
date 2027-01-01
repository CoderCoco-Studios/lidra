//! Dates, times and clocks: docs/intent/time.

mod common;
use common::*;

/// Runs `main`, which has a terminal and a clock, with these variables set.
fn run(code: &str, set: &[(&str, &str)]) -> Ran {
    let folder = Folder::with("try.lid", format!("{TOP}{code}"));
    let mut command = folder.command();
    command.args(["run", "try.lid"]).envs(set.iter().copied());
    ran(&mut command)
}

// @spec TIME-001
#[test]
fn refuses_a_day_or_time_that_does_not_exist() {
    holds(
        "fn on(year: Int, month: Int, day: Int) -> Date fails NoSuchDate { try Date(year, month, day) }
fn at(hour: Int, minute: Int, second: Decimal) -> TimeOfDay fails NoSuchTime { try TimeOfDay(hour, minute, second) }
const birthday = Date(year: 2027, month: 1, day: 5)",
        &[
            "birthday.day == 5",
            "on(year: 2028, month: 2, day: 29) == Date(year: 2028, month: 2, day: 29)",
            "on(year: 2027, month: 2, day: 29) fails NoSuchDate",
            "on(year: 1900, month: 2, day: 29) fails NoSuchDate",
            "on(year: 2000, month: 2, day: 29).month == 2",
            "on(year: 2027, month: 4, day: 31) fails NoSuchDate",
            "on(year: 2027, month: 13, day: 1) fails NoSuchDate",
            "on(year: 2027, month: 1, day: 0) fails NoSuchDate",
            "on(year: 0, month: 1, day: 1) fails NoSuchDate",
            "TimeOfDay(hour: 9, minute: 30).second == 0",
            "at(hour: 24, minute: 0, second: 0) fails NoSuchTime",
            "at(hour: 0, minute: 60, second: 0) fails NoSuchTime",
            "at(hour: 0, minute: 0, second: 60) fails NoSuchTime",
            "at(hour: 23, minute: 59, second: 59.999).second == 59.999",
        ],
    );
    has(&problems("const n = Date(year: 2027, month: 2, day: 30)"), "3: this breaks rule NoSuchDate of Date: There is no such day on the calendar.");
    has(&problems("fn a() -> TimeOfDay { TimeOfDay(hour: 25, minute: 0) }"), "3: this breaks rule NoSuchTime of TimeOfDay: No clock shows that time.");
}

// @spec TIME-002
#[test]
fn puts_dates_and_times_in_order() {
    holds(
        "const early = Date(year: 2026, month: 12, day: 31)
const late = Date(year: 2027, month: 1, day: 5)
fn at(date: Date, hour: Int) -> LocalTime fails NoSuchTime { LocalTime(date, time: try TimeOfDay(hour, minute: 0)) }
fn before(a: Text, b: Text) -> Bool fails NotATime { (try Time.read(a)) < (try Time.read(b)) }
fn both() -> List<Bool> fails NoSuchTime { [(try at(date: early, hour: 23)) < (try at(date: late, hour: 1)), (try at(date: late, hour: 2)) < (try at(date: late, hour: 1))] }",
        &[
            "early < late",
            "not (late < early)",
            "late >= late",
            "[late, early].sorted() == [early, late]",
            "[late, early].largest() == Some(late)",
            "least(a: late, b: early) == early",
            "Set([early, late, early]).count == 2",
            "both() == [true, false]",
            "TimeOfDay(hour: 9, minute: 30) > TimeOfDay(hour: 9, minute: 5, second: 59.5)",
            "before(a: \"2027-01-05T08:30:00Z\", b: \"2027-01-05T09:00:00+00:00\")",
            "5.seconds < 1.minutes",
            "[2.hours, 5.seconds].sorted() == [5.seconds, 2.hours]",
        ],
    );
}

// @spec TIME-003, TIME-004, TIME-005
#[test]
fn works_with_lengths_of_time() {
    holds(
        "fn moment(text: Text) -> Time fails NotATime { try Time.read(text) }
fn apart(a: Text, b: Text) -> Duration fails NotATime { (try moment(b)) - (try moment(a)) }
fn later(a: Text, by: Duration) -> Text fails NotATime {\n  var at = try moment(a)\n  at += by\n  at = at - 1.seconds\n  at.to_text()\n}
const none: List<Duration> = []",
        &[
            "1.5.minutes == 90.seconds",
            "1.hours == 60.minutes",
            "250.milliseconds == 0.25.seconds",
            "5.seconds + 1.minutes == 65.seconds",
            "1.minutes - 90.seconds == Duration(-30)",
            "5.seconds * 3 == 15.seconds",
            "0.5 * 5.seconds == 2.5.seconds",
            "[1.seconds, 2.minutes].sum() == 121.seconds",
            "none.sum() == 0.seconds",
            "apart(a: \"2027-01-05T23:59:59Z\", b: \"2027-01-06T00:00:01Z\") == 2.seconds",
            "later(a: \"2027-01-05T23:59:59Z\", by: 90.minutes) == \"2027-01-06T01:29:58Z\"",
            "90.seconds.in_seconds() == 90",
            "90.seconds.in_minutes() == 1.5",
            "90.minutes.in_hours() == 1.5",
            "59.9.seconds.whole_seconds() == 59",
            "Duration(-1.5).whole_seconds() == -1",
        ],
    );
    for (code, what) in [
        ("5.seconds + 1", "+ cannot join a Duration and an Int"),
        ("5.seconds * 2.seconds", "* cannot join a Duration and a Duration"),
        ("5.seconds / 2", "/ cannot join a Duration and an Int"),
        ("a + a", "+ cannot join a Time and a Time"),
        ("5.seconds - a", "- cannot join a Duration and a Time"),
        ("Float(2) * 5.seconds", "* cannot join a Float and a Duration"),
        ("d + 1.hours", "+ cannot join a Date and a Duration"),
    ] {
        has(&problems(&format!("fn b(a: Time, d: Date) {{ const n = {code} }}")), &format!("3: {what}"));
    }
    let days = problems("fn a() -> Duration { 1.days }");
    has(&days, "3: an Int has no days");
    has(&days, "  try: add_days on a Date, since a day can have 23 or 25 hours");
}

// @spec TIME-010, TIME-011
#[test]
fn counts_days_and_months() {
    holds(
        "fn on(year: Int, month: Int, day: Int) -> Date fails NoSuchDate { try Date(year, month, day) }
fn far(n: Int) -> Bool fails NoSuchDate {\n  const from = Date(year: 1, month: 1, day: 1)\n  const end = from.add_days(n)\n  end.days_since(from) == n and (try on(year: end.year, month: end.month, day: end.day)) == end\n}",
        &[
            "Date(year: 2027, month: 3, day: 1).days_since(Date(year: 2027, month: 2, day: 1)) == 28",
            "Date(year: 2028, month: 1, day: 1).days_since(Date(year: 2029, month: 1, day: 1)) == -366",
            "Date(year: 2027, month: 12, day: 31).add_days(1) == Date(year: 2028, month: 1, day: 1)",
            "Date(year: 2028, month: 3, day: 1).add_days(-1) == Date(year: 2028, month: 2, day: 29)",
            "Date(year: 2027, month: 1, day: 31).add_months(1) == Date(year: 2027, month: 2, day: 28)",
            "Date(year: 2027, month: 1, day: 31).add_months(-2) == Date(year: 2026, month: 11, day: 30)",
            "Date(year: 2027, month: 11, day: 5).add_months(14) == Date(year: 2029, month: 1, day: 5)",
            "Date(year: 2028, month: 2, day: 29).add_years(1) == Date(year: 2029, month: 2, day: 28)",
            "[1, 58, 59, 365, 366, 1460, 1461, 36524, 146096, 146097, 700000, 3652058].map(fn(n) { try far(n) }).all(fn(right) { right })",
        ],
    );
    let ran = run("fn main(t: system.Terminal) {\n  t.print(\"{Date(year: 9999, month: 12, day: 31).add_days(1).year}\")\n}\n", &[]);
    assert!(ran.code == 101 && ran.err.contains("A Date is in a year from 1 to 9999."), "{}", ran.err);
}

// @spec TIME-012
#[test]
fn names_days_and_months() {
    holds(
        "const date = Date(year: 2027, month: 1, day: 5)",
        &[
            "date.weekday == Tuesday",
            "date.weekday.name() == \"Tuesday\"",
            "Date(year: 1, month: 1, day: 1).weekday == Monday",
            "Date(year: 2000, month: 2, day: 27).weekday == Sunday",
            "\"{date.day} {date.month_name()} {date.year}\" == \"5 January 2027\"",
            "Date(year: 2027, month: 12, day: 5).month_name() == \"December\"",
        ],
    );
}

// @spec TIME-002, VAL-002
#[test]
fn a_program_may_name_its_own_days() {
    holds("type Day = Monday | Friday\nfn next(day: Day) -> Day { match day { Monday => Friday\nFriday => Monday } }", &["next(Monday) == Friday"]);
}

const PLACES: &str = "fn shown(clock: system.Clock, name: Text, moment: Text) -> Text fails NoSuchZone, NotATime {
  const zone = try clock.zone_of(name)
  (try Time.read(moment)).at(zone).to_text()
}
fn meant(clock: system.Clock, name: Text, local: Text) -> Text fails NoSuchZone, NotATime {
  const zone = try clock.zone_of(name)
  (try LocalTime.read(local)).at(zone).to_text()
}";

// @spec TIME-020, TIME-031
#[test]
fn shows_a_moment_as_clocks_in_a_place_do() {
    // The rules of these places, from the IANA time zone database.
    let mut lines = String::new();
    let cases = [
        ("Europe/Paris", "2027-01-05T08:30:00Z", "2027-01-05T09:30:00"),
        ("Europe/Paris", "2027-07-05T08:30:00Z", "2027-07-05T10:30:00"),
        ("Europe/Paris", "2027-03-28T00:59:59Z", "2027-03-28T01:59:59"),
        ("Europe/Paris", "2027-03-28T01:00:00Z", "2027-03-28T03:00:00"),
        ("America/New_York", "2027-01-01T02:00:00Z", "2026-12-31T21:00:00"),
        ("America/New_York", "2150-07-05T12:00:00Z", "2150-07-05T08:00:00"),
        ("America/New_York", "1950-07-05T12:00:00Z", "1950-07-05T08:00:00"),
        ("Asia/Kathmandu", "2027-01-05T08:30:00Z", "2027-01-05T14:15:00"),
        ("Australia/Sydney", "2027-01-05T08:30:00.25Z", "2027-01-05T19:30:00.25"),
        ("Australia/Sydney", "2027-07-05T08:30:00Z", "2027-07-05T18:30:00"),
        ("Asia/Kolkata", "1965-01-05T00:00:00Z", "1965-01-05T05:30:00"),
        ("UTC", "2027-01-05T08:30:00Z", "2027-01-05T08:30:00"),
    ];
    let mut wanted = String::new();
    for (place, moment, local) in cases {
        lines += &format!("  t.print(try shown(clock, name: \"{place}\", moment: \"{moment}\"))\n");
        wanted += &format!("{local}\n");
    }
    let ran = run(&format!("{PLACES}\nfn run(t: system.Terminal, clock: system.Clock) fails NoSuchZone, NotATime {{\n{lines}}}\n\nfn main(t: system.Terminal, clock: system.Clock) exits 1 {{\n  match run(t, clock) {{\n    NoSuchZone | NotATime as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"), &[]);
    assert_eq!((ran.err.as_str(), ran.out), ("", wanted));
    holds(
        PLACES,
        &[
            "shown(clock: system.Clock.mock(), name: \"Mars/Base\", moment: \"2027-01-05T08:30:00Z\") fails NoSuchZone(\"Mars/Base\")",
            "shown(clock: system.Clock.mock(), name: \"../../../etc/passwd\", moment: \"2027-01-05T08:30:00Z\") fails NoSuchZone(\"../../../etc/passwd\")",
            "shown(clock: system.Clock.mock(), name: \"\", moment: \"2027-01-05T08:30:00Z\") fails NoSuchZone(\"\")",
            "shown(clock: system.Clock.mock(), name: \"Europe\", moment: \"2027-01-05T08:30:00Z\") fails NoSuchZone(\"Europe\")",
        ],
    );
}

// @spec TIME-021
#[test]
fn finds_the_moment_that_clocks_in_a_place_show() {
    holds(
        PLACES,
        &[
            "meant(clock: system.Clock.mock(), name: \"Europe/Paris\", local: \"2027-01-05T09:30:00\") == \"2027-01-05T08:30:00Z\"",
            // 2:30 did not exist: the clock went from 2:00 to 3:00.
            "meant(clock: system.Clock.mock(), name: \"Europe/Paris\", local: \"2027-03-28T02:30:00\") == \"2027-03-28T01:30:00Z\"",
            "meant(clock: system.Clock.mock(), name: \"Europe/Paris\", local: \"2027-03-28T03:00:00\") == \"2027-03-28T01:00:00Z\"",
            // 2:30 came twice: the clock went from 3:00 back to 2:00.
            "meant(clock: system.Clock.mock(), name: \"Europe/Paris\", local: \"2027-10-31T02:30:00\") == \"2027-10-31T00:30:00Z\"",
            "meant(clock: system.Clock.mock(), name: \"Europe/Paris\", local: \"2027-10-31T03:00:00\") == \"2027-10-31T02:00:00Z\"",
            "meant(clock: system.Clock.mock(), name: \"America/New_York\", local: \"2027-11-07T01:30:00.5\") == \"2027-11-07T05:30:00.5Z\"",
            // Samoa left out a whole day.
            "meant(clock: system.Clock.mock(), name: \"Pacific/Apia\", local: \"2011-12-30T12:00:00\") == \"2011-12-30T22:00:00Z\"",
        ],
    );
}

// @spec TIME-022
#[test]
fn has_zones_with_no_changes() {
    holds(
        "fn seen(zone: Zone) -> Text fails NotATime { (try Time.read(\"2027-01-05T08:30:00Z\")).at(zone).to_text() }",
        &[
            "seen(Zone.utc) == \"2027-01-05T08:30:00\"",
            "seen(Zone.fixed(hours: 2)) == \"2027-01-05T10:30:00\"",
            "seen(Zone.fixed(hours: -3, minutes: 30)) == \"2027-01-05T05:00:00\"",
            "seen(Zone.fixed(hours: 5, minutes: 45)) == \"2027-01-05T14:15:00\"",
            "seen(Zone.fixed(hours: 0, minutes: -30)) == \"2027-01-05T08:00:00\"",
        ],
    );
}

// @spec TIME-030
#[test]
fn reads_the_systems_clock() {
    let code = "fn main(t: system.Terminal, clock: system.Clock) {\n  const now = clock.now()\n  t.print(now.to_text())\n  t.print(if now.at(clock.zone()).date == clock.today() { \"true\" } else { \"false\" })\n  t.print(now.at(clock.zone()).to_text())\n}\n";
    let ran = run(code, &[("TZ", "Asia/Tokyo")]);
    assert_eq!(ran.err, "");
    let lines: Vec<&str> = ran.out.lines().collect();
    let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    let day = seconds / 86400;
    assert_eq!(lines[1], "true");
    // Tokyo is always 9 hours ahead.
    let hour = |text: &str| text.split('T').nth(1).unwrap()[..2].parse::<u64>().unwrap();
    assert_eq!((hour(lines[0]) + 9) % 24, hour(lines[2]));
    assert!(day > 20000 && lines[0].ends_with('Z') && lines[0].starts_with("20"), "{}", lines[0]);
    // A rule in place of a name, as POSIX allows.
    let ran = run(code, &[("TZ", "XXX-2")]);
    let lines: Vec<&str> = ran.out.lines().collect();
    assert_eq!((hour(lines[0]) + 2) % 24, hour(lines[2]));
}

// @spec TIME-032
#[test]
fn a_mock_clock_moves_only_when_every_task_waits() {
    passes(
        "fn moment(text: Text) -> Time fails NotATime { try Time.read(text) }
test {
  const clock = system.Clock.mock()
  const before = [clock.now().to_text(), clock.today().to_text()]
  clock.wait(90.minutes)
  before.add(clock.now().to_text()) == [\"2000-01-01T12:00:00Z\", \"2000-01-01\", \"2000-01-01T13:30:00Z\"]
}
test {
  const evening = moment(\"2027-01-05T23:00:00Z\")
  const clock = system.Clock.mock(now: evening, zone: Zone.fixed(hours: 2))
  const before = clock.now() - evening
  const today = clock.today()
  clock.wait(250.milliseconds)
  [before, clock.now() - evening] == [0.seconds, 250.milliseconds] and today == Date(year: 2027, month: 1, day: 6)
}
",
    );
}

// @spec TIME-040, TIME-041
#[test]
fn writes_and_reads_dates_and_times() {
    holds(
        "fn date(text: Text) -> Text fails NotADate { (try Date.read(text)).to_text() }
fn time(text: Text) -> Text fails NotATime { (try TimeOfDay.read(text)).to_text() }
fn local(text: Text) -> Text fails NotATime { (try LocalTime.read(text)).to_text() }
fn moment(text: Text) -> Text fails NotATime { (try Time.read(text)).to_text() }",
        &[
            "Date(year: 2027, month: 1, day: 5).to_text() == \"2027-01-05\"",
            "Date(year: 27, month: 1, day: 5).to_text() == \"0027-01-05\"",
            "TimeOfDay(hour: 9, minute: 30).to_text() == \"09:30:00\"",
            "TimeOfDay(hour: 9, minute: 30, second: 5.25).to_text() == \"09:30:05.25\"",
            "date(\"2027-01-05\") == \"2027-01-05\"",
            "date(\"5/1/2027\") fails NotADate(text: \"5/1/2027\", like: \"2027-01-05\")",
            "date(\"2027-1-5\") fails NotADate(text: \"2027-1-5\", like: \"2027-01-05\")",
            "date(\"2027-02-30\") fails NotADate(text: \"2027-02-30\", like: \"2027-01-05\")",
            "date(\"2027-01-05 \") fails NotADate(text: \"2027-01-05 \", like: \"2027-01-05\")",
            "date(\"+027-01-05\") fails NotADate(text: \"+027-01-05\", like: \"2027-01-05\")",
            "time(\"09:30:00\") == \"09:30:00\"",
            "time(\"23:59:59.999\") == \"23:59:59.999\"",
            "time(\"24:00:00\") fails NotATime(text: \"24:00:00\", like: \"09:30:00\")",
            "time(\"9:30\") fails NotATime(text: \"9:30\", like: \"09:30:00\")",
            "time(\"09:30:0.5\") fails NotATime(text: \"09:30:0.5\", like: \"09:30:00\")",
            "time(\"09:30:00.\") fails NotATime(text: \"09:30:00.\", like: \"09:30:00\")",
            "local(\"2027-01-05T09:30:00\") == \"2027-01-05T09:30:00\"",
            "local(\"2027-01-05\") fails NotATime(text: \"2027-01-05\", like: \"2027-01-05T09:30:00\")",
            "moment(\"2027-01-05T08:30:00Z\") == \"2027-01-05T08:30:00Z\"",
            "moment(\"2027-01-05T08:30:00.125+01:00\") == \"2027-01-05T07:30:00.125Z\"",
            "moment(\"2027-01-01T00:30:00-03:30\") == \"2027-01-01T04:00:00Z\"",
            "moment(\"1969-12-31T23:59:59.5Z\") == \"1969-12-31T23:59:59.5Z\"",
            "moment(\"2027-01-05T08:30:00\") fails NotATime(text: \"2027-01-05T08:30:00\", like: \"2027-01-05T09:30:00Z\")",
            "moment(\"2027-01-05T08:30:00+1:00\") fails NotATime(text: \"2027-01-05T08:30:00+1:00\", like: \"2027-01-05T09:30:00Z\")",
            "moment(\"2027-01-05T08:30:00+25:00\") fails NotATime(text: \"2027-01-05T08:30:00+25:00\", like: \"2027-01-05T09:30:00Z\")",
        ],
    );
}

// @spec TIME-041, TIME-042
#[test]
fn tries_any_date_and_time() {
    holds("test for any a: Date { (try Date.read(a.to_text())) == a }\ntest for any a: Time { (try Time.read(a.to_text())) == a }\ntest for any a: LocalTime { (try LocalTime.read(a.to_text())) == a and a.at(Zone.utc).at(Zone.utc) == a }", &["Date(year: 1, month: 1, day: 1).to_text() == \"0001-01-01\""]);
}

/// What `lidra check` says of a `Date`'s form.
fn form(call: &str) -> String {
    problems(&format!("fn a(d: Date, t: TimeOfDay, l: LocalTime) -> Text fails NotADate, NotATime {{\n  {call}\n}}\n"))
}

// @spec TIME-050
#[test]
fn writes_the_form_that_is_asked_for() {
    holds(
        "const d = Date(year: 2027, month: 1, day: 5)
const t = TimeOfDay(hour: 15, minute: 4, second: 6.0789)
const l = LocalTime(date: d, time: t)
const top = \"day/month/year\"
fn nth(day: Int) -> Text { d.add_days(day - 5).to_text(as: \"nth_day\") }
fn at_hour(hour: Int) -> Text fails NoSuchTime { (try TimeOfDay(hour, minute: 0)).to_text(as: \"hour_12 am_pm\") }",
        &[
            "d.to_text(as: \"month_name day, year\") == \"January 5, 2027\"",
            "d.to_text(as: top) == \"5/1/2027\"",
            "d.to_text(as: \"short_year padded_month padded_day short_month\") == \"27 01 05 Jan\"",
            "d.to_text(as: \"year''padded_month''padded_day\") == \"20270105\"",
            "d.to_text(as: \"weekday, 'the' nth_day\") == \"Tuesday, the 5th\"",
            "d.to_text(as: \"short_weekday quarter day_of_year week week_year\") == \"Tue 1 5 1 2027\"",
            "Date(year: 2027, month: 1, day: 1).to_text(as: \"week week_year\") == \"53 2026\"",
            "Date(year: 2024, month: 12, day: 31).to_text(as: \"week week_year day_of_year quarter\") == \"1 2025 366 4\"",
            "[nth(1), nth(2), nth(3), nth(4), nth(11), nth(12), nth(13), nth(21), nth(22), nth(23), nth(30)].join(\" \") == \"1st 2nd 3rd 4th 11th 12th 13th 21st 22nd 23rd 30th\"",
            "t.to_text(as: \"hour_12:minute am_pm\") == \"3:04 PM\"",
            "t.to_text(as: \"padded_hour:minute:second.millisecond\") == \"15:04:06.078\"",
            "[try at_hour(0), at_hour(1), at_hour(12), at_hour(23)].join(\",\") == \"12 AM,1 AM,12 PM,11 PM\"",
            "l.to_text(as: \"day/month 'at' hour:minute\") == \"5/1 at 15:04\"",
            "Date(year: 45, month: 1, day: 5).to_text(as: \"year\") == \"0045\"",
            "d.to_text(as: \"day é year\") == \"5 é 2027\"",
        ],
    );
}

// @spec TIME-051
#[test]
fn reads_the_form_that_is_asked_for() {
    holds(
        "fn slashed(text: Text) -> Text fails NotADate { (try Date.read(text, as: \"day/month/year\")).to_text() }
fn joined(text: Text) -> Text fails NotADate { (try Date.read(text, as: \"year''padded_month''padded_day\")).to_text() }
fn named(text: Text) -> Text fails NotADate { (try Date.read(text, as: \"weekday, month_name nth_day, year\")).to_text() }
fn short(text: Text) -> Text fails NotADate { (try Date.read(text, as: \"day short_month short_year\")).to_text() }
fn week(text: Text) -> Text fails NotADate { (try Date.read(text, as: \"week_year 'W'week short_weekday\")).to_text() }
fn of_year(text: Text) -> Text fails NotADate { (try Date.read(text, as: \"year.day_of_year\")).to_text() }
fn clock(text: Text) -> Text fails NotATime { (try TimeOfDay.read(text, as: \"hour_12:minute am_pm\")).to_text() }
fn exact(text: Text) -> Text fails NotATime { (try TimeOfDay.read(text, as: \"hour:minute:second.millisecond\")).to_text() }
fn both(text: Text) -> Text fails NotATime { (try LocalTime.read(text, as: \"day/month/year hour\")).to_text() }
fn moment(text: Text) -> Text fails NotATime { (try ZonedTime.read(text, as: \"year-month-day hour:minute offset\")).time.to_text() }",
        &[
            "slashed(\"5/1/2027\") == \"2027-01-05\"",
            "slashed(\"05/01/2027\") == \"2027-01-05\"",
            "slashed(\"30/2/2027\") fails NotADate",
            "slashed(\"5/1/27\") fails NotADate",
            "slashed(\"5-1-2027\") fails NotADate",
            "slashed(\"5/1/2027 \") fails NotADate",
            "slashed(\"005/1/2027\") fails NotADate",
            "slashed(\"/1/2027\") fails NotADate(text: \"/1/2027\", like: \"5/1/2027\")",
            "slashed(\"5/1\") fails NotADate",
            "joined(\"20270105\") == \"2027-01-05\"",
            "named(\"Tuesday, January 5th, 2027\") == \"2027-01-05\"",
            "named(\"TUESDAY, january 5TH, 2027\") == \"2027-01-05\"",
            "named(\"Monday, January 5th, 2027\") fails NotADate",
            "named(\"Tuesday, January 5st, 2027\") fails NotADate",
            "short(\"5 Jan 27\") == \"2027-01-05\"",
            "short(\"5 Jan 69\") == \"1969-01-05\"",
            "week(\"2026 W53 Fri\") == \"2027-01-01\"",
            "week(\"2027 W53 Fri\") fails NotADate",
            "of_year(\"2024.366\") == \"2024-12-31\"",
            "of_year(\"2027.366\") fails NotADate",
            "clock(\"3:04 pm\") == \"15:04:00\"",
            "clock(\"12:04 AM\") == \"00:04:00\"",
            "clock(\"13:04 PM\") fails NotATime",
            "exact(\"15:04:06.078\") == \"15:04:06.078\"",
            "both(\"5/1/2027 9\") == \"2027-01-05T09:00:00\"",
            "both(\"5/1/2027 24\") fails NotATime",
            "moment(\"2027-1-5 9:30 +01:00\") == \"2027-01-05T08:30:00Z\"",
            "moment(\"2027-1-5 9:30 Z\") == \"2027-01-05T09:30:00Z\"",
        ],
    );
    let ran = run("fn run(t: system.Terminal) fails NotADate { t.print((try Date.read(\"1\", as: \"nth_day month_name year\")).to_text()) }

fn main(t: system.Terminal) exits 1 {
  match run(t) {
    NotADate as problem => system.exit(1, saying: problem.message)
  }
}\n", &[]);
    assert_eq!(ran.err, "\"1\" is not a date such as 5th January 2027.\n");
}

// @spec TIME-052, TIME-053
#[test]
fn checks_a_form_before_the_program_runs() {
    has(&form("d.to_text(as: \"day/mnth/year\")"), "4: a form has no part called mnth. Letters that are no part go in single quotes");
    has(&form("d.to_text(as: \"day/mnth/year\")"), "  try: month");
    has(&form("d.to_text(as: \"YYYY-MM-DD\")"), "4: a form has no part called YYYY. Its parts are words, as in \"year-padded_month-padded_day\"");
    has(&form("d.to_text(as: \"//\")"), "4: this form has no part, such as year");
    has(&form("d.to_text(as: \"day 'at\")"), "4: this form opens a ' and never closes it");
    has(&form("d.to_text(as: \"hour\")"), "4: a Date has no hour");
    has(&form("t.to_text(as: \"day\")"), "4: a TimeOfDay has no day");
    has(&form("l.to_text(as: \"hour offset\")"), "4: a LocalTime has no offset. A ZonedTime has, which time.in_zone(zone) gives");
    has(&form("const f = \"day\"\n  d.to_text(as: \"{f}\")"), "5: a form is a fixed text, so that it can be checked. Write it here, or in a const at the top of a file");
    has(&form("(try Date.read(\"\", as: \"day/month\")).to_text()"), "4: a Date cannot be read from this form, which has no year");
    has(&form("(try Date.read(\"\", as: \"year\")).to_text()"), "4: a Date cannot be read from this form, which has no month");
    has(&form("(try TimeOfDay.read(\"\", as: \"hour_12\")).to_text()"), "4: a TimeOfDay cannot be read from this form, which has no am_pm");
    has(&form("(try LocalTime.read(\"\", as: \"day/month/year\")).to_text()"), "4: a LocalTime cannot be read from this form, which has no hour");
    has(&form("(try Date.read(\"\", as: \"year''month''day\")).to_text()"), "4: month is one or two digits and stands right before day, so nothing says where it ends. Use padded_month");
}

// @spec TIME-060, TIME-061, TIME-062, TIME-063, TIME-064, TIME-065
#[test]
fn does_more_math_with_days() {
    holds(
        "fn on(year: Int, month: Int, day: Int) -> Date fails NoSuchDate { try Date(year, month, day) }
const d = Date(year: 2027, month: 1, day: 5)
const last = Date(year: 2027, month: 1, day: 31)
const leap = Date(year: 2004, month: 2, day: 29)
fn told(days: Int) -> Text { d.add_days(days).compared_to(d) }",
        &[
            "d + Period(years: 1, months: 2) == Date(year: 2028, month: 3, day: 5)",
            "last + Period(months: 1, days: 1) == Date(year: 2027, month: 3, day: 1)",
            "d - Period(days: 5) == Date(year: 2026, month: 12, day: 31)",
            "Period(years: 1).days == 0",
            "Period(years: 1, months: 2, days: 1).to_text() == \"1 year, 2 months, 1 day\"",
            "Period(days: 0).to_text() == \"0 days\"",
            "leap.period_until(d) == Period(years: 22, months: 10, days: 7)",
            "d.period_until(leap) == Period(years: -22, months: -10, days: -5)",
            "for any a: Date, b: Date { a + a.period_until(b) == b }",
            "d.add_weeks(-1) == Date(year: 2026, month: 12, day: 29)",
            "d.add_quarters(2) == Date(year: 2027, month: 7, day: 5)",
            "d.start_of(Week) == Date(year: 2027, month: 1, day: 4)",
            "d.start_of(Week, week_starts: Sunday) == Date(year: 2027, month: 1, day: 3)",
            "d.end_of(Week, week_starts: Sunday) == Date(year: 2027, month: 1, day: 9)",
            "d.end_of(Week) == Date(year: 2027, month: 1, day: 10)",
            "leap.start_of(Month) == Date(year: 2004, month: 2, day: 1)",
            "leap.start_of(Quarter) == Date(year: 2004, month: 1, day: 1)",
            "leap.end_of(Quarter) == Date(year: 2004, month: 3, day: 31)",
            "leap.end_of(Month) == leap",
            "leap.start_of(Year) == Date(year: 2004, month: 1, day: 1)",
            "leap.end_of(Year) == Date(year: 2004, month: 12, day: 31)",
            "d.next(Friday) == Date(year: 2027, month: 1, day: 8)",
            "d.next(Tuesday) == Date(year: 2027, month: 1, day: 12)",
            "d.previous(Monday) == Date(year: 2027, month: 1, day: 4)",
            "d.previous(Tuesday) == Date(year: 2026, month: 12, day: 29)",
            "not d.is_weekend() and d.next(Saturday).is_weekend() and d.next(Sunday).is_weekend()",
            "d.add_working_days(5) == Date(year: 2027, month: 1, day: 12)",
            "d.add_working_days(5, holidays: [Date(year: 2027, month: 1, day: 6), Date(year: 2027, month: 1, day: 9)]) == Date(year: 2027, month: 1, day: 13)",
            "d.add_working_days(-2) == Date(year: 2027, month: 1, day: 1)",
            "d.next(Saturday).add_working_days(0) == d.next(Saturday)",
            "leap.quarter == 1 and leap.day_of_year == 60",
            "leap.years_until(Date(year: 2027, month: 2, day: 27)) == 22",
            "leap.years_until(Date(year: 2027, month: 2, day: 28)) == 23",
            "d.years_until(leap) == -22",
            "last.months_until(Date(year: 2027, month: 2, day: 28)) == 1",
            "d.weeks_until(last) == 3",
            "last.days_until(d) == -26",
            "[told(0), told(1), told(-1), told(3), told(-13)].join(\",\") == \"today,tomorrow,yesterday,in 3 days,13 days ago\"",
            "[told(14), told(-58), told(59), told(800), told(-730)].join(\",\") == \"in 2 weeks,8 weeks ago,in 2 months,in 2 years,2 years ago\"",
        ],
    );
    has(&problems("fn a(d: Date) -> Date { d * Period(days: 1) }"), "3: * cannot join a Date and a Period");
}

// @spec TIME-066, TIME-067
#[test]
fn has_ranges_months_birthdays_and_weeks() {
    holds(
        "const d = Date(year: 2027, month: 1, day: 5)
const r = d.up_to(d.add_days(3))
type Card { ends_on: YearMonth, born: MonthDay, week: YearWeek }
const card = Card(ends_on: YearMonth(year: 2027, month: 1), born: MonthDay(month: 2, day: 29), week: YearWeek(year: 2026, week: 53))
fn a_month(text: Text) -> YearMonth fails NotADate { try YearMonth.read(text) }
fn a_day(text: Text) -> MonthDay fails NotADate { try MonthDay.read(text) }
fn a_week(text: Text) -> YearWeek fails NotADate { try YearWeek.read(text) }
fn back(text: Text) -> Card fails BadJson { try Json.read(text) }
fn numbered(year: Int, week: Int) -> YearWeek fails NoSuchWeek { try YearWeek(year, week) }",
        &[
            "r.count == 4 and r.days().count == 4 and r.days()[3] == Some(d.add_days(3))",
            "r.contains(d) and r.contains(d.add_days(3)) and not r.contains(d.add_days(4))",
            "r.overlaps(d.add_days(3).up_to(d.add_days(9))) and not r.overlaps(d.add_days(4).up_to(d.add_days(9)))",
            "d.up_to(d.add_days(-1)).count == 0 and not r.overlaps(d.add_days(2).up_to(d.add_days(1)))",
            "d.year_month() == YearMonth(year: 2027, month: 1)",
            "YearMonth(year: 2024, month: 2).last_day() == Date(year: 2024, month: 2, day: 29)",
            "YearMonth(year: 2024, month: 12).add_months(1).first_day() == Date(year: 2025, month: 1, day: 1)",
            "YearMonth(year: 2024, month: 12) < YearMonth(year: 2025, month: 1)",
            "d.month_day() == MonthDay(month: 1, day: 5)",
            "MonthDay(month: 2, day: 29).in_year(2027) == Date(year: 2027, month: 2, day: 28)",
            "Date(year: 2027, month: 1, day: 1).year_week() == YearWeek(year: 2026, week: 53)",
            "YearWeek(year: 2027, week: 1).day(Monday) == Date(year: 2027, month: 1, day: 4)",
            "numbered(year: 2027, week: 53) fails NoSuchWeek",
            "a_month(\"2027-01\") == YearMonth(year: 2027, month: 1)",
            "a_month(\"2027-13\") fails NotADate",
            "a_day(\"02-29\") == MonthDay(month: 2, day: 29)",
            "a_day(\"02-30\") fails NotADate",
            "a_week(\"2027-W01\") == YearWeek(year: 2027, week: 1)",
            "a_week(\"2027-01\") fails NotADate",
            "for any day: Date { day.year_week().day(day.weekday) == day }",
            "Json.write(card) == \"\\{\\\"ends_on\\\":\\\"2027-01\\\",\\\"born\\\":\\\"02-29\\\",\\\"week\\\":\\\"2026-W53\\\"\\}\"",
            "back(Json.write(card)) == card",
        ],
    );
    has(&problems("const a = MonthDay(month: 2, day: 30)"), "3: this breaks rule NoSuchDay of MonthDay: No year has that day.");
}

// @spec TIME-068, TIME-069
#[test]
fn a_moment_can_remember_its_zone() {
    holds(
        "fn at(text: Text) -> ZonedTime fails NotATime { (try Time.read(text)).in_zone(Zone.fixed(hours: 5, minutes: 30)) }
fn near(text: Text, by: Duration) -> Text fails NotATime { (try Time.read(text)).rounded(to: by).to_text() }",
        &[
            "at(\"2027-01-05T20:00:00Z\").to_text() == \"2027-01-06T01:30:00+05:30\"",
            "at(\"2027-01-05T20:00:00Z\").local().date.day == 6",
            "at(\"2027-01-05T20:00:00Z\").time.to_text() == \"2027-01-05T20:00:00Z\"",
            "at(\"2027-01-05T20:00:00Z\").to_text(as: \"day hour:minute offset zone\") == \"6 1:30 +05:30 +05:30\"",
            "Zone.utc.name == \"UTC\"",
            "near(text: \"2027-01-05T08:37:30Z\", by: 15.minutes) == \"2027-01-05T08:45:00Z\"",
            "near(text: \"2027-01-05T08:37:29Z\", by: 15.minutes) == \"2027-01-05T08:30:00Z\"",
            "near(text: \"1969-12-31T23:59:59.4Z\", by: 1.seconds) == \"1969-12-31T23:59:59Z\"",
            "Time.from_unix(1799136000).to_text() == \"2027-01-05T08:00:00Z\"",
            "Time.from_unix(-0.5).unix_seconds() == -1",
        ],
    );
    let ran = run(
        "fn run(t: system.Terminal, clock: system.Clock) fails NoSuchZone {\n  const paris = try clock.zone_of(\"Europe/Paris\")\n  t.print(\"{paris.name} {clock.zone().name}\")\n  const at = Time(1799136000).in_zone(paris)\n  t.print(at.to_text(as: \"hour:minute zone\"))\n  t.print(at.to_text())\n}\n\nfn main(t: system.Terminal, clock: system.Clock) exits 1 {\n  match run(t, clock) {\n    NoSuchZone as problem => system.exit(1, saying: problem.message)\n  }\n}\n",
        &[("TZ", "America/New_York")],
    );
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("Europe/Paris America/New_York\n9:00 Europe/Paris\n2027-01-05T09:00:00+01:00\n", ""));
}
