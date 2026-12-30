goal Slide "Slide a block along a track with the arrow keys and count the trips."
  rule on_track "The block never leaves the track."
  rule trips_kept "A trip counts when the block reaches the right end, and only then."
  choice block_in_view "Where the block is lives in the view. The app's state lost: it would be saved at every frame."

app Slide for Slide
  state trips: Int = 0

action arrived()
  keeps trips_kept
{
  trips += 1
}

const track = 100
const speed = 60
const right_held = Set([ArrowRight])
const left_held = Set([ArrowLeft])

fn moved(from: Decimal, tick: Tick) -> Decimal
  keeps on_track
{
  const push = if tick.held.contains(ArrowRight) {
    1
  } else if tick.held.contains(ArrowLeft) {
    -1
  } else {
    0
  }
  (from + push * speed * tick.passed.in_seconds()).within(low: 0, high: track)
}
test on_track: moved(
  from: 90,
  tick: Tick(passed: 1.seconds, held: right_held, pressed: [], pointer: None),
) == 100
test on_track: moved(
  from: 10,
  tick: Tick(passed: 1.seconds, held: left_held, pressed: [], pointer: None),
) == 0

fn scene(at: Decimal, room: Size) -> List<Shape> {
  const wide = room.wide / 10
  [
    Painted(
      look: [Fill(Well)],
      shapes: [Box(left: 0, top: room.tall / 2 - 2, wide: room.wide, tall: 4)],
    ),
    Part(
      label: "Block",
      shapes: [Painted(
        look: [Fill(Accent), Corner(4)],
        shapes: [Box(
          left: (room.wide - wide) * at / track,
          top: 0,
          wide,
          tall: room.tall,
        )],
      )],
    ),
  ]
}

view Track(done: fn() -> Action)
  keeps block_in_view, trips_kept
{
  state at: Decimal = 0
  action advance(tick: Tick) -> Option<Action> {
    const next = moved(from: at, tick)
    const ended = next == track and at < track
    at = if ended { 0 } else { next }
    if ended { Some(done()) } else { None }
  }
  Drawing(
    label: "Track",
    draw: fn(room) { scene(at, room) },
    frame: Some(advance),
    look: [Height(40)],
  )
  Readout(label: "At", words: "{at.round(0)}")
}

view Front(slide: Slide) {
  Page(title: "Slide") {
    Column(gap: Small) {
      Track(done: arrived)
      Readout(label: "Trips", words: "{slide.trips}")
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Frames(count: 60, held: right_held)] shows ["At: 60", "Trips: 0"]
test trips_kept: doing [Frames(count: 100, held: right_held)] shows [
  "At: 0",
  "Trips: 1",
]
test doing [
  Frames(count: 30, held: right_held),
  Frames(count: 60, held: left_held),
] shows ["At: 0", "Trips: 0"]
