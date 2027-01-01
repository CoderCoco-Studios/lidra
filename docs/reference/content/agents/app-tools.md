---
title: Tools in your own app
summary: How a Lidra program offers its actions and functions to an AI agent over MCP with Agents, Tool and test asking, with a whole tested example.
---

A program written in Lidra can offer what it does to an AI agent. You list the actions and functions that an agent may use, each with one sentence that says what it is for, and Lidra makes the rest from your code: the tool's name, its inputs and their types, its description with your rules in it, its result, and the words of each error. The program then speaks the Model Context Protocol (MCP) on standard input and output, and any AI app that knows MCP can start it and use it.

A **tool** is one thing that an agent may do in your program. Use tools when you want an AI app to work with your program's data under your program's rules, in place of reading and writing its files behind its back.

This page is about your own program. For the server that lets an agent use the `lidra` tool itself, see [The lidra MCP server](mcp.md).

## The parts

Everything comes from the standard library. There is no import.

| Name | What it is |
|---|---|
| `system.Agents` | An access, like `system.Terminal`: `main` asks for it as an input. See [Access](../guide/access.md) |
| `agents.run(tools:, show, start:, save:)` | Serves agents with the program's app, until the input ends. It is to an agent what `terminal.run` is to a person |
| `agents.serve(tools:)` | The same for a program that has a `module` and no app |
| `Tool(do:, name:, why:)` | One entry of the `tools` list |
| `test asking [calls] shows [lines]` | A test that runs `main` and sends calls the way an agent would |
| `system.Agents.mock()` | A stand-in for a test that calls a function of yours which takes `system.Agents` |

The inputs of `agents.run`:

| Input | Type | Needed | Meaning |
|---|---|---|---|
| `tools` | A list written out as `[Tool(...), ...]` | Yes | All that an agent can do |
| `show` | A function that takes the app, gives a `Text` and cannot fail | Yes | The answer to a call of an action |
| `start` | The app | No | The state to begin with. Left out, it is the state as the `app` declares it |
| `save` | A function that takes the app, gives nothing and may fail | No | Runs after each action that changed the state |

The inputs of `Tool`:

| Input | Type | Needed | Meaning |
|---|---|---|---|
| `do` | An action, a named function, or a function written on the spot | Yes | What a call does |
| `name` | `Text`, in plain words | Only for a function written on the spot | The tool's name. Left out, it is the name of the action or function. It has only letters, digits, `_`, `-` and `.` |
| `why` | `Text`, in plain words | Yes | What the tool is for. The agent picks a tool by it |

"In plain words" means a text without `{ }` in it: an agent is told the words before the program does anything.

:::why
A program says what it offers in one list in `main`, not with a mark on each function. One place shows all that an agent can do, beside the access it is done with. And nothing is offered by itself: some actions are for people only, such as deleting everything.
:::

## A whole example

The program below is a list of chores that a person uses from a terminal and an agent uses over MCP. It is one file, `chores.lid`.

**1. Write the app as usual.** Nothing here is about agents.

```lidra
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
```

**2. List the tools in `main`.** Ask for `system.Agents`, and give each tool a `why`. This `main` looks at the words the program was started with, so that the same program serves a person and an agent:

```lidra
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
```

The action `clear` is not in the list, so no agent can call it. That is the rule `person_clears`, and `main` keeps it.

**3. Test it.** `asking` calls the tools as an agent would, with no AI and no network:

```lidra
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
```

```console
$ lidra test chores.lid
OK: 1 app, 8 functions, 2 actions, 5 tests (unchanged)
```

**4. Build it and connect it.** `lidra build` writes the program beside the file. Tell your AI app where it is, with the word `mcp` after it, because this `main` asks for that word. For Claude Code:

```console
$ lidra build chores.lid
Built chores
$ claude mcp add chores -- /full/path/to/chores mcp
```

The AI app starts the program by itself whenever it needs it. The same program still works for a person. Here it runs after an agent has added two chores, which `save` wrote to `chores.json`:

```console
$ echo "add Shop" | ./chores
Cook
Clean the oven
Shop
```

## What the agent sees

Lidra writes this from your code, so you never describe a tool twice. This is what the built program answers to the request `tools/list`, laid out to be read:

```json
[
  {
    "name": "add",
    "description": "Put a chore on the list. A chore has a name.",
    "inputSchema": {
      "type": "object",
      "properties": { "chore": { "type": "string" } },
      "required": ["chore"],
      "additionalProperties": false
    }
  },
  {
    "name": "find",
    "description": "Find open chores that have a word in them.",
    "inputSchema": {
      "type": "object",
      "properties": { "word": { "type": "string" } },
      "required": ["word"],
      "additionalProperties": false
    },
    "outputSchema": { "type": "array", "items": { "type": "string" } },
    "annotations": { "readOnlyHint": true }
  },
  {
    "name": "longest",
    "description": "Pick the longest of some names.",
    "inputSchema": {
      "type": "object",
      "properties": { "names": { "type": "array", "items": { "type": "string" } } },
      "required": ["names"],
      "additionalProperties": false
    },
    "outputSchema": { "type": "string" },
    "annotations": { "readOnlyHint": true }
  }
]
```

| The protocol wants | Comes from |
|---|---|
| The tool's name | The name of the action or function, or `name:` |
| Its inputs and their types | The function's own, each in the JSON form of its type. An input with a default, or an `Option`, may be left out. See [JSON](../library/json.md) |
| Its description | `why`, then the words of every rule that the function `keeps`, then the words of each rule of its input types |
| The shape of its result | The type that a function gives. An action has none: it answers with `show` |
| What the program is for | The words of the program's goal. An agent that asks gets `"Remember what has to be done at home, for a person and for their AI app."` as the program's instructions, and `Chores` as its name |
| "Only reads" | Marked where the checker knows it: a function that is given only data or the app. An action, and a function that uses an access such as `system.Files` or `system.Terminal`, keep the protocol's cautious default |
| A failure | The error's words, as a result marked as an error, so that the agent can try again |

:::why
The rules go into the description always, not only when one is broken. An agent that knows the rule does not try to break it.
:::

Types with rules and choice types (sum types elsewhere) travel too. The example `reading_list` (`lidra guide reading_list`) has a named type `Title` with the rule "A title is not empty." and an input `length: Length = Unknown`, where `type Length = Unknown | Pages(count: Int)`. Its tool `add` is told to the agent like this:

```json
{
  "title": { "type": "string", "description": "A title is not empty." },
  "length": {
    "anyOf": [
      { "const": "Unknown" },
      {
        "type": "object",
        "properties": {
          "Pages": {
            "type": "object",
            "properties": { "count": { "type": "integer", "minimum": -9223372036854775808, "maximum": 9223372036854775807 } },
            "required": ["count"],
            "additionalProperties": false
          }
        },
        "required": ["Pages"],
        "additionalProperties": false
      }
    ]
  }
}
```

Only `title` is required there, since `length` has a default.

## The three kinds of tool

| You list | A call does | The answer's words |
|---|---|---|
| An action, such as `add` | Runs the action, then `save`, and keeps the new state | What `show` gives for the new state |
| A function whose first input is the app, such as `find` | Runs it with the state as it is now. The agent never sees that input | Its result as JSON, or the text itself where it gives a `Text`. Where it gives nothing: `Done.` |
| Any other function, such as `longest` | Runs it | The same |

These are the answers of the built `chores` program to an agent's calls, in order:

| Call | Words of the answer | Marked as an error |
|---|---|---|
| `add` with `{"chore": "Cook"}` | `Cook` | No |
| `add` with `{"chore": " "}` | `A chore needs a name.` | Yes |
| `add` with `{"chore": "Clean the oven"}` | `Cook\nClean the oven` | No |
| `find` with `{"word": "Co"}` | `["Cook"]`, and the same list as structured content | No |
| `longest` with `{"names": ["a", "abc"]}` | `abc` | No |
| `add` with `{}` | `add needs chore.` | Yes |
| `add` with `{"chore": 7}` | `chore: 7 is not a text` | Yes |
| `add` with `{"chore": "Iron", "when": "now"}` | `add has no input called when. It takes chore.` | Yes |
| `clear` | The protocol's error -32602, `Unknown tool: clear` | |

After these calls the file `chores.json` holds `["Cook","Clean the oven"]`.

The rules of a call:

- **An input that does not fit never reaches your code.** A missing input, a value of another type, or a value that breaks a rule of its type is answered with a sentence that says which input and why. For `reading_list`, `add` with `{"title": " "}` answers `title: A title is not empty.` (`AGENT-027`).
- **An action that fails changes nothing.** If the action fails, or `save` fails after it, the state stays as it was and the answer holds the error's words (`AGENT-025`).
- **Calls run one at a time**, like the actions of an app.
- **A bug in a call** is written to standard error, answered as a failure with the words `That did nothing, because of a mistake in the program.`, and leaves the state as it was (`AGENT-029`). The program carries on. See [Evaluation, errors and bugs](../reference/evaluation.md).
- **What the program prints goes to standard error** while agents are served, because standard output carries the protocol (`AGENT-032`).

## A function that needs access

A tool's inputs and result must be data, because an agent sends and gets only JSON. A function that takes an access such as `system.Files` cannot be listed as it is:

```text
tea_notes.lid:17:33: an agent sends and gets only data, and a system.Files is not data. Look at files
    agents.serve(tools: [Tool(do: note, why: "Read a note.")])
                                  ^
  module TeaNotes: Let an AI app read the tea notes, and nothing else on the disk.
```

Wrap it in a function written on the spot, which hands it the access and takes only the data. The agent then sees only `name`. Here `notes` is `files.inside("notes")`, so the tool can read nothing outside that folder. The program has no app, so it uses `agents.serve`:

```lidra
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
```

Run for real, with a file `notes/green.txt` on the disk, the tool `note` answers `{"name": "green"}` with the file's text. Asked for `{"name": "../tea_notes.lid"}`, it answers with an error and these words:

```text
../tea_notes.lid.txt could not be used: it is outside the folder notes.
```

## Testing with `asking`

```lidra
test asking [note("black"), minutes(3), minutes(grams: 3, strong: true)] shows [
  "There is no file called black.txt.",
  "3",
  "5",
]
```

`test asking [calls] shows [lines]` runs `main`, sends each call as an agent would, and compares the words of each answer with the line at the same place. It needs a `main` that asks for `system.Agents`.

- The calls are written as Lidra calls, and are checked like them: a tool's inputs keep their names and order, and one with a default may be left out.
- The program's words are `mcp` there, for a `main` that looks at them.
- `main` gets stand-ins for its other accesses, as in every test: the disk is empty, which is why `note("black")` and any other note is not there. See [Stand-ins for files, clock and network](../testing/stand-ins.md).
- A call that fails shows the error's words. A call of something that is not in the list shows `There is no tool called clear, only add, find and longest.` That makes a rule such as `person_clears` provable.
- A bug fails the test, as in every test.
- There must be as many lines as calls: `asking has 1 call, but shows has 0`.

The functions and actions behind the tools are tested like any other code, with tests beside them. `asking` is for what only the list in `main` decides. The form of the test is in [Test declarations](../reference/tests.md).

## What the checker refuses

| You wrote | The checker says |
|---|---|
| `Tool(do: fn(grams: Int) { grams * 2 }, why: "Double.")` | `a tool made on the spot needs a name, such as name: "search"` |
| Two tools with one name | `two tools are called minutes, so an agent could not tell them apart` |
| `Tool(do: minutes)` | `Tool needs a value for why` |
| `tools: [minutes]` | `tools lists each one as Tool(do: ..., why: "..."), so that one place shows all that an agent can do` |
| `agents.run(...)` in a file with a `module` | `run needs an app, and this file has a module. Without an app it is serve(tools: [...])` |
| `test asking [...]` where `main` does not ask for `system.Agents` | `asking needs a main that asks for Agents` |

## Where it runs

A program that serves agents is a native program. `lidra check` says so on its last line:

```text
native: yes. page: no, it serves agents (chores.lid:86) and 1 more. wasm: no, it serves agents (chores.lid:86).
```

Agents cannot be served from a page, from a `.wasm` file or on a phone. See [Where a program runs](../platforms/overview.md).

The protocol that the program speaks is the one that `lidra mcp` speaks: version 2026-07-28, the older start with `initialize`, and tools as the only part offered. See [The protocol](mcp.md#the-protocol). A program gives `1` as its version.

:::planned
Not in Lidra 0.2.0: an agent and a person using the same running app at once and seeing the same state change, offering tools to other machines with sign-in, using another program's MCP tools from Lidra, and asking the person at the keyboard before a tool goes on. Today each start of the program serves one side, and both meet in what `save` writes.
:::

## See also

- [The lidra MCP server](mcp.md): the `lidra` tool itself as tools for an agent
- [Apps: state and actions](../guide/apps.md): `terminal.run`, `start` and `save`
- [Access: what a program can reach](../guide/access.md)
- [JSON](../library/json.md): the form each type takes as an input and a result
- [Test declarations](../reference/tests.md)
- [The agent kit](kit.md)
