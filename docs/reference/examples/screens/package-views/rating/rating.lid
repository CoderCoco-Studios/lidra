app Rating "Rate a film."
  state count: Int = 0

import StarsView, rates from lidra "example/stars"

action rate(stars: Int) { count = stars }

view Front(rating: Rating) {
  Page(title: "Rating") {
    StarsView(
      label: "Your stars",
      count: rating.count,
      tell: rate,
      look: [Height(40)],
    )
    Words("You gave {rating.count}")
  }
}

fn main(screen: system.Screen) { screen.run(Front) }

test doing [rates(label: "Your stars", stars: 4)] shows ["You gave 4"]
