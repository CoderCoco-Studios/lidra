module Bill "Split a restaurant bill fairly."

fn count(people: Int) -> Int {
  var seen = 0
  for person in 0..people { seen += 1 }
  seen
}
test count(3) == 3
