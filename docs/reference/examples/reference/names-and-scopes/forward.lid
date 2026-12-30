goal Forward "Show that declarations may stand in any order."

module Forward for Forward

fn area() -> Int { width() * height }

fn width() -> Int { 4 }

const height = 3
test area() == 12
