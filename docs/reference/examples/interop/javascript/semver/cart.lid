goal Cart "Say which version of a package comes next."
  rule minor "The next minor version of 1.2.3 is 1.3.0."

module Cart for Cart

import SemVer from js "semver" for Cart
  access none

fn next(text: Text) -> Text fails JSError {
  const version = try SemVer(version: text)
  const after = try version.inc(release: "minor")
  try after.format()
}

fn main(terminal: Terminal) fails JSError { terminal.print(try next("1.2.3")) }

test minor: next("1.2.3") == "1.3.0"
