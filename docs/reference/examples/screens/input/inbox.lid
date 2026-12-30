goal Inbox "Collect files that a person hands over, and share a link to the list."
  rule only_given "The app holds only the files a person handed over."

app Inbox for Inbox on page, window, terminal
  state files: List<Text> = []
  state bytes: Int = 0
  state helped: Bool = false

action got(given: List<Given>)
  keeps only_given
{
  for file in given {
    files = files.add("{file.name} ({file.kind})")
    bytes += file.bytes.count
  }
}

action clear() {
  files = []
  bytes = 0
}

action help() { helped = not helped }

view Front(inbox: Inbox) {
  Page(title: "Inbox") {
    Column(gap: Medium) {
      Row(gap: Small) {
        Picker(label: "Add files", given: got, tone: Strong)
        Button(
          label: "Copy link",
          press: help(),
          copies: Some("https://inbox.example.com/list"),
        )
        Button(label: "Clear", press: clear(), tone: Quiet)
      }
      Landing(
        label: "Drop files here",
        given: Some(got),
        look: [Pad(Large), Edge(paint: Soft, wide: 1)],
      ) {
        Words("Drop files here, or paste them.")
      }
      for name in inbox.files keyed name { Words(name) }
      Words("{inbox.files.count} files, {inbox.bytes} bytes")
      if inbox.helped { Words("Ctrl+K clears the list.", tone: Quiet) }
    }
    Shortcut(
      label: "Clear the list",
      keys: [CommandKey, Character("k")],
      press: clear(),
    )
    Shortcut(label: "Help", keys: [Numbered(1)], press: help())
  }
}

fn main(screen: Screen) { screen.run(Front) }

test only_given: doing [Give(
  label: "Add files",
  files: [
    Given(name: "a.txt", kind: "text/plain", bytes: "hello".bytes),
    Given(name: "b.png", kind: "image/png", bytes: "12".bytes),
  ],
)] shows ["a.txt (text/plain)", "b.png (image/png)", "2 files, 7 bytes"]
test doing [
  Give(
    label: "Drop files here",
    files: [Given(name: "a.txt", kind: "text/plain", bytes: "hello".bytes)],
  ),
  Press("Clear"),
] shows ["0 files, 0 bytes"]
test doing [Press("Help")] shows ["Ctrl+K clears the list."]
