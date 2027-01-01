---
prefix: MEDIA
---
# Video and sound

Status: approved by the owner.

## Context and Design Philosophy

Video and sound are played by the platform's own player, which a
[layer](../layers/layers-design.md) wraps. Lidra decodes nothing. The player owns
the clock, because only it knows which picture is on the screen. The program
holds what the person asked for: play or stop, where, how loud, which captions.

A [view](../screens/screens-design.md) shows a player as it shows a field. The
element owns what moves fast and tells the program. The program's value replaces
the player's only when it says something different.

## A player

```
Video(
  label: film.title,
  from: At(film.address),
  playing,
  at,
  volume,
  captions: if worded { Some(film.words) } else { None },
  tell: heard,
)
```

| Input | Is |
|---|---|
| `label` | Required, as for a picture |
| `from` | `Packed(file)` or `At(address)` |
| `playing` | Whether the program wants it to play |
| `at` | Where the program wants it to be |
| `volume` | From 0 to 1 |
| `captions` | The track to show, or `None`. It must be given, so leaving captions out is a decision someone made |
| `tell` | A function from a `Played` to an `Action` |

`Played` is one of:

| Event | When |
|---|---|
| `Ready(length)` | The player knows how long the film is |
| `Started`, `Stopped` | Playing began or ended, whoever caused it |
| `Reached(place)` | Where the player is, a few times a second while playing |
| `Waiting` | It has run out of film and is fetching more |
| `Ended` | It played to the end |
| `Failed(why)` | The film could not be fetched or played |

**Where it is.** The player sends `Reached` a few times a second; browsers do so
between 4 and 66 times [R1]. A view that shows the time keeps `at` in its own
memory, so nothing is saved for it. The player is moved only when the view's `at`
differs from what the player last sent. "Back ten seconds" is `at = at - 10
seconds`, and the film jumps, even if the player sent where it was between the
press and the program's answer. An app that resumes a film tomorrow hears where it
was when the film stops, not at every tick.

**When the platform says no.** A platform may refuse to start sound the person
did not ask for [R2]. The player then sends `Stopped`, and the program's action
sets `playing` to false, so the button shows the truth. Starting from a press is
always allowed.

**Controls.** A program's own controls are ordinary elements: a `Button`, a
`Slider`, a `Toggle`. `controls: Standard` asks for the platform's instead.

**Captions.** `Captions(from:, language:)` names a WebVTT file [R3], packed or
fetched. The platform draws the words, with the size and colors the person has
set for captions on that system. A film may offer several tracks; the view gives
the one to show.

**Streams.** `At(address)` may be a stream. Which kinds play is the platform's
matter, and `Failed` says when one does not. A live stream sends `Ready` with no
length.

## Sound

`Sound(from:, playing:, volume:, again:, tell:)` is the same player with nothing
to see and no label. It is an element so that it belongs to a place: music for a
page stops when the page goes.

A short sound is an element that appears. It plays once, from the start, when its
line is first shown:

```
for hit in round.hits keyed hit.id { Sound(from: Packed(blip), playing: true) }
```

So a sound needs no call from an action, and replaying a run's actions stays
silent unless the views are shown.

## Reaching out

| Reach | How it is given |
|---|---|
| A film or sound on the network | The layer fetches it only through a `system.Network` handed to `screen.run(net:)`. Without one, the player sends `Failed` |
| The camera or the microphone | A `device` line under the import of the view that uses it, as in [brought](../brought/brought-design.md) |

One line of `main` still says everything that Lidra's own players can reach.

## What plays where

| | Mock screen | Page in a browser | Other layers |
|---|---|---|---|
| `Video`, `Sound` | Nothing plays. Steps send the events | The browser's player | The system's player |
| Captions | Nothing drawn | Drawn by the browser | Drawn by the system |

On a layer with no player, the label is shown in its place, and the checker says
so beforehand.

## Tests

`read()` gives a player as `label: playing` or `label: stopped`. The step
`Tell(label:, event:)` sends what a player would:

```
test doing [
  Press("Play"),
  Tell(label: "Rain", event: Reached(72.seconds)),
] shows ["1:12 of 3:00"]
```

## Phases

Phase 3 builds `Video`, `Sound`, `Played`, captions as an input, and the `Tell`
step. Phase 4 plays them in the first layer. Phase 10 adds the other layers' players,
and playing on while the window is hidden.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| The clock | The player's | A position in the app, moved by a timer | It drifts from the picture, and every tick would be saved |
| Moving the film | A value the player owns, replaced when the program says otherwise | A `seek` call | A view gives values and calls nothing. The rule is the field's |
| Captions | A required input, drawn by the platform | Words the program draws from the position | A few ticks a second are too coarse, and the person's caption settings would be lost |
| A short sound | An element that appears | `play(sound)` in an action | An action reaches nothing outside, and replay would make noise |
| Fetching | Through a `system.Network` given to the screen | The layer fetches any address | `main` would no longer list what the program reaches |
| The camera | A package's view | A view in the standard library | Few programs need one, and a package can bring one for any device |
| Decoding | The platform | A Lidra library | Hardware decoders and licences belong to the platform |

## Open Questions & Future Decisions

### Deferred
1. Showing a picture that the program holds as `Bytes`, such as one just taken:
   `Picture(from: Held(picture))`. Proposed, with `Held(bytes)` as a third `Source`.
2. Full screen and picture in picture, as values the player owns.
3. Controls on a lock screen or a headset.
4. Mixing, effects and sound made by code.
5. Films that need a licence key.

## References

- R1: https://developer.mozilla.org/en-US/docs/Web/API/HTMLMediaElement/timeupdate_event
- R2: https://developer.mozilla.org/en-US/docs/Web/Media/Guides/Autoplay
- R3: https://developer.mozilla.org/en-US/docs/Web/API/WebVTT_API/Web_Video_Text_Tracks_Format
