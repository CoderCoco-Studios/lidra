typings for rust "regex"

type Regex
type Captures
type Match

fn Regex..new(re: Text) -> Regex
fn Regex.replace_all_with "replace_all"(haystack: Text, rep: fn(Captures) -> Text) -> Text
fn Captures.name(name: Text) -> Option<Match>
fn Match.as_str() -> Text
