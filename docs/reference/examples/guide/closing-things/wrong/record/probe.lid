module Probe "Keep a file."

type Log {
  name: Text
  file: Writer
}

export fn name(log: Log) -> Text { log.name }
