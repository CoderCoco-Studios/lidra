typings for python "words.py"

fn join(words: List<Text>, options { between: Text, end: Text }) -> Text

fn tag(text: Text, by "by": Text) -> Text

fn longest(each words: List<Text>) -> Text

fn describe(options { sizes "**sizes": Map<Text, Int> }) -> Text

fn kind_of(value: Bytes) -> Text

fn speed(how: "fast" or "slow") -> Int

fn check(word: Text) -> Text
