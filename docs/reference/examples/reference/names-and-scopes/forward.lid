module Forward "Show that declarations may stand in any order."

fn area() -> Int { width() * height }

fn width() -> Int { 4 }

const height = 3
test area() == 12
