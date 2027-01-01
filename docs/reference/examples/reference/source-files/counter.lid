app Counter "Count what people click."
  state count: Int = 0

export fn double(n: Int) -> Int { n * 2 }

action more() { count += double(1) }
test after [more()] count == 2
