module Office "Keep the paperwork of a small office."

type Dated {
  made: Int
}

type Invoice {
  include Dated
  made: Text
}

fn main(terminal: system.Terminal) { terminal.print("x") }
