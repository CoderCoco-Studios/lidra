goal Till "Take payment for tea."

module Till for Till

fn grade(score: Int) -> Text {
  match score {
    0 => "nothing"
    1 to 49 => "fail"
    50 until 70 => "pass"
    70 | 71 | 72 => "just a merit"
    n if n > 100 => "impossible"
    _ => "merit"
  }
}

fn main(terminal: Terminal) {
  for score in [0, 30, 50, 71, 90, 101] { terminal.print(grade(score)) }
}
