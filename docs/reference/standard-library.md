# Standard library

Everything on this tab works today. These are the parts you reach for most. `lidra guide List` prints everything a type can do, and works for any type here.

- [Text](#text)
- [Numbers](#numbers)
- [Lists](#lists)
- [Sorting by several fields](#sorting-by-several-fields)
- [Maps and sets](#maps-and-sets)
- [Time and dates](#time-and-dates)
  - [Date math](#date-math)
  - [Other date formats](#other-date-formats)
  - [More date types and math](#more-date-types-and-math)
- [JSON](#json)
- [Files](#files)
  - [Open a file to read, add or change](#open-a-file-to-read-add-or-change)
  - [Work with single bytes](#work-with-single-bytes)
- [Network](#network)
- [The rest](#the-rest)

## Text

| Write | Gives |
| --- | --- |
| `"a,b".split(",")` | `["a", "b"]` |
| `"  tea ".trimmed()` | `"tea"` |
| `"key=value".after("=")` | `Some("value")`. `before` takes the other side |
| `"7".padded(to: 3, with: "0")` | `"007"` |
| `text.replace(each: "a", with: "b")` | Every a becomes b |
| `text.words()`, `text.lines()`, `text.characters` | A list of each |
| `text.contains("x")`, `starts_with`, `ends_with`, `is_empty` | True or false |
| `text.uppercase()`, `text.lowercase()` | The other size of letters |

`words()` drops punctuation, so `-5` becomes `5`. Use `split(" ")` to keep it.

## Numbers

| Write | Gives |
| --- | --- |
| `Int("42")`, `Decimal("2.50")` | A number, or the error `NotANumber` |
| `1234.5.to_text(places: 2, grouped: true)` | `"1,234.50"` |
| `255.to_text(base: 16)` | `"ff"` |
| `n.round(2)`, `n.floor()`, `n.ceiling()` | Rounded. A half goes to the even digit |
| `n.within(low: 0, high: 5)` | Kept between 0 and 5 |
| `n.size()` | Without its minus sign |
| `least(...)`, `most(...)` | The smaller or larger of two |
| `a.plus(b)`, `minus`, `times` | The error `TooBig`, where `+` would stop the program |

## Lists

| To | Write |
| --- | --- |
| Look at one | `list[0]`, `first()`, `last()`, `find(...)`. All give an `Option` |
| Change every item | `map(fn(n) { n * 2 })` |
| Keep some | `filter(fn(n) { n > 1 })` |
| Ask | `any(...)`, `all(...)`, `contains(x)`, `is_empty()`, `count` |
| Order | `sorted()`, `sorted_by(...)`, `reversed()` |
| Add and take away | `add(x)`, `insert(at: 0, item: x)`, `remove(0)`, `joined(other)` |
| Cut | `take(3)`, `drop(3)`, `pieces(10)` |
| Group | `grouped_by(...)`, `without_repeats()`, `paired(other)`, `flat()` |
| Boil down | `sum()`, `largest()`, `smallest()`, `join(", ")` |

## Sorting by several fields

```
orders.sorted_by_each([
  rising(fn(order) { order.customer }),
  falling(fn(order) { order.total }),
])
```

This sorts by customer, and then puts each customer’s largest order first.

| Kind of sort | Write | Equal items |
| --- | --- | --- |
| Stable | Nothing extra | Keep the order they had |
| Unstable | Add `stable: false` | May change places |

Both `sorted_by` and `sorted_by_each` take `stable: false`. It is faster: with half a million records, it took about two thirds of the time for numbers, and about a third for texts.

## Maps and sets

```
for key, value in stock { terminal.print("{key}: {value}") }
```

| Map | Set |
| --- | --- |
| `stock["tea"]` gives an `Option` | `contains(x)` |
| `stock["tea"] = 5` | `add(x)` |
| `remove("tea")` | `remove(x)` |
| `keys()`, `values()`, `entries()` | `both`, `either`, `without` another set |

Both keep the order things were added.

## Time and dates

| Type | Is | Example |
| --- | --- | --- |
| `Duration` | A length of time | `5.seconds`, `1.5.hours` |
| `Date` | A day on the calendar | `Date(year: 2027, month: 1, day: 5)` |
| `Time` | One moment, the same everywhere | `clock.now()` |
| `LocalTime` | What a clock on the wall says | `clock.now().at(clock.zone())` |
| `Zone` | A time zone | `clock.zone_of("Europe/Paris")` |

`date.add_days(30)`, `add_months`, `days_since(start)` and `weekday` do the counting. `Date.read("2027-01-05")` reads one.

### Date math

| To | Write |
| --- | --- |
| Move a date | `due.add_days(30)`, `add_months(1)`, `add_years(1)`. A minus sign goes back |
| Count the days between two | `due.days_since(start)` |
| Compare or sort | `due < today`, `dates.sorted()` |
| Move a moment | `start + 90.minutes` |
| Time between two moments | `(finish - start).in_minutes()` |

One month after January 31 is the last day of February.

### Other date formats

Without more words, Lidra reads and writes `2027-01-05`. For any other form, say which one it is, because nobody can tell whether `5/1/2027` is in January or May.

```
const due = try Date.read("5/1/2027", as: "day/month/year")
const shown = due.to_text(as: "month_name day, year")
```

`shown` is then `January 5, 2027`.

| Part | Stands for |
| --- | --- |
| `year`, `short_year` | `2027`, `27` |
| `month`, `padded_month`, `month_name`, `short_month` | `1`, `01`, `January`, `Jan` |
| `day`, `padded_day`, `nth_day`, `weekday`, `short_weekday` | `5`, `05`, `5th`, `Tuesday`, `Tue` |
| `hour`, `padded_hour` | `8`, `08`, for a 24-hour clock |
| `hour_12`, `am_pm` | `8`, `AM`, for a 12-hour clock |
| `minute`, `second`, `millisecond` | `05`, `00`, `123` |
| `week`, `week_year` | The number of the week, and the year it counts for |
| `quarter`, `day_of_year` | `1` to `4`, `1` to `366` |
| `offset`, `zone` | `+01:00`, `Europe/Paris` |

- It works for `Date`, `TimeOfDay`, `LocalTime` and `ZonedTime`. Only a `ZonedTime` has `offset` and `zone`, and `zone` can be written but not read.
- **Your own words** go in single quotes: `"day 'of' month_name"` gives `5 of January`.
- **Two parts side by side** need two single quotes between them: `"year''padded_month"` gives `202701`.
- **Mistakes show early.** `lidra check` finds a misspelled part before the program runs. So the form must be a fixed text.
- **Bad input** gives `NotADate` or `NotATime`, which show the form you wanted, with an example.
- Reading takes `5` as well as `05`. Names are in English.

### More date types and math

| Type | Is | Example |
| --- | --- | --- |
| `Period` | Years, months and days together | `due + Period(years: 1, months: 2)` |
| `DateRange` | From one day to another, both included | `start.up_to(finish)`, then `contains`, `overlaps`, `count`, `days()` |
| `ZonedTime` | A moment that remembers its zone | `clock.now().in_zone(paris)` |
| `YearMonth` | A month of one year, as on a bank card | `due.year_month()`, written `2027-01` |
| `MonthDay` | A day of every year, as a birthday | `due.month_day()`, written `01-05` |
| `YearWeek` | A numbered week | `due.year_week()`, written `2027-W01` |

| To | Write |
| --- | --- |
| Move by weeks or quarters | `add_weeks(2)`, `add_quarters(1)` |
| Go to the start or end | `date.start_of(Month)`, `date.end_of(Quarter)`. Also `Week` and `Year` |
| Find a weekday | `date.next(Friday)`, `date.previous(Monday)` |
| Skip weekends | `date.add_working_days(5)`, `date.is_weekend()` |
| Skip holidays too | `date.add_working_days(5, holidays: list)` |
| Get an age | `birthday.years_until(today)`, also `months_until`, `weeks_until` and `days_until` |
| Get the exact gap | `start.period_until(finish)` gives a `Period` |
| Place a day in its year | `date.quarter`, `date.day_of_year` |
| Say it in words | `due.compared_to(today)` gives `tomorrow`, `in 3 days` or `2 weeks ago` |
| Round a moment | `time.rounded(to: 15.minutes)` |
| Use Unix time | `Time.from_unix(seconds)`, `time.unix_seconds()` |

Weeks start on Monday unless you say so: `date.end_of(Week, week_starts: Sunday)`.

**Left for later:** names in other languages, other calendars, and events that repeat.

## JSON

The type you ask for says what to read. A missing or wrong field gives `BadJson`.

```
fn person(text: Text) -> Person fails BadJson { try Json.read(text) }

Json.write(Person(name: "Ann", age: 9))
```

For data whose shape you don't know, a `Json` value has `at("name")` and `at_place(0)`.

## Files

| To | Write |
| --- | --- |
| Read or save at once | `files.read_text(name)`, `files.write_text(name, text: "Milk")` |
| Read a big one line by line | `try with file = files.open("notes.txt") { ... }` |
| Write bit by bit | `files.create(name)`, `files.add_to(name)` |
| Look around | `list(folder)`, `exists(name)`, `about(name)` |
| Tidy up | `make_folder`, `copy`, `move`, `remove`, `remove_all` |
| Hand on one folder only | `files.inside("reports")` |
| Use the app's own folder | `files.of_app("todo")` |

`write_text` saves the whole file or nothing, so a power cut never leaves half of one.

### Open a file to read, add or change

Other languages open a file with a letter, such as `"r"` or `"a"`. Lidra has a function for each, and `with` always closes the file.

| To | Write | Elsewhere |
| --- | --- | --- |
| Read | `files.open(name)` | `"r"` |
| Write a new file, or replace the old one | `files.create(name)` | `"w"` |
| Add to the end | `files.add_to(name)` | `"a"` |
| Change parts of a file | `files.edit(name)` | `"r+"` |
| Write only if no such file exists | `files.create_new(name)`, or it fails with `AlreadyThere` | `"x"` |

Write with `write`, `write_line` and `write_bytes`. Read with `lines()`, or with `read` for bytes. A file open in `edit` does both.

### Work with single bytes

An open file remembers its place, and you can move that place.

| Write | Does |
| --- | --- |
| `file.read(4)` | Reads the next 4 bytes, or fewer at the end of the file |
| `file.go_to(16)` | Moves to byte 16. The first byte is 0 |
| `file.place`, `file.size` | Where you are, and how long the file is |
| `file.write_bytes(bytes)` | In `edit`, writes over what is at that place |
| `file.cut(at: 100)` | In `edit`, drops everything from byte 100 on |
| `file.keep()` | Waits until the disk really has it |

This reads the width of a PNG picture, which is always in bytes 16 to 19:

```
fn width(files: Files, name: Text) -> Option<Int> fails NoSuchFile, FileError {
  try with file = files.open(name) {
    try file.go_to(16)
    const four = try file.read(4)
    four.number(at: 0, size: 4, order: Big)
  }
}
```

This changes one score and leaves the rest of the file alone:

```
fn set_score(files: Files, player: Int, score: Int)
  fails NoSuchFile, FileError
{
  try with file = files.edit("scores.bin") {
    try file.go_to(player * 4)
    const four = Bytes.from_number(number: score, size: 4, order: Little)
    try file.write_bytes(four)
  }
}
```

- **Numbers as bytes:** `number` reads one and `Bytes.from_number` makes one. `order` says which end comes first, `Big` or `Little`, because file formats differ. Add `signed: true` to `number` if it can be below zero.
- **Any bytes:** `Bytes.from_list([80, 75, 3, 4])` makes them from numbers from 0 to 255. Any other number stops the program with a message.
- **The catch:** a power cut during `edit` can leave a change half done. `write_text` and `write_bytes` on `files` never do.
- `Files.mock` works with all of this, so tests need no real disk.

## Network

```
fn page(net: Network, clock: Clock) -> Text fails TooSlow, NetworkError {
  try clock.within(limit: 5.seconds, do: fn() {
    try net.get("https://example.com/")
  })
}
```

| To | Write |
| --- | --- |
| Fetch or send text | `net.get(address)`, `net.post(address, body)` |
| Set headers and more | `net.ask(Request.to(address, method: "PUT"))` |
| Save a big download | `net.download(address, into: writer)` |
| Keep a line open (WebSocket) | `net.connect(address)`, then `send` and `messages()` |
| Answer others: a server | `net.serve(port: 8080, answer: hello)` |

```
fn hello(request: Request) -> Answer { Answer.text("You asked for {request.path}") }
```

A server answers only your own machine unless you add `to: Everyone`.

## The rest

| Need | Write |
| --- | --- |
| Print | `terminal.print("...")`. Errors go to `terminal.complain("...")` |
| Ask a question | `terminal.ask("Your name? ")` gives an `Option` |
| Wait | `clock.wait(2.seconds)` |
| Chance | `random.whole(1 to 6)`, `random.pick(list)`, `random.shuffled(list)`, `random.id()` |
| The same chance each time, for a game | `Dice(seed: 7).rolled(1 to 6)` |
| Words after the command | `settings.words` |
| An environment variable | `settings.variable("HOME")` |
| Another program | `programs.run(name: "git", words: ["--version"])` |
| Fingerprints and codes | `bytes.sha256()`, `to_hex()`, `to_base64()`, `sealed_with(key)` |
