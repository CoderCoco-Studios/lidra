goal Photos "Count the photos that someone hands over."

app Photos for Photos on native window, page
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

fn main(screen: Screen) { screen.run(Front) }
