goal Patience "Show work that is given a time limit."

module Patience for Patience

fn answer(clock: Clock, takes: Duration) -> Text {
  const work = fn() {
    clock.wait(takes)
    "done"
  }
  match clock.within(limit: 1.seconds, do: work) {
    text => text
    TooSlow => "gave up"
  }
}

test answer(clock: Clock.mock(), takes: 200.milliseconds) == "done"
test answer(clock: Clock.mock(), takes: 5.seconds) == "gave up"
