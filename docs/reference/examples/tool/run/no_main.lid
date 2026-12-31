goal NoMain "Hold a function and no main."

module NoMain for NoMain

fn double(n: Int) -> Int { n * 2 }
test double(2) == 4
