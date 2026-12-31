goal Counter "Count what people click."

app Counter for Counter
  state count: Int = 0

export fn double(n: Int) -> Int { n * 2 }

action more() { count += double(1) }
test after [more()] count == 2
