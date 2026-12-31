goal Media "Show a film and play a sound."

app Media for Media
  state playing: Bool = false
  state at: Duration = 0.seconds
  state note: Text = "Stopped"

action flip() { playing = not playing }

action heard(event: Played) {
  note = match event {
    Started => "Playing"
    Stopped | Ended => "Stopped"
    Reached(place) => {
      at = place
      note
    }
    Failed(why) => why
    Ready | Waiting => note
  }
}

view Front(media: Media) {
  Page(title: "Media") {
    Column(gap: Small) {
      Video(
        label: "Rain",
        from: At("https://films.example.com/rain.mp4"),
        playing: media.playing,
        at: media.at,
        volume: 1,
        captions: None,
        tell: heard,
      )
      Sound(
        from: At("https://films.example.com/rain.mp3"),
        playing: media.playing,
      )
      Button(label: "Play or pause", press: flip())
      Words(media.note)
    }
  }
}

fn main(screen: Screen, net: Network) {
  screen.run(Front, net: net.only("films.example.com"))
}

test Front(Media()).read() == [
  "Media",
  "Rain: stopped",
  "Play or pause",
  "Stopped",
]
test doing [Press("Play or pause"), Tell(label: "Rain", event: Started)] shows [
  "Rain: playing",
  "Playing",
]
