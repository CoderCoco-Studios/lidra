typings for rust "words.rs"

type Counter

fn sorted(words: List<Text>, by: fn(first: Text, second: Text) -> Int) -> List<Text>

fn Counter..new() -> Counter
fn Counter.seen() -> UInt32
fn Counter.each(text: Text, by: fn(Text) -> Text) -> Text
fn Counter.each_checked(text: Text, by: fn(Text) -> Text) -> Text
