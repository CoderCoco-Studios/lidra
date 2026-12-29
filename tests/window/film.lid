goal Try "Show a film."

app Try for Try on window
  state log: Text = "none"
  state playing: Bool = false

import film from file "film.webm"

action noted(words: Text) { log = words }
action play() { playing = true }
action copied() { playing = false }

view Front(app_now: Try) {
  Page(title: app_now.log) {
    Button(label: "Copy", press: copied(), copies: Some("a word"))
    Field(label: "Note", text: "", change: Some(noted))
    Button(label: "Play", press: play())
    Video(label: "Blue", from: Packed(film), playing: app_now.playing, at: 0.seconds, volume: 0, captions: None, tell: fn(event) { heard(event) })
    Picture(label: "Near", from: At("http://localhost:PORT/near.png"))
    Picture(label: "Far", from: At("http://127.0.0.1:PORT/far.png"))
  }
}

action heard(event: Played) {
  match event {
    Ready(length) => { log = "ready {(length else 0.seconds).in_seconds().round(0)}" }
    Ended => { log = "ended" }
    Failed(why) => { log = "failed {why}" }
    _ => {}
  }
}

fn main(screen: Screen, net: Network) { screen.run(Front, net: net.only("localhost")) }
