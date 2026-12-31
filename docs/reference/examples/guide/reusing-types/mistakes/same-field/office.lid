goal Office "Keep the paperwork of a small office."

module Office for Office

type Dated {
  made: Int
}

type Invoice {
  include Dated
  made: Text
}

fn main(terminal: Terminal) { terminal.print("x") }
