---
prefix: AGENT
---
# Agents

Status: approved by the owner and built.

## Context and Design Philosophy

The Model Context Protocol (MCP) is how an AI app finds and uses a program's tools. It
matters to Lidra twice: an agent that writes Lidra can use the `lidra` tool through it, and
a program written in Lidra can offer what it does to any agent. In both, the
intent in the code travels along: an agent is told the rules before it acts, and which one stopped it.

## The tool

`lidra mcp` speaks MCP on standard input and output, for the folder it is started in. An AI app
is told of it once, as the command `lidra` with the word `mcp`.

| Tool | Gives |
|---|---|
| `guide(word)` | What `lidra guide` prints |
| `intent(file)` | The goals, rules and choices, to read before a change |
| `check(file)`, `test(file)` | OK, or every problem with its place and fix |
| `run(file, words, input, limit)` | What the program printed, what it complained of, and its exit code. It is stopped after 30 seconds unless `limit` says more |

- They call the same code as the commands, so they cannot disagree.
- `check`, `test` and `run` give their problems as a failed result that the agent can read, never as a
  fault of the protocol.
- Files outside the folder are refused. A program that runs has the access its `main` asks for, as it
  has from a terminal, so an AI app should ask a person before `run`; the tool is marked so that it can.
- The first words the agent gets are the first lines of the guide.
- Reading and writing files is left out, since the AI app does that itself.

## A program's own tools

```
fn run(agents: system.Agents, files: system.Files) fails FileError {
  agents.run(
    tools: [
      Tool(do: add, why: "Put a task on the list."),
      Tool(do: open_tasks, why: "Read the tasks that are not done."),
    ],
    show,
    start: try load(files),
    save: fn(todo) { try save(files, todo) },
  )
}

fn main(agents: system.Agents, files: system.Files) exits 1 {
  match run(agents, files) {
    FileError as problem => system.exit(1, saying: problem.message)
  }
}
```

`system.Agents` is an access like `system.Terminal`, and `agents.run` is to an agent what
`terminal.run` is to a person. The list in `main` is all that an agent can do.

| What is given | An agent's call |
|---|---|
| An action's name, `add` | Runs the action, saves, and answers with `show` |
| A function whose first input is the app, `open_tasks` | Answers from the state now |
| Another function | Answers what it gives |

A program without an app writes `agents.serve(tools: [...])`. A function that needs an
access is wrapped, which keeps it out of the agent's sight:

```
Tool(do: fn(word: Text) { search(notes, word) }, name: "search", why: "Find notes with a word."),
```

**Nothing is written twice.** The compiler makes the rest from the code:

| The protocol wants | Comes from |
|---|---|
| Name, inputs and their types, which may be left out | The function's own, in the form the [JSON design](../json/json-design.md) gives each type. One with a default may be left out |
| Description | `why`, then the words of every rule the function `keeps`, and of the rules of its input types |
| Result | The type it gives. A text is also told as plain words, anything else as JSON |
| What the program is for | The words of its goal |
| Failure | The error's words, as a failed result, so the agent can try again |
| "Only reads" | Marked where the checker knows it: a function given only data or the app. Everything else keeps the protocol's cautious marks |

An input that breaks a type's rule never reaches the function; the agent gets the rule's words.
Calls run one at a time for an app, like its actions. A bug in one is reported to standard error, answered
as a failure, and leaves the state as it was. While agents are served, what the program prints goes
to standard error, because standard output carries the protocol.

**The same program, for a person and an agent.** `main` can look at its words:
`if settings.words == ["mcp"] { agents.run(...) } else { terminal.run(...) }`.

**Tests.** The functions are tested as any other. `test asking [add("Tea")] shows ["1 open: Tea"]`
runs `main` and sends those calls the way an agent would, with no AI and no network. The program's
words are `mcp` there, for a `main` that looks at them. A call that fails shows its words, and so does
one that is not on the list. A bug fails the test, as in every test.

## The protocol

Lidra writes it itself, on its own JSON. The version is 2026-07-28, in which
each request stands alone [R1]. AI apps move over slowly, so the older start with `initialize`
is answered too, as the protocol allows [R2]. Tools are the only part offered: they are what every AI
app supports, and prompts and files can wait for a need.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Where a program says what it offers | One list in `main` | A mark on each function | One place shows all that an agent can do, beside the access it is done with |
| `why` for each tool | Required | The function's name is enough | An agent picks a tool by its description |
| Rules in the description | Always | Only when one is broken | An agent that knows the rule does not try to break it |
| Everything the app can do | Never by itself | All its actions | Some actions are for people only, such as deleting everything |
| How the tool is reached | Standard input and output | A port | Nothing listens, so nothing else can reach it |
| MCP for the tool | Beside the commands | Instead of them | An agent with a terminal needs no more than the commands |

## Open Questions & Future Decisions

### Deferred
1. An agent and a person in one running app, seeing the same state change. It needs an address
   that only the right agent can reach.
2. Offering tools to other machines, with sign-in.
3. Using another program's MCP tools from Lidra.
4. Asking the person at the keyboard before a tool goes on.

## References

- R1: https://modelcontextprotocol.io/specification/2026-07-28/changelog
- R2: https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning
