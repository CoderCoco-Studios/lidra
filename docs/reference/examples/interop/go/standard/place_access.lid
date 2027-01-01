module PlaceAccess "Take a web address apart."

import fields from go "strings"
  access Network

fn main(terminal: Terminal) fails GoError {
  terminal.print((try fields(" green   tea ")).join("+"))
}
