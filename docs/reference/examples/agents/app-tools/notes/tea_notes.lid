module TeaNotes "Let an AI app read the tea notes, and nothing else on the disk."

fn note(files: system.Files, name: Text) -> Text fails NoSuchFile, FileError {
  try files.read_text("{name}.txt")
}
test note(
  files: system.Files.mock(["green.txt": "Two minutes."]),
  name: "green",
) == "Two minutes."

fn minutes(grams: Int, strong: Bool = false) -> Int {
  if strong { grams + 2 } else { grams }
}
test minutes(3) == 3

fn main(agents: system.Agents, files: system.Files) {
  const notes = files.inside("notes")
  agents.serve(tools: [
    Tool(
      do: fn(name: Text) { try note(files: notes, name) },
      name: "note",
      why: "Read one of the tea notes.",
    ),
    Tool(do: minutes, why: "Say how long to steep some grams of tea."),
  ])
}

test asking [note("black"), minutes(3), minutes(grams: 3, strong: true)] shows [
  "There is no file called black.txt.",
  "3",
  "5",
]
