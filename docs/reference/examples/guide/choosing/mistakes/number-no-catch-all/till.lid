module Till "Take payment for tea."

fn grade(score: Int) -> Text {
  match score {
    0 => "nothing"
    1 to 100 => "something"
  }
}

fn main(terminal: system.Terminal) { terminal.print(grade(1)) }
