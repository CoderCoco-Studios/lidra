goal Bill "Split a restaurant bill fairly."

module Bill for Bill

fn count(people: Int) -> Int {
  var seen = 0
  for person in 0..people { seen += 1 }
  seen
}
test count(3) == 3
