---
title: Video and sound
summary: The Video and Sound elements, the events a player reports, captions, your own controls, fetching through a Network, and testing a player with Tell.
---

`Video` plays a film and `Sound` plays a sound. Both use the player of the system the app runs on, and Lidra decodes nothing itself. Your view says what should be happening: play or stop, where in the film, how loud, which captions. The player does it and reports what actually happens.

The player owns the clock, because only it knows which picture is on the screen. The view holds what the person asked for. This is the same rule as for a [`Field`](elements.md#field): the element owns what moves fast and tells the program, and the program's value replaces the element's only when it says something different.

## A player

```lidra
view Video(label: Text, from: Source, playing: Bool, at: Duration, volume: Decimal, captions: Option<Captions>, tell: fn(Played) -> Action, controls: Controls = Ours, look: List<Trait> = [])
```

| Input | Meaning |
| --- | --- |
| `label` | What the film is. Required, as for a picture |
| `from` | `Packed(file)` for a film packed into the program, or `At(address)` for one on the network |
| `playing` | Whether the program wants it to play |
| `at` | Where the program wants it to be, a `Duration` from the start |
| `volume` | From 0, silent, to 1, full. Values outside are held to that range |
| `captions` | `Some(Captions(from:, language:))` or `None`. It has no default |
| `tell` | A function from a `Played` event to an action |
| `controls` | `Ours`, the default, shows the film alone. `Standard` shows the player's own controls |

The file `film.lid` plays one film with controls of its own, shows the time, and remembers where the film stopped:

```lidra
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

fn main(screen: system.Screen, network: system.Network) {
  screen.run(Front, net: network.only("films.example.com"))
}
```

`lidra check` accepts it for the places that have a player:

```console
$ lidra check film.lid
OK: 1 app, 2 functions, 5 actions, 2 views, 8 tests (8 run)
Layers: page yes. terminal no: Video (film.lid:65), Sound (film.lid:92). window yes. phone no: Video (film.lid:65), Sound (film.lid:92). native window no: Video (film.lid:65), Sound (film.lid:92).
native: yes. page: yes. wasm: no, it has a Screen and 1 more. phone: no, it does not list phone (film.lid:1).
```

## What the player reports

`tell` is given a `Played` each time something happens in the player:

```lidra
type Played = Ready(length: Option<Duration>) | Started | Stopped | Reached(place: Duration) | Waiting | Ended | Failed(why: Text)
```

| Event | When |
| --- | --- |
| `Ready(length)` | The player knows how long the film is. A live stream has no length: `Ready(None)` |
| `Started` | Playing began, whoever caused it |
| `Stopped` | Playing stopped, whoever caused it, or the system refused to start it |
| `Reached(place)` | Where the player is, a few times a second while it plays, and after each jump |
| `Waiting` | It has run out of film and is fetching more |
| `Ended` | It played to the end |
| `Failed(why)` | The film could not be fetched or played. `why` is a sentence to show |

The `heard` action in the example shows the usual way to handle each.

**Follow `Started` and `Stopped`.** The person may stop the film with a key on their keyboard or headset, and a browser may refuse to start a film with sound that the person did not ask for. In both cases the player sends `Stopped`. Setting `playing` from these events keeps the button true to the player. Starting from a press is always allowed by a browser.

**Keep the place in the view.** `Reached` arrives several times a second. The example keeps it in the [view's own state](view-state.md), so nothing is saved for it. The app hears only when the film stops, through `left`, and that is what it remembers for next time.

**Moving the film is changing `at`.** There is no call to seek. The player moves only when the view's `at` differs from the last place the player reported and the program has handled. `Back 10 seconds` subtracts ten seconds, and the film jumps there, even if the player reported a newer place between the press and the program's answer.

:::why
A position kept by the app and moved by a timer drifts away from the picture, and every tick would be saved. A `seek` call would be a second way to change the screen besides giving values. Treating `at` as a value the player owns, replaced when the program says otherwise, needs no new rule.
:::

## Captions

```lidra
type Captions {
  from: Source
  language: Text
}
```

`captions` names one track: a WebVTT file, packed or fetched, and its language as a tag such as `"en"`. The system draws the words over the film, with the size and colors the person has set for captions.

`captions` must be written, even when there are none. Leaving it out is refused, so a film without captions is a decision someone made:

```lidra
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
```

```console
$ lidra check nowords.lid
nowords.lid:8:5: Video needs a value for captions. A film without them says captions: None
      Video(
      ^
  app Nowords: Play a film.
...
```

A film with several tracks gives the one to show. The example switches between its track and `None` with a `Toggle`.

## Controls

With `controls: Ours`, the default, the player shows the film and nothing else. Your controls are ordinary elements: a `Button` to play, a [`Slider`](elements.md#slider) to move through the film, a `Toggle` for captions. They change the view's state, and the `Video` is given the new values.

`controls: Standard` asks for the system's own controls. The events arrive the same way, so `playing` and `at` still follow what the person does there.

## Sound

```lidra
view Sound(from: Source, playing: Bool, volume: Decimal = 1, again: Bool = false, tell: Option<fn(Played) -> Action> = None)
```

A `Sound` is the same player with nothing to see. It has no label and no look, and `read()` gives nothing for it.

| Input | Meaning |
| --- | --- |
| `from` | Where the sound is |
| `playing` | Whether it should be playing |
| `volume` | From 0 to 1 |
| `again` | Whether it starts over when it ends |
| `tell` | Given each `Played` event, if you want them. Without it the player sends none |

A sound is an element so that it belongs to a place on the screen. Music for a page is a `Sound` in that page, and it stops when the page is no longer shown.

**A short sound is an element that appears.** When a `Sound` with `playing: true` is first shown, it plays once from its start. The example plays a blip each time the film starts:

```lidra
  if playing { Sound(from: Packed(blip), playing: true) }
```

For a sound at each of several events, show one `Sound` for each, keyed by the event:

```lidra
view Front(game: Hits) {
  Page(title: "Hits") {
    Button(label: "Hit", press: hit())
    Words("{game.hits.count} hits")
    for id in game.hits keyed id { Sound(from: Packed(blip), playing: true) }
  }
}
```

:::why
An action reaches nothing outside the program, so there is no `play(sound)` to call from one. A sound that follows from what is shown also means that replaying a run's actions is silent unless the views are shown.
:::

## Where films and sounds come from

`from` is a `Source`, as for a [`Picture`](elements.md#picture):

| Source | Is |
| --- | --- |
| `Packed(file)` | A file named by `import rain from file "rain.mp4"`. It is packed into the program, and a missing file fails the build |
| `At(address)` | A file or a stream on the network |

A source named with `At` is fetched only through the `system.Network` given to `screen.run` as `net:`, and only at the addresses that network allows. The example hands on a network narrowed to one host:

```lidra
fn main(screen: system.Screen, network: system.Network) {
  screen.run(Front, net: network.only("films.example.com"))
}
```

With no `net`, nothing is fetched and the player sends `Failed`. So the first line of `main` still lists everything the program can reach, and the film cannot be used to reach anything else. `net` takes a `system.Network` and no other access:

```text
nowords.lid:20:26: run needs a system.Network for net, but got a system.Files
```

Which kinds of file and stream play is the system's matter. `Failed` says when one does not.

## Testing a player

A mock screen plays nothing and sends no event of its own. `read()` gives a `Video` as `label: playing` or `label: stopped`, by the view's `playing`. The step `Tell(label:, event:)` stands in for the player: it runs the action that the `tell` of the one `Video` with that label gives for the event.

```lidra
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

```

`Tell` finds a `Video` by its label. A `Sound` has no label, so a test cannot send it events. Test the action its `tell` gives directly, or the state that decides whether the `Sound` is shown.

## Where they play

`Video` and `Sound` are substance: a place without a player cannot show them, and `lidra check` says so.

| Place | `Video` and `Sound` |
| --- | --- |
| `page` | The browser's player. A film with sound starts only after the person has pressed something |
| `window` | The web view's player. Films and sounds may start by themselves |
| `terminal`, `phone`, `native window` | Not in Lidra 0.2.0. `check` reports `no` for the place |

An app whose app line lists such a place is refused:

```text
nowords.lid:8:5: Video cannot be shown on terminal, which this app says it runs on
```

## Common mistakes

| Mistake | What happens |
| --- | --- |
| Leaving `captions` out | "Video needs a value for captions. A film without them says captions: None" |
| Setting `playing = true` on a press and ignoring `Stopped` | The button says `Pause` while nothing plays, when the system refused to start |
| Keeping `at` in the app's state | `save` runs several times a second while the film plays |
| `At(address)` with no `net:` in `screen.run` | Nothing is fetched, and the player sends `Failed` |
| Listing `terminal` or `phone` for an app with a `Video` | The checker refuses the app and names the line |

## See also

- [Elements](elements.md#video), for `Video` and `Sound` among the other elements
- [A view's own state](view-state.md), where the place in a film belongs
- [Network](../library/network.md), for `only` and what a `system.Network` allows
- [Access](../guide/access.md)
- [Testing a screen](testing.md), for `Tell`
- Next: [Drag, files and keys](input.md)
