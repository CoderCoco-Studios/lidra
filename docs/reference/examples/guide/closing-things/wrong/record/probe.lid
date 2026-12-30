goal Probe "Keep a file."

module Probe for Probe

type Log {
  name: Text
  file: Writer
}

export fn name(log: Log) -> Text { log.name }
