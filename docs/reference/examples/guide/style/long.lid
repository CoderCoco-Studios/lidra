goal Long "Show how long things are split."

module Long for Long

type Parcel {
  name: Text
  weight: Decimal
  fragile: Bool
}

const cities = [
  "Amsterdam",
  "Berlin",
  "Copenhagen",
  "Dublin",
  "Edinburgh",
  "Florence",
  "Geneva",
]

const rates = ["letter": 1.20, "parcel": 4.50]
const greeting = "A text is never split, however long it is, because splitting it would change what it says to the reader."

fn label(
  name: Text,
  weight: Decimal,
  fragile: Bool,
  express: Bool,
  insured: Bool,
) -> Text {
  const mark = if fragile {
    "fragile"
  } else if express {
    "express"
  } else if insured {
    "insured"
  } else {
    "plain"
  }
  const heavy = (weight > 20 and fragile) or (weight > 30 and express) or (
    weight > 40 and insured
  )
  const size = if heavy { "heavy" } else { "light" }
  "{name}: {mark}, {size}"
}
test label(
  name: "Ann",
  weight: 1,
  fragile: true,
  express: false,
  insured: false,
) == "Ann: fragile, light"

fn names(parcels: List<Parcel>) -> List<Text> {
  parcels.map(fn(parcel) { parcel.name })
}
test names([Parcel(name: "Ann", weight: 1, fragile: false)]) == ["Ann"]
test cities.count == 7 and rates.count == 2 and greeting.characters.count > 80
