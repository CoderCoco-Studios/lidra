//! Video and sound, with nothing played: docs/intent/media.

mod common;
use common::*;

const FILM: &str = "action heard(event: Played) {
  total = match event {
    Ready(length) => if length == Some(180.seconds) { 1 } else { 2 }
    Started => 3
    Stopped => 4
    Reached(place) => if place == 72.seconds { 5 } else { 6 }
    Waiting => 7
    Ended => 8
    Failed(why) => if why == \"gone\" { 9 } else { 10 }
  }
}
const words = Captions(from: At(\"https://example.com/a.vtt\"), language: \"en\")
view Front(app_now: Try) {
  Video(label: \"Rain\", from: At(\"https://example.com/a.mp4\"), playing: app_now.total == 3, at: 2.seconds, volume: 0.5, captions: Some(words), tell: heard)
  Video(label: \"Sun\", from: At(\"b\"), playing: true, at: 0.seconds, volume: 1, captions: None, tell: heard, controls: Standard)
  Sound(from: At(\"c\"), playing: true)
  Sound(from: At(\"d\"), playing: false, volume: 1, again: true, tell: Some(heard))
  Words(\"{app_now.total}\")
}
fn main(screen: system.Screen) { screen.run(Front) }
";

// @spec MEDIA-001, MEDIA-003, MEDIA-004, MEDIA-005, MEDIA-006
#[test]
fn a_test_says_what_a_player_would() {
    let tell = |event: &str, total: u8| format!("test doing [Tell(label: \"Rain\", event: {event})] shows [\"{total}\"]\n");
    app_passes(
        &[
            FILM.to_string(),
            "test Front(Try()).read() == [\"Rain: stopped\", \"Sun: playing\", \"0\"]\ntest doing [Tell(label: \"Rain\", event: Started)] shows [\"Rain: playing\", \"3\"]\n".into(),
            tell("Ready(Some(180.seconds))", 1),
            tell("Ready(None)", 2),
            tell("Stopped", 4),
            tell("Reached(72.seconds)", 5),
            tell("Waiting", 7),
            tell("Ended", 8),
            tell("Failed(\"gone\")", 9),
            "test doing [] shows [\"0\"]\n".into(),
        ]
        .concat(),
    );
    let found = app_problems(&format!("{FILM}test doing [Tell(label: \"Run\", event: Started)] shows [\"3\"]\n"));
    assert!(found.contains("no video here is called Run"), "{found}");
}

// @spec MEDIA-002
#[test]
fn captions_are_left_out_on_purpose() {
    let of = |inputs: &str| app_problems(&format!("action heard(_: Played) {{ total += 1 }}\nview Front(_: Try) {{ Video({inputs}) }}"));
    has(&of("label: \"a\", from: At(\"a\"), playing: true, at: 0.seconds, volume: 1, tell: heard"), "7: Video needs a value for captions. A film without them says captions: None");
    has(&of("from: At(\"a\"), playing: true, at: 0.seconds, volume: 1, captions: None, tell: heard"), "7: Video needs a value for label");
}

// @spec MEDIA-007
#[test]
fn a_screen_is_given_the_network_it_may_use() {
    app_passes(
        "view Front(_: Try) { Words(\"Hi\") }
fn main(screen: system.Screen, net: system.Network) {
  screen.run(Front, net: net.only(\"films.example.com\"))
}
test doing [] shows [\"Hi\"]
",
    );
    let found = app_problems("view Front(_: Try) { Words(\"Hi\") }\nfn main(screen: system.Screen, clock: system.Clock) { screen.run(Front, net: clock) }");
    assert!(found.contains("run needs a system.Network for net, but got a system.Clock"), "{found}");
}
