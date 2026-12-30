goal Review "Rate something from one to five stars."
  rule in_range "A rating is from 1 to 5."

app Review for Review
  state count: Int = 0

import view Stars(
  label: Text,
  count: Int,
  tell: fn(Int) -> Action,
) from file "stars.js" for Review

error OutOfRange "A rating is from 1 to 5."

action rate(stars: Int) fails OutOfRange
  keeps in_range
{
  if stars < 1 or stars > 5 { fail OutOfRange }
  count = stars
}

view Front(review: Review) {
  Page(title: "Review") {
    Stars(
      label: "Your stars",
      count: review.count,
      tell: fn(n) { rate(n) },
      look: [Height(40)],
    )
    Words(if review.count == 0 {
      "Not rated yet"
    } else {
      "You gave {review.count}"
    })
  }
}

fn main(screen: Screen) { screen.run(Front) }

test Front(Review()).read() == ["Review", "Your stars", "Not rated yet"]
test doing [Hears(
  label: "Your stars",
  input: "tell",
  value: "4",
)] shows ["You gave 4"]
test in_range: doing [Hears(
  label: "Your stars",
  input: "tell",
  value: "9",
)] shows ["A rating is from 1 to 5.", "Not rated yet"]
