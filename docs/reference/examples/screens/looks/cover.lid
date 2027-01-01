app Cover "Show a title over a picture."
  state title: Text = "Autumn"

import leaf from file "leaf.png"

view Front(cover: Cover) {
  Page(title: "Cover") {
    Stack(look: [Width(240), Height(120)]) {
      Picture(label: "A leaf", from: Packed(leaf))
      Words(
        cover.title,
        look: [Placed(across: Start, down: End), Pad(Small), Fill(Panel)],
      )
    }
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
