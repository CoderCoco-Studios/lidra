goal Releases "Compare version numbers the way Go modules do."
  rule newer "2.10.0 is newer than 2.9.0."

module Releases for Releases

import new_version from go "github.com/Masterminds/semver/v3" for Releases

fn is_newer(left: Text, right: Text) -> Bool fails GoError {
  const old = try new_version(right)
  const new = try new_version(left)
  try new.greater_than(old)
}

fn main(terminal: Terminal) fails GoError {
  const next = try new_version("2.9.0").inc_minor()
  terminal.print(try next.to_text())
  terminal.print(if try is_newer(left: "2.10.0", right: "2.9.0") {
    "newer"
  } else {
    "not newer"
  })
}

test newer: is_newer(left: "2.10.0", right: "2.9.0")
