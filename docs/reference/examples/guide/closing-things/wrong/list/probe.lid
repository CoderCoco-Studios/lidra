module Probe "Open many files."

export fn sizes(
  files: Files,
  names: List<Text>,
) -> Int fails NoSuchFile, FileError {
  const open = try names.map(fn(name) { try files.open(name) })
  open.count
}
