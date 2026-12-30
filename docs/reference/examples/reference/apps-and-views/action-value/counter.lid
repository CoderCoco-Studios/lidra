goal Counter "Count up."

app Counter for Counter
  state count: Int = 0

action more(by: Int) { count += by }

fn twice() -> List<Action> { [more(1), more(1)] }

fn label(counter: Counter) -> Text { "Count: {counter.count}" }

test twice() == [more(1), more(1)]
test after [more(1), more(2)] count == 3
test label(Counter(count: 3)) == "Count: 3"
