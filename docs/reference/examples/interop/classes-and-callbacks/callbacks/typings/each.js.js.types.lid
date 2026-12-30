typings for js "./each.js"

fn each(words: List<Text>, change: fn(Text) -> Text) -> List<Text>

fn careful(words: List<Text>, change: fn(Text) -> Text) -> List<Text>

fn keep(change: fn(Text) -> Text)

fn use_kept(word: Text) -> Text

fn later(change: fn(Text) -> Text, ms: Int)

fn what_was_said() -> Text
