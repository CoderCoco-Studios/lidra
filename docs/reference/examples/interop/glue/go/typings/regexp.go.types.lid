typings for go "regexp"

type Regexp

fn must_compile(str: Text) -> Regexp

fn Regexp.replace_all_string_func(src: Text, repl: fn(Text) -> Text) -> Text
fn Regexp.to_text() -> Text
