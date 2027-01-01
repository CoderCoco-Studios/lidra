module NoMain "Hold a function and no main."

fn double(n: Int) -> Int { n * 2 }
test double(2) == 4
