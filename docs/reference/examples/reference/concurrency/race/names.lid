goal Names "Show a test that depends on the order of tasks."

module Names for Names

fn names() -> List<Text> {
  const seen: Locked<List<Text>> = Locked(start: [], why: "Both tasks write down their name.")
  together {
    seen.change(fn(all) { all.add("first") })
    seen.change(fn(all) { all.add("second") })
  }
  seen.value
}

test names() == ["first", "second"]
