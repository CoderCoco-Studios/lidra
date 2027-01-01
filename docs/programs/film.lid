app Film "Watch one film with our own controls, and carry on tomorrow where it stopped."
  rule words_offered "Captions are on until the person turns them off."
  rule resumes "The film starts where it was last stopped."
  rule honest_button "The button says Pause only while the film is really playing."
  choice clock_in_player "The player keeps the time and the view copies it. The app's state lost: it would be saved several times a second."
  state left_off: Duration = 0.seconds
  state worded: Bool = true

import rain_words from file "rain.vtt"

type Kept {
  left_off: Duration
  worded: Bool
}

error DiskFull "There is no room to save."

const film_address = "https://films.example.com/rain.mp4"
const skip = 10.seconds
const english = Captions(from: Packed(rain_words), language: "en")

action stopped_at(place: Duration)
  keeps resumes
{
  left_off = place
}

action captions(on: Bool) { worded = on }

fn earlier(from: Duration, by: Duration) -> Duration {
  if from < by { 0.seconds } else { from - by }
}
test earlier(from: 72.seconds, by: skip) == 62.seconds
test earlier(from: 4.seconds, by: skip) == 0.seconds

fn clock(time: Duration) -> Text {
  const seconds = time.whole_seconds()
  const rest = seconds.remainder(60)
  const padded = if rest < 10 { "0{rest}" } else { "{rest}" }
  "{seconds.quotient(60)}:{padded}"
}
test clock(72.seconds) == "1:12"
test clock(0.seconds) == "0:00"

view Front(film: Film) {
  Page(title: "Rain") {
    Player(
      resume: film.left_off,
      captions_on: film.worded,
      stopped: stopped_at,
    ) keyed film_address
  }
}
test words_offered: Front(Film()).read().contains("Captions: on")
test resumes: Front(Film(left_off: 72.seconds)).read().contains("1:12 of 0:00")

view Player(
  resume: Duration,
  captions_on: Bool,
  stopped: fn(Duration) -> Action,
)
  keeps honest_button, clock_in_player
{
  state playing: Bool = false
  state at: Option<Duration> = None
  state total: Option<Duration> = None
  state volume: Decimal = 1
  state trouble: Option<Text> = None
  action toggle() { playing = not playing }
  action jump(place: Duration) { at = Some(place) }
  action rewind() { at = Some(earlier(from: at else resume, by: skip)) }
  action louder(level: Decimal) { volume = level }
  action heard(event: Played) -> Option<Action> {
    match event {
      Ready(length) => total = length
      Reached(place) => at = Some(place)
      Started => playing = true
      Stopped | Ended => playing = false
      Waiting => {}
      Failed(why) => trouble = Some(why)
    }
    match event {
      Stopped => Some(stopped(at else resume))
      Ended => Some(stopped(0.seconds))
      Ready | Reached | Started | Waiting | Failed => None
    }
  }
  const now = at else resume
  const whole = total else 0.seconds
  Column(gap: Small) {
    Video(
      label: "Rain",
      from: At(film_address),
      playing,
      at: now,
      volume,
      captions: if captions_on { Some(english) } else { None },
      tell: heard,
    )
    if trouble is Some(why) { Words(why, tone: Danger) }
    Words("{clock(now)} of {clock(whole)}")
    Row(gap: Small) {
      Button(
        label: if playing { "Pause" } else { "Play" },
        press: toggle(),
      )
      Button(label: "Back 10 seconds", press: rewind())
      Slider(
        label: "Place in film",
        value: now.in_seconds(),
        most: whole.in_seconds(),
        change: fn(seconds) { jump(Duration(seconds)) },
      )
      Toggle(
        label: "Captions",
        on: captions_on,
        press: captions(not captions_on),
      )
      Slider(label: "Volume", value: volume, most: 1, change: louder)
    }
  }
}

fn restored(kept: Kept) -> Film {
  Film(left_off: kept.left_off, worded: kept.worded)
}

fn load(files: system.Files) -> Film fails FileError, BadJson {
  match files.read_text("film.json") {
    text => restored(try Json.read(text))
    NoSuchFile => Film()
    FileError as problem => fail problem
  }
}

fn save(files: system.Files, film: Film) fails FileError {
  const kept = Kept(left_off: film.left_off, worded: film.worded)
  try files.write_text(name: "film.json", text: Json.write(kept))
}

fn run(screen: system.Screen, net: system.Network, files: system.Files)
  fails FileError, BadJson
{
  const here = files.inside(".")
  screen.run(
    Front,
    start: try load(here),
    save: fn(film) { try save(files: here, film) },
    net: net.only("films.example.com"),
  )
}

fn main(screen: system.Screen, net: system.Network, files: system.Files)
  exits 1
{
  match run(screen, net, files) {
    FileError | BadJson as problem => system.exit(1, saying: problem.message)
  }
}

test honest_button: doing [Press("Play")] shows ["Pause", "Rain: playing"]
test honest_button: doing [
  Press("Play"),
  Tell(label: "Rain", event: Stopped),
] shows ["Play", "Rain: stopped"]
test clock_in_player: doing [
  Press("Play"),
  Tell(label: "Rain", event: Ready(Some(180.seconds))),
  Tell(label: "Rain", event: Reached(72.seconds)),
  Press("Back 10 seconds"),
] shows ["1:02 of 3:00", "Place in film: 62", "Pause"]
test words_offered: doing [Press("Captions")] shows ["Captions: off"]
test resumes: after [stopped_at(72.seconds)] left_off == 72.seconds
test clock_in_player {
  const steps = [Press("Play"), Tell(label: "Rain", event: Reached(72.seconds))]
  const screen = system.Screen.mock(steps)
  screen.run(
    Front,
    save: fn(_) { fail DiskFull },
  )
  not screen.read().contains("There is no room to save.")
}
