goal Rating "Rate a film."

app Rating for Rating
  state count: Int = 0

import StarsView, rates from lidra "example/stars" for Rating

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

fn main(screen: Screen) { screen.run(Front) }

test doing [rates(label: "Your stars", stars: 4)] shows ["You gave 4"]
