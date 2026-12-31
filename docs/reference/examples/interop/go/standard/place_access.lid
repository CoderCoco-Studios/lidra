goal Links "Take a web address apart."

module PlaceAccess for Links

import fields from go "strings" for Links
  access Network

fn main(terminal: Terminal) fails GoError {
  terminal.print((try fields(" green   tea ")).join("+"))
}
