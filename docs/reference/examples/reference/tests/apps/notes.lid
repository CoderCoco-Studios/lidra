app Notes "Keep short notes for a person or an agent."
  rule not_empty "An empty note is never kept."
  state notes: List<Text> = []

error Empty "A note needs some words."

action add(note: Text) fails Empty
  keeps not_empty
{
  if note.trimmed() == "" { fail Empty }
  notes = notes.add(note)
}

action clear() { notes = [] }

fn read(line: Text) -> Action { add(line) }

fn show(all: Notes) -> Text { "{all.notes.count} kept" }

fn main(
  terminal: system.Terminal,
  agents: system.Agents,
  settings: system.Settings,
) {
  if settings.words == ["mcp"] {
    agents.run(tools: [Tool(do: add, why: "Keep a note.")], show)
  } else {
    terminal.run(read, show)
  }
}

test after [add("Milk"), add("Tea")] notes == ["Milk", "Tea"]
test not_empty: after [add("Milk")] notes.count == 1
test typing ["Milk", "Tea"] shows ["1 kept", "2 kept"]
test asking [add("Milk"), clear()] shows [
  "1 kept",
  "There is no tool called clear, only add.",
]
