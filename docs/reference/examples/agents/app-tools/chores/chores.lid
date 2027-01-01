app Chores "Remember what has to be done at home, for a person and for their AI app."
  rule named "A chore has a name."
  rule person_clears "An agent cannot empty the list. A person does that."
  state open: List<Text> = []

error NoName "A chore needs a name."
error NotUnderstood "Type: add <chore>, or clear."

action add(chore: Text) fails NoName
  keeps named
{
  if chore.trimmed().is_empty() { fail NoName }
  open = open.add(chore.trimmed())
}

action clear() { open = [] }

fn find(chores: Chores, word: Text) -> List<Text> {
  chores.open.filter(fn(one) { one.contains(word) })
}
test find(chores: Chores(["Cook", "Clean"]), word: "Co") == ["Cook"]

fn longest(names: List<Text>) -> Text {
  var found = ""
  for name in names {
    if name.characters.count > found.characters.count { found = name }
  }
  found
}
test longest(["Cook", "Clean"]) == "Clean"

fn read(line: Text) -> Action fails NotUnderstood {
  match line {
    "add {chore}" => add(chore)
    "clear" => clear()
    _ => fail NotUnderstood
  }
}

fn show(chores: Chores) -> Text {
  if chores.open.is_empty() { return "Nothing to do." }
  chores.open.join("\n")
}

fn load(files: system.Files) -> Chores fails FileError, BadJson {
  match files.read_text("chores.json") {
    text => Chores(try Json.read(text))
    NoSuchFile => Chores()
    FileError as problem => fail problem
  }
}

fn save(files: system.Files, chores: Chores) fails FileError {
  try files.write_text(name: "chores.json", text: Json.write(chores.open))
}

fn run(
  terminal: system.Terminal,
  agents: system.Agents,
  settings: system.Settings,
  files: system.Files,
)
  fails FileError, BadJson
  keeps person_clears
{
  const start = try load(files)
  const keep = fn(chores: Chores) { try save(files, chores) }
  if settings.words != ["mcp"] {
    terminal.run(read, show, start, save: keep)
    return
  }
  agents.run(
    tools: [
      Tool(do: add, why: "Put a chore on the list."),
      Tool(do: find, why: "Find open chores that have a word in them."),
      Tool(do: longest, why: "Pick the longest of some names."),
    ],
    show,
    start,
    save: keep,
  )
}

fn main(
  terminal: system.Terminal,
  agents: system.Agents,
  settings: system.Settings,
  files: system.Files,
)
  exits 1
{
  match run(terminal, agents, settings, files) {
    FileError | BadJson as problem => system.exit(1, saying: problem.message)
  }
}

test named: asking [
  add("Cook"),
  add(" "),
  find("Co"),
  longest(["a", "abc"]),
] shows ["Cook", "A chore needs a name.", "[\"Cook\"]", "abc"]
test person_clears: asking [
  clear(),
] shows ["There is no tool called clear, only add, find and longest."]
test typing ["add Cook", "clear"] shows ["Cook", "Nothing to do."]
