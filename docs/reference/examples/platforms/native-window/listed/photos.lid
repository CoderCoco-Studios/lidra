app Photos on native window, page "Count the photos that someone hands over."
  state count: Int = 0

action took(files: List<Given>) { count += files.count }

view Front(photos: Photos) {
  Page(title: "Photos") {
    Column(gap: Medium, look: [Fill(Panel), Blur(2)]) {
      Readout(label: "Photos", words: "{photos.count}")
      Picker(label: "Add photos", given: took)
    }
  }
}

fn main(screen: system.Screen) { screen.run(Front) }
