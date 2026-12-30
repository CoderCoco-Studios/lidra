typings for java "com.github.ajalt.clikt:clikt-core-jvm"

type UsageError

fn UsageError(message: Text, options { status_code: Int32 }) -> UsageError
fn UsageError.get_message() -> Text
fn UsageError.get_status_code() -> Int32
