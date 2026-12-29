goal Catch "Catch falling drops in a bucket: a small game that runs frame by frame."
  rule same_run "The same frames always give the same round."
  rule in_court "The bucket never leaves the court."
  rule best_kept "The best score changes when a round ends, and only then."
  choice round_in_view "A round lives in the view and is gone when the window closes. The app's state lost: it would be saved sixty times a second."
  choice no_dice "Where the next drop starts is worked out from the score. Real chance lost: an action cannot roll dice, and a round could not be played again the same way."

app Catch for Catch
  state best: Int = 0

type Round {
  bucket: Decimal
  drop_across: Decimal
  drop_down: Decimal
  caught: Int
  over: Bool
}

const court = Size(wide: 100, tall: 100)
const bucket_wide = 20
const bucket_speed = 80
const fall_speed = 40

const fresh = Round(
  bucket: 40,
  drop_across: 50,
  drop_down: 0,
  caught: 0,
  over: false,
)

const nothing_held: Set<Key> = Set([])
const right_held = Set([ArrowRight])
const wet = [Fill(Accent)]
const tin = [Fill(Ink)]

action record(score: Int)
  keeps best_kept
{
  if score > best { best = score }
}

fn push(held: Set<Key>) -> Int {
  if held.contains(ArrowLeft) and not held.contains(ArrowRight) {
    -1
  } else if held.contains(ArrowRight) and not held.contains(ArrowLeft) {
    1
  } else {
    0
  }
}

fn slid(from: Decimal, by: Decimal) -> Decimal
  keeps in_court
{
  const most = court.wide - bucket_wide
  const place = from + by
  if place < 0 { 0 } else if place > most { most } else { place }
}
test in_court: slid(from: 70, by: 40) == 80
test in_court: slid(from: 5, by: -40) == 0

fn caught_by(bucket: Decimal, drop: Decimal) -> Bool {
  drop >= bucket and drop <= bucket + bucket_wide
}

fn next_drop(caught: Int) -> Decimal
  keeps no_dice
{
  (caught * 37 + 30).remainder(90) + 5
}
test next_drop(1) == 72

fn stepped(round: Round, tick: Tick) -> Round
  keeps same_run, in_court
{
  if round.over { return round }
  const seconds = tick.passed.in_seconds()
  const reach = push(tick.held) * bucket_speed * seconds
  const bucket = slid(from: round.bucket, by: reach)
  const fallen = round.drop_down + fall_speed * seconds
  if fallen < court.tall { return round.copy(bucket, drop_down: fallen) }
  if not caught_by(bucket, drop: round.drop_across) {
    return round.copy(bucket, over: true)
  }
  const caught = round.caught + 1
  Round(
    bucket,
    drop_across: next_drop(caught),
    drop_down: 0,
    caught,
    over: false,
  )
}

fn half_second(held: Set<Key>) -> Tick {
  Tick(passed: 500.milliseconds, held, pressed: [], pointer: None)
}

fn played(ticks: Int, held: Set<Key>) -> Round {
  var round = fresh
  for _ in 1 to ticks { round = stepped(round, tick: half_second(held)) }
  round
}
test played(ticks: 1, held: right_held) == fresh.copy(bucket: 80, drop_down: 20)
test in_court: played(ticks: 2, held: right_held).bucket == 80
test played(ticks: 5, held: nothing_held).caught == 1
test played(ticks: 5, held: nothing_held).drop_across == 72
test played(ticks: 5, held: right_held).over
test same_run: played(ticks: 9, held: right_held) == played(
  ticks: 5,
  held: right_held,
)

fn scene(round: Round, room: Size) -> List<Shape> {
  const across = room.wide / court.wide
  const down = room.tall / court.tall
  const drop = Oval(
    left: round.drop_across * across - 4,
    top: round.drop_down * down - 4,
    wide: 8,
    tall: 8,
  )
  const bucket = Box(
    left: round.bucket * across,
    top: room.tall - 10,
    wide: bucket_wide * across,
    tall: 10,
  )
  [
    Part(label: "Drop", shapes: [Painted(look: wet, shapes: [drop])]),
    Part(label: "Bucket", shapes: [Painted(look: tin, shapes: [bucket])]),
  ]
}
test scene(round: fresh, room: Size(wide: 200, tall: 200)).count == 2

view Front(game: Catch) {
  Page(title: "Catch") {
    Court(top_score: game.best, done: record)
  }
}
test Front(Catch()).read() == [
  "Catch",
  "Caught: 0",
  "Best: 0",
  "Court",
  "Drop",
  "Bucket",
]

view Court(top_score: Int, done: fn(Int) -> Action)
  keeps round_in_view, best_kept
{
  state round: Round = fresh
  action advance(tick: Tick) -> Option<Action> {
    const later = stepped(round, tick)
    const ended = later.over and not round.over
    round = later
    if ended { Some(done(later.caught)) } else { None }
  }
  action again() { round = fresh }
  Column(gap: Small) {
    Readout(label: "Caught", words: "{round.caught}")
    Readout(label: "Best", words: "{top_score}")
    Drawing(
      label: "Court",
      draw: fn(room) { scene(round, room) },
      frame: Some(advance),
      look: [Height(300)],
    )
    if round.over { Button(label: "Play again", press: again(), tone: Strong) }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Frames(count: 160, held: nothing_held)] shows [
  "Caught: 1",
  "Best: 0",
]
test best_kept: doing [Frames(count: 320, held: nothing_held)] shows [
  "Caught: 1",
  "Best: 1",
  "Play again",
]
test round_in_view: doing [
  Frames(count: 320, held: nothing_held),
  Press("Play again"),
] shows ["Caught: 0", "Best: 1"]
