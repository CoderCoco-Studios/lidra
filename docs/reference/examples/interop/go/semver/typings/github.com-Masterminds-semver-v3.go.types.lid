typings for go "github.com/Masterminds/semver/v3"

type Version

fn new_version(v: Text) -> Version

fn Version.greater_than(o: Version) -> Bool
fn Version.inc_minor() -> Version
fn Version.to_text() -> Text
