goal Studio "Keep the list of people in a studio."

app Studio for Studio
  state names: List<Name> = [
    Name(id: 1, text: "Ada", role: Lead),
    Name(id: 2, text: "Grace", role: Guest),
  ]
  state chosen: Option<Int> = None

type Role = Lead | Member | Guest

type Name {
  id: Int
  text: Text
  role: Role
}

action choose(id: Int) { chosen = Some(id) }

view Front(studio: Studio) {
  const count = studio.names.count
  Page(title: "Studio") {
    Column(gap: Small) {
      Words("{count} people")
      for name in studio.names keyed name.id {
        Row(gap: Small) {
          Button(label: name.text, press: choose(name.id))
          match name.role {
            Lead => Words("leads", tone: Strong)
            Member => Words("member")
            Guest => Words("guest", tone: Quiet)
          }
          if studio.chosen == Some(name.id) { Words("chosen") }
        }
      }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }

test Front(Studio()).read() == [
  "Studio",
  "2 people",
  "Ada",
  "leads",
  "Grace",
  "guest",
]
test doing [Press("Grace")] shows ["chosen"]
