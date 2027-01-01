module Patience "Show work that is given a time limit."

fn answer(clock: system.Clock, takes: Duration) -> Text {
  const work = fn() {
    clock.wait(takes)
    "done"
  }
  match clock.within(limit: 1.seconds, do: work) {
    text => text
    TooSlow => "gave up"
  }
}

test answer(clock: system.Clock.mock(), takes: 200.milliseconds) == "done"
test answer(clock: system.Clock.mock(), takes: 5.seconds) == "gave up"
