module Cart "Say which version of a package comes next."
  rule minor "The next minor version of 1.2.3 is 1.3.0."

import SemVer from js "semver"
  access none

fn next(text: Text) -> Text fails JSError {
  const version = try SemVer(version: text)
  const after = try version.inc(release: "minor")
  try after.format()
}

fn run(terminal: system.Terminal) fails JSError {
  terminal.print(try next("1.2.3"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}

test minor: next("1.2.3") == "1.3.0"
