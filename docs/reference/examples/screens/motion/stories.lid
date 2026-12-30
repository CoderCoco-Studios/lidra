goal Stories "Read a list of stories under a heading that shrinks."

app Stories for Stories
  state unread: Int = 3

action read_one() {
  if unread > 0 { unread -= 1 }
}

const heading = [
  Letter(Huge),
  Stick(Top),
  Fill(Paper),
  Tied(to: "Stories", from: 0, end: 160, look: [Letter(Medium), Shade(Soft)]),
]

const pulse = [
  Fill(Alert),
  Pad(Tiny),
  Corner(8),
  Stages(
    stages: [
      Stage(look: [Scale(1.2)], how: Timed(over: 0.3.seconds, curve: EaseOut)),
      Stage(look: [], how: Spring(bounce: 0.3)),
    ],
    again: Forever,
  ),
]

view Front(stories: Stories) {
  Page(title: "Stories") {
    Words("Stories", look: heading)
    if stories.unread > 0 { Words("{stories.unread} unread", look: pulse) }
    Column(gap: Medium) {
      for at in 1 to 30 keyed at {
        Button(label: "Story {at}", press: read_one(), tone: Quiet)
      }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test doing [Press("Story 1")] shows ["2 unread"]
