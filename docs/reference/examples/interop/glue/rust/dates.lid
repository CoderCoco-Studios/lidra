module Dates "Shorten the dates in a line to their years."
  rule years "A date of a year and a month becomes the year alone."

import Regex from rust "regex"

fn years(line: Text) -> Text fails RustError {
  const dates = try Regex.new("(?P<year>[0-9]\{4\})-[0-9]\{2\}")
  try dates.replace_all_with(
    haystack: line,
    rep: fn(found) {
      match try found.name("year") {
        Some(year) => try year.as_str()
        None => ""
      }
    },
  )
}

fn run(terminal: system.Terminal) fails RustError {
  terminal.print(try years("from 2027-01 to 2028-02"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}

test years: years("from 2027-01 to 2028-02") == "from 2027 to 2028"
