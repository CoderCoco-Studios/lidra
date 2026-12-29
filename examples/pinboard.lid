goal Pinboard "Notes on a board: new ones slide in, old ones slide out, and each can be moved by hand."
  rule stays_put "A note stays where it was dropped."
  rule on_board "A note cannot be dropped outside the board."
  rule gone_at_once "An unpinned note cannot be read or pressed while it slides away."
  choice calm_fades "With less motion asked for, rows fade and do not slide. No motion at all lost: a row that vanishes is easy to miss."

app Pinboard for Pinboard
  state notes: List<Note> = []
  state made: Int = 0

type NoteId: Int "Tells one note from the others."

type Note {
  id: NoteId
  words: Text
  across: Decimal
  down: Decimal
}

const board = Size(wide: 600, tall: 400)
const paper = Size(wide: 120, tall: 80)

const board_look = [Fill(Well), Width(600), Height(400), Corner(8)]

const paper_look = [
  Fill(Tint(light: 0xFFF3B0, dark: 0x5C4B00)),
  Width(120),
  Height(80),
  Pad(Small),
  Corner(4),
  Shade(Soft),
]

const row_look = [
  Moves(Spring(bounce: 0.2)),
  Entering([Fade(0), Shift(across: -24, down: 0)]),
  Leaving([Fade(0), Shift(across: 24, down: 0)]),
  Calm([Moves(Timed(over: 150.milliseconds, curve: Linear))]),
]

error NoWords "Write the note first."

action pin(words: Text) fails NoWords {
  if words.words().is_empty() { fail NoWords }
  made += 1
  notes = notes.add(Note(id: NoteId(made), words, across: 0, down: 0))
}

action unpin(id: NoteId) {
  notes = notes.filter(fn(note) { note.id != id })
}

action moved(id: NoteId, let_go: Drop)
  keeps stays_put, on_board
{
  for position, note in notes {
    if note.id == id { notes[position] = dropped(note, let_go) }
  }
}

fn dropped(note: Note, let_go: Drop) -> Note
  keeps on_board
{
  const far_across = board.wide - paper.wide
  const far_down = board.tall - paper.tall
  note.copy(
    across: kept_in(place: note.across + let_go.across, most: far_across),
    down: kept_in(place: note.down + let_go.down, most: far_down),
  )
}

fn kept_in(place: Decimal, most: Decimal) -> Decimal {
  if place < 0 { 0 } else if place > most { most } else { place }
}
test on_board: kept_in(place: -5, most: 480) == 0
test on_board: kept_in(place: 900, most: 480) == 480

fn placed(note: Note) -> List<Trait> {
  [
    Like(paper_look),
    Shift(across: note.across, down: note.down),
    Moves(Spring(bounce: 0.3)),
    Dragged([Scale(1.05), Shade(Lifted)]),
  ]
}

fn flick(across: Decimal, down: Decimal) -> Drop {
  Drop(across, down, speed_across: 0, speed_down: 0, onto: None)
}

view Front(pins: Pinboard) {
  Page(title: "Pinboard") {
    Column(gap: Medium) {
      NoteWriter(send: pin)
      Stack(look: board_look) {
        for note in pins.notes keyed note.id { Pinned(note) }
      }
      Column(gap: Small) {
        for note in pins.notes keyed note.id { NoteRow(note) }
      }
    }
  }
}

view NoteWriter(send: fn(Text) -> Action) {
  state draft: Text = ""
  action typed(letters: Text) { draft = letters }
  action submit() -> Action {
    const sent = send(draft)
    draft = ""
    sent
  }
  Row(gap: Small, align: Middle) {
    Field(
      label: "New note",
      text: draft,
      change: Some(typed),
      enter: Some(submit()),
    )
    Button(label: "Pin", press: submit(), tone: Strong)
  }
}

view Pinned(note: Note) {
  Drag(
    label: "Note {note.id.value}",
    along: Both,
    drop: fn(let_go) { moved(id: note.id, let_go) },
    look: placed(note),
  ) {
    Words(note.words)
  }
}

view NoteRow(note: Note)
  keeps gone_at_once, calm_fades
{
  Row(gap: Small, align: Middle, look: row_look) {
    Words(note.words)
    Button(
      label: "Unpin note {note.id.value}",
      press: unpin(note.id),
      tone: Quiet,
    )
  }
}

fn main(screen: Screen) { screen.run(Front) }

test stays_put: after [
  pin("Call Sam"),
  moved(id: NoteId(1), let_go: flick(across: 50, down: 30)),
] notes == [Note(id: NoteId(1), words: "Call Sam", across: 50, down: 30)]
test on_board: after [
  pin("Call Sam"),
  moved(id: NoteId(1), let_go: flick(across: 900, down: -20)),
] notes == [Note(id: NoteId(1), words: "Call Sam", across: 480, down: 0)]
test on_board: after [
  pin("Call Sam"),
  moved(id: NoteId(1), let_go: flick(across: -20, down: 900)),
] notes == [Note(id: NoteId(1), words: "Call Sam", across: 0, down: 320)]
test stays_put: doing [
  Type(into: "New note", text: "Call Sam"),
  Press("Pin"),
  LetGo(label: "Note 1", across: 50, down: 30, onto: None),
] shows ["Call Sam", "Unpin note 1", "New note:"]
test gone_at_once {
  const steps = [
    Type(into: "New note", text: "Call Sam"),
    Enter("New note"),
    Press("Unpin note 1"),
  ]
  const screen = Screen.mock(steps)
  screen.run(Front)
  not screen.read().contains("Call Sam")
}
