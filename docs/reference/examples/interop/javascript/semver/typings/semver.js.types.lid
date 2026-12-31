typings for js "semver" by "@types/semver 7.8.0"

type SemVer

fn SemVer(version: Text) -> SemVer
fn SemVer.format() -> Text
fn SemVer.inc(
  release: "major" or "premajor" or "minor" or "preminor" or "patch" or "prepatch" or "prerelease" or "release"
) -> SemVer
