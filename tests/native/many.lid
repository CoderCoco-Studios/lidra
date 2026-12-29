goal Try "Show each kind of element."

app Try for Try on phone
  state said: Text = "nothing"
  state open: Text = ""
  state on: Bool = false
  state size: Decimal = 3
  state note: Text = ""

error Not(why: Text) "This is not allowed: {why}."

action say(words: Text) { said = words }
action show(what: Text) { open = what }
action flip() { on = not on }
action sized(value: Decimal) { size = value }
action typed(words: Text) { note = words }
action refuse() fails Not { fail Not(why: "never") }

fn bars(room: Size) -> List<Shape> {
  [
    Painted(look: [Fill(Accent)], shapes: [Spot(label: "One", press: say("one"), shapes: [Box(left: 0, top: 0, wide: 60, tall: 60)])]),
    Painted(look: [Fill(Alert), Shift(across: 80, down: 0)], shapes: [Spot(label: "Two", press: say("two"), shapes: [Oval(left: 0, top: 0, wide: 60, tall: 60)])]),
    Letters(words: "Bars", place: Point(across: room.wide, down: 40), anchor: End),
  ]
}

view Front(it: Try) {
  Page(title: "Many", back: Some(say("back"))) {
    Words("said {it.said}", look: [Fill(Tint(light: 0x224466, dark: 0x224466)), Pad(Small), Corner(8), Letter(Large)])
    Prose([Plain("Read "), Styled(words: "this", look: [Weight(Bold)]), Plain(" & "), Link(words: "that", press: say("link"))])
    Row(gap: Small, align: Middle) {
      Toggle(label: "Light", on: it.on, press: flip())
      Button(label: "Refuse", press: refuse(), tone: Danger)
      Menu(label: "More") {
        Button(label: "First", press: say("first"))
        Button(label: "Second", press: say("second"))
      }
    }
    Slider(label: "Size", value: it.size, most: 10, change: sized)
    Progress(label: "Done", part: Some(0.4))
    Field(label: "Note", text: it.note, change: Some(typed), enter: Some(say("entered {it.note}")))
    Grid(columns: [Share(1), Share(1)], gap: Small) {
      Tile(label: "Card", press: say("card")) { Words("On a card") }
      Tile(label: "Pick", press: flip(), selected: Some(it.on)) { Words(if it.on { "Picked" } else { "Not picked" }) }
    }
    Stack(align: Middle, look: [Height(60), Fill(Well), Corner(12)]) {
      Words("middle")
      Words("badge", look: [Placed(across: End, down: Start), Fill(Alert), Pad(Tiny)])
    }
    Drawing(label: "Chart", draw: bars, look: [Height(70)])
    Row(gap: Small) {
      Popup(shows: Words("popped"), open: it.open == "pop", close: show("")) { Button(label: "Pop", press: show("pop")) }
      Button(label: "Ask", press: show("ask"))
      Button(label: "Filled", press: say("filled"), look: [Fill(Accent), Corner(20), Pad(Medium)])
    }
    Scroll(look: [Height(80)]) { Column { for at in 1 to 20 keyed at { Words("row {at}") } } }
    Words("bar", look: [Pinned(Bottom), Fill(Panel), Pad(Medium)])
    if it.open == "ask" {
      Sheet(title: "Sure?", close: Some(show(""))) { Words("It cannot be undone.")
 Button(label: "Yes", press: say("yes")) }
    }
  }
}

fn main(screen: Screen) { screen.run(Front) }
