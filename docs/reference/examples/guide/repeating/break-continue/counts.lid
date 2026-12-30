goal Counts "Add up what a tea shop sold."

module Counts for Counts

fn main(terminal: Terminal) {
  const lines = ["tea 2", "", "cake 1", "stop", "milk 4"]
  var kept: List<Text> = []
  for line in lines {
    if line == "" { continue }
    if line == "stop" { break }
    kept = kept.add(line)
  }
  terminal.print(kept.join(", "))
}
