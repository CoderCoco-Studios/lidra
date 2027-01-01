module Family "Keep a family tree where children know their parents and parents their children."
  rule both_ways "A child's parent lists that child."
  choice in_a_pool "People point at each other through a pool. Names as links lost: two people can share a name."

type Person {
  name: Text
  parent: Option<Ref<Person>>
  children: List<Ref<Person>>
}

fn born(
  shared family: Pool<Person>,
  name: Text,
  of: Option<Ref<Person>>,
) -> Ref<Person>
  keeps both_ways, in_a_pool
{
  const child = Pool.place(
    item: Person(name, parent: of, children: []),
    into: shared family,
  )
  if of is Some(parent) {
    const known = family[parent] else bug "A parent is placed before any child."
    family[parent].children = known.children.add(child)
  }
  child
}

fn children_of(family: Pool<Person>, person: Ref<Person>) -> List<Text> {
  const known = family[person] else return []
  var names: List<Text> = []
  for child in known.children {
    if family[child] is Some(found) { names = names.add(found.name) }
  }
  names
}
test both_ways {
  var family: Pool<Person> = Pool()
  const ada = born(shared family, name: "Ada", of: None)
  const bo = born(shared family, name: "Bo", of: Some(ada))
  const cy = born(shared family, name: "Cy", of: Some(ada))
  bo != cy and children_of(family, person: ada) == ["Bo", "Cy"]
}
test in_a_pool {
  var family: Pool<Person> = Pool()
  const first = born(shared family, name: "Bo", of: None)
  const second = born(shared family, name: "Bo", of: None)
  first != second and family.count == 2
}

fn listed(family: Pool<Person>, person: Ref<Person>) -> Text {
  children_of(family, person).join(" and ")
}

fn run(terminal: system.Terminal) fails BadJson {
  var family: Pool<Person> = Pool()
  const ada = born(shared family, name: "Ada", of: None)
  const bo = born(shared family, name: "Bo", of: Some(ada))
  const cy = born(shared family, name: "Cy", of: Some(ada))
  terminal.print("{family.count} people. Ada: {listed(family, person: ada)}")

  for ref, person in family {
    const mark = if ref == ada { " (the eldest)" } else { "" }
    terminal.print("{person.name}{mark}")
  }

  family = family.remove(bo)
  terminal.print("{family.count} people. Ada: {listed(family, person: ada)}")

  const dee = born(shared family, name: "Dee", of: Some(cy))
  if dee != bo and (family[bo] is None) {
    terminal.print("Dee is someone new. The old Ref to Bo finds nobody.")
  }

  const text = Json.write(family)
  const again: Pool<Person> = try Json.read(text)
  terminal.print("Read back. Cy: {listed(family: again, person: cy)}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    BadJson as problem => system.exit(1, saying: problem.message)
  }
}
