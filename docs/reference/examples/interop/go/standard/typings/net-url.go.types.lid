typings for go "net/url"

type URL

fn parse(raw_url: Text) -> URL

fn URL.hostname() -> Text
fn URL.query() -> Map<Text, List<Text>>
fn URL.scheme() -> Text
fn URL.path() -> Text
