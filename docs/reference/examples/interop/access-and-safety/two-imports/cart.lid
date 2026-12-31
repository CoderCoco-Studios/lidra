goal Cart "Say which version of a package comes next."

module Cart for Cart

import SemVer from js "semver" for Cart
  access none
import valid from js "semver" for Cart
  access Files

fn main(terminal: Terminal) fails JSError {
  const version = try SemVer(version: "1.2.3")
  terminal.print(try version.format())
  terminal.print((try valid("1.2.3")) else "not a version")
}
