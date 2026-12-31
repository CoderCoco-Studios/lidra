goal Deaf "Rate something from one to five stars."

app Deaf for Deaf
  state count: Int = 0

import view Stars(
  label: Text,
  count: Int,
  tell: fn(Int) -> Action,
) from file "stars.js" for Deaf

action rate(stars: Int) { count = stars }

view Front(deaf: Deaf) {
  Page(title: "Deaf") {
    Stars(label: "Your stars", count: deaf.count, tell: rate)
    Words("You gave {deaf.count}")
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Hears(
  label: "Your stars",
  input: "tell",
  value: "\"four\"",
)] shows ["You gave 4"]
test doing [Hears(
  label: "Your stars",
  input: "rated",
  value: "4",
)] shows ["You gave 4"]
test doing [Hears(
  label: "Stars",
  input: "tell",
  value: "4",
)] shows ["You gave 4"]
