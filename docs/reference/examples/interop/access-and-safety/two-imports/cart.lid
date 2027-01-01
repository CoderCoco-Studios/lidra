module Cart "Say which version of a package comes next."

import SemVer from js "semver"
  access none
import valid from js "semver"
  access Files

fn run(terminal: system.Terminal) fails JSError {
  const version = try SemVer(version: "1.2.3")
  terminal.print(try version.format())
  terminal.print((try valid("1.2.3")) else "not a version")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}
