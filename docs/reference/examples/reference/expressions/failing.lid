goal Failing "Show try, fail, bug and else."

module Failing for Failing

error BadDay(day: Int) "Day {day} is not in the week."

fn name(day: Int) -> Text fails BadDay {
  const names = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
  names[day - 1] else fail BadDay(day)
}

fn span(start: Int, finish: Int) -> List<Text> fails BadDay {
  try [name(start), name(finish)]
}

fn shown(day: Int) -> Text {
  match name(day) {
    text => text
    BadDay as problem => problem.message
  }
}

fn weekend(day: Int) -> Bool {
  const text = match name(day) {
    found => found
    BadDay => return false
  }
  text == "Sat" or text == "Sun"
}

fn opening(names: List<Text>) -> Text { names.first() else bug "The week is never empty." }

fn either(typed: Option<Text>, saved: Option<Text>) -> Text { typed else saved else "nobody" }

test name(2) == "Tue"
test name(8) fails BadDay(8)
test span(start: 1, finish: 2) == ["Mon", "Tue"]
test span(start: 1, finish: 9) fails BadDay
test shown(0) == "Day 0 is not in the week."
test weekend(6)
test opening(["Mon"]) == "Mon"
test either(typed: None, saved: Some("Bo")) == "Bo"
