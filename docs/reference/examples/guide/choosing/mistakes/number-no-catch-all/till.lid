goal Till "Take payment for tea."

module Till for Till

fn grade(score: Int) -> Text {
  match score {
    0 => "nothing"
    1 to 100 => "something"
  }
}

fn main(terminal: Terminal) { terminal.print(grade(1)) }
