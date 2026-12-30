goal Album "Show a list of photos, and one photo at an address that can be shared."

app Album for Album
  state photos: List<Text> = ["sea", "hill"]
  state showing: Option<Text> = None

action show(name: Text) { showing = Some(name) }
action close() { showing = None }

action visit(address: Text) {
  showing = if photos.contains(address) { Some(address) } else { None }
}

view Front(album: Album) {
  match album.showing {
    None => Page(title: "Album") {
      for name in album.photos keyed name {
        Button(label: name, press: show(name))
      }
    }
    Some(name) => Page(title: name, back: Some(close()), address: Some(name)) {
      Words("A photo of the {name}.")
    }
  }
}

fn main(screen: Screen, terminal: Terminal) {
  screen.run(
    Front,
    opened: visit,
    record: fn(did) { terminal.print("{did.name} {Json.write(did.values)}") },
  )
}

test doing [Open("hill")] shows ["hill", "A photo of the hill."]
test doing [Press("sea"), Back] shows ["Album", "sea", "hill"]
