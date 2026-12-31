goal Film "Play one film with our own controls, and remember where it stopped."
  rule button_true "The button says what the player is doing, whoever started or stopped it."
  rule resumes "The app remembers the place where the film last stopped."

app Film for Film
  state resume: Duration = 0.seconds

import words from file "rain.vtt"
import blip from file "blip.wav"

action stopped_at(place: Duration)
  keeps resumes
{
  resume = place
}

fn clock(time: Duration) -> Text {
  const seconds = time.in_seconds().floor()
  const rest = seconds.remainder(60)
  const minutes = (seconds - rest) / 60
  if rest < 10 {
    "{minutes.floor()}:0{rest}"
  } else {
    "{minutes.floor()}:{rest}"
  }
}
test clock(72.seconds) == "1:12"
test clock(5.seconds) == "0:05"

view Player(start: Duration, left: fn(Duration) -> Action)
  keeps button_true, resumes
{
  state playing: Bool = false
  state moved: Option<Duration> = None
  state length: Option<Duration> = None
  state worded: Bool = true
  state trouble: Text = ""
  action toggle() { playing = not playing }
  action captions() { worded = not worded }
  action back() {
    const at = moved else start
    moved = Some(if at > 10.seconds { at - 10.seconds } else { 0.seconds })
  }
  action heard(event: Played) -> Option<Action> {
    match event {
      Ready(found) => length = found
      Started => playing = true
      Stopped => {
        playing = false
        return Some(left(moved else start))
      }
      Reached(place) => moved = Some(place)
      Waiting => {}
      Ended => {
        playing = false
        moved = Some(0.seconds)
        return Some(left(0.seconds))
      }
      Failed(why) => {
        playing = false
        trouble = why
      }
    }
    None
  }
  const at = moved else start
  Video(
    label: "Rain",
    from: At("https://films.example.com/rain.mp4"),
    playing,
    at,
    volume: 1,
    captions: if worded {
      Some(Captions(from: Packed(words), language: "en"))
    } else {
      None
    },
    tell: heard,
    look: [Height(240)],
  )
  Row(gap: Small, align: Middle) {
    Button(
      label: if playing { "Pause" } else { "Play" },
      press: toggle(),
      tone: Strong,
    )
    Button(label: "Back 10 seconds", press: back())
    Toggle(label: "Captions", on: worded, press: captions())
    match length {
      Some(whole) => Words("{clock(at)} of {clock(whole)}")
      None => Words(clock(at))
    }
  }
  if playing { Sound(from: Packed(blip), playing: true) }
  if trouble != "" { Words("It cannot play: {trouble}", tone: Danger) }
}

view Front(film: Film) {
  Page(title: "Film") {
    Column(gap: Small) {
      Player(start: film.resume, left: stopped_at)
      Words("Resumes at {clock(film.resume)}", tone: Quiet)
    }
  }
}

fn main(screen: Screen, network: Network) {
  screen.run(Front, net: network.only("films.example.com"))
}

test Front(Film()).read() == [
  "Film",
  "Rain: stopped",
  "Play",
  "Back 10 seconds",
  "Captions: on",
  "0:00",
  "Resumes at 0:00",
]
test doing [
  Press("Play"),
  Tell(label: "Rain", event: Ready(Some(180.seconds))),
  Tell(label: "Rain", event: Reached(72.seconds)),
] shows ["Rain: playing", "Pause", "1:12 of 3:00"]
test button_true: doing [
  Press("Play"),
  Tell(label: "Rain", event: Stopped),
] shows ["Rain: stopped", "Play"]
test resumes: doing [
  Press("Play"),
  Tell(label: "Rain", event: Reached(72.seconds)),
  Tell(label: "Rain", event: Stopped),
] shows ["Resumes at 1:12"]
test doing [
  Tell(label: "Rain", event: Reached(72.seconds)),
  Press("Back 10 seconds"),
] shows ["1:02"]
test doing [Tell(
  label: "Rain",
  event: Failed("no such film"),
)] shows ["It cannot play: no such film"]
