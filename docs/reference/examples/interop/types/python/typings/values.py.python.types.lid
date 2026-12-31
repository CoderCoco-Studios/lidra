typings for python "values.py"

type Person {
  first_name: Text
  last_name: Option<Text>
}

type Color = Red | DarkBlue

type PairResult {
  first: Text
  second: Int
}

fn describe(it: Any) -> Text

fn show(it: Any) -> Text

fn swap(person: Person) -> Person

fn other(color: Color) -> Color

fn pair(name: Text, count: Int) -> PairResult

fn third(price: Decimal) -> Decimal

fn week_later(day: Date) -> Date

fn twice(wait: Duration) -> Duration

fn next_day(at: Time) -> Time

fn by_size(words: List<Text>) -> Map<Int, Text>

fn odd(numbers: Set<Int>) -> Set<Int>
