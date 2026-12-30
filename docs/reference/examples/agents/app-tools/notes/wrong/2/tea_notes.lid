goal TeaNotes "Let an AI app read the tea notes, and nothing else on the disk."

module TeaNotes for TeaNotes

fn note(files: Files, name: Text) -> Text fails NoSuchFile, FileError {
  try files.read_text("{name}.txt")
}
test note(
  files: Files.mock(["green.txt": "Two minutes."]),
  name: "green",
) == "Two minutes."

fn minutes(grams: Int, strong: Bool = false) -> Int {
  if strong { grams + 2 } else { grams }
}
test minutes(3) == 3

fn main(agents: Agents) {
  agents.serve(tools: [
    Tool(do: minutes, why: "One."),
    Tool(
      do: fn(grams: Int) { grams },
      name: "minutes",
      why: "Two.",
    ),
  ])
}
