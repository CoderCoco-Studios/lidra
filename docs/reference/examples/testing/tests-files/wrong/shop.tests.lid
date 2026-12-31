tests for Shop

test {
  step "a small cup" { price(Cup(size: 1)) == 3 }
  step "a big cup" { price(Cup(size: 3)) == 6 }
}

test {
  const program = main.start()
  program.read() == ["3"]
}
