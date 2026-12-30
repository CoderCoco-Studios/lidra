goal Nowords "Play a film."

app Nowords for Nowords on terminal, page
  state playing: Bool = false

action heard(event: Played) { playing = event is Started }

view Front(nowords: Nowords) {
  Page(title: "Film") {
    Video(
      label: "Rain",
      from: At("https://films.example.com/rain.mp4"),
      playing: nowords.playing,
      at: 0.seconds,
      volume: 1,
      tell: heard,
    )
  }
}

fn main(screen: Screen, files: Files) { screen.run(Front, net: files) }
