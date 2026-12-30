goal Stars "Let a person rate something with one to five stars."
  choice five "There are always five stars. A count lost: ratings would not compare between apps."

module Stars for Stars

export import view StarsView(
  label: Text,
  count: Int,
  tell: fn(Int) -> Action,
) from file "stars.js" for Stars

export fn rates(label: Text, stars: Int) -> Step {
  Hears(label, input: "tell", value: Json.write(stars))
}
test rates(label: "Your stars", stars: 4) == Hears(
  label: "Your stars",
  input: "tell",
  value: "4",
)
