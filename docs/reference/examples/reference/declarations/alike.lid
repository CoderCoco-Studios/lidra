goal Alike "Show two records that write the same fields."

module Alike for Alike

type Person {
  name: Text
  born: Int
  city: Text
}

type Pet {
  name: Text
  born: Int
  city: Text
}

fn label(person: Person, pet: Pet) -> Text {
  "{person.name}, {person.born}, {person.city}, with {pet.name}, {pet.born}, {pet.city}"
}
test label(
  person: Person(name: "Ann", born: 1990, city: "Oslo"),
  pet: Pet(name: "Rex", born: 2020, city: "Oslo"),
) == "Ann, 1990, Oslo, with Rex, 2020, Oslo"
