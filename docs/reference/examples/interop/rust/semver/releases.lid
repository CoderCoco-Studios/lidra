module Releases "Read version numbers the way Cargo does."
  rule major "The major part of 2.7.1 is 2."
  rule newer "2.10.0 is newer than 2.9.0."

import Version from rust "semver"

fn major_of(version: Text) -> UInt64 fails RustError {
  const read = try Version.parse(version)
  try read.major()
}

fn is_newer(left: Text, right: Text) -> Bool fails RustError {
  const old = try Version.parse(right)
  const new = try Version.parse(left)
  (try new.cmp_precedence(old)) > 0
}

fn run(terminal: system.Terminal) fails RustError {
  const major = try major_of("2.7.1")
  const newer = try is_newer(left: "2.10.0", right: "2.9.0")
  terminal.print("major {major}")
  terminal.print(if newer { "newer" } else { "not newer" })
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    RustError as problem => system.exit(1, saying: problem.message)
  }
}

test major: major_of("2.7.1") == 2
test newer: is_newer(left: "2.10.0", right: "2.9.0")
