typings for js "./values.js"

type Person {
  first_name: Text
  last_name: Option<Text>
}

fn describe(it: Any) -> Text

fn whole(n: Int) -> Int

fn big() -> Int

fn half(n: Int) -> Float

fn reversed(bytes: Bytes) -> Bytes

fn next_day(date: Time) -> Time

fn sizes(words: List<Text>) -> Map<Text, Float>

fn swap(person: Person) -> Person

fn find(words: List<Text>, start: Text) -> Option<Text>

fn kinds() -> List<Text>

fn money(price: Decimal) -> Decimal
  own "The text is a price, and JavaScript has no decimal number."

fn show(it: Any) -> Text
