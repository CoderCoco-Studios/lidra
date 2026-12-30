goal OnTypes "Show reasons on types."
  choice apart "A pet is not a person. One shared type lost: their fields will drift."

module OnTypes for OnTypes

type Trip
  goal "One journey of one traveller."
  choice whole_days "Days are whole numbers. Hours lost: tickets carry only dates."
{
  from_day: Int
  to_day: Int
  rule in_order "A trip never ends before it starts." { from_day <= to_day }
}

type Percent: Int "A share of 100."
  choice whole "Whole percents only. Fractions lost: nobody reads them."
  rule in_range "From 0 to 100." { value >= 0 and value <= 100 }

type Person {
  name: Text
  born: Int
  city: Text
}

type Pet keeps apart {
  name: Text
  born: Int
  city: Text
}

fn days(trip: Trip) -> Int { trip.to_day - trip.from_day }
test days(Trip(from_day: 1, to_day: 4)) == 3

fn share(percent: Percent) -> Decimal { percent.value / 100 }

fn label(person: Person, pet: Pet) -> Text {
  "{person.name}, {person.born}, {person.city}, with {pet.name}, {pet.born}, {pet.city}"
}
