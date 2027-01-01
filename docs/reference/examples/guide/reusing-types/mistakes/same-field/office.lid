module Office "Keep the paperwork of a small office."

type Dated {
  made: Int
}

type Invoice {
  include Dated
  made: Text
}

fn main(terminal: Terminal) { terminal.print("x") }
