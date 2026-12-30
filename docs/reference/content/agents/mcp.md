---
title: The lidra MCP server
summary: How to start lidra mcp, connect it to an AI app, and what each of its five tools takes and answers, with real requests and answers.
---

The Model Context Protocol (MCP) is the common way for an AI app to find and call outside tools. `lidra mcp` is an MCP server inside the `lidra` tool. It offers five tools to an agent that writes Lidra: `guide`, `intent`, `check`, `test` and `run`. Each one runs the command of the same name, so the server and the command line cannot disagree.

Use it when your AI app has no terminal, or when you want it to reach Lidra without one. An agent that can run commands needs no more than the commands themselves and [the agent kit](kit.md).

Lidra meets MCP in a second place: a program that you write in Lidra can offer its own tools to an agent. That is on the page [Tools in your own app](app-tools.md).

## Start it

```console
$ lidra mcp
```

The server reads requests from standard input and writes answers to standard output, one JSON message on each line, until the input ends. It writes nothing else to standard output. It serves the folder it is started in: every file that a tool is given must be in that folder or below it.

You do not start it yourself. You tell your AI app the command, and the app starts the server whenever it needs it.

:::why
The server speaks on standard input and output and opens no port. Nothing listens, so nothing else on the machine or the network can reach it.
:::

## Connect it to an AI app

An AI app is told of the server once, as the command `lidra` with the word `mcp`, started in your project's folder.

In Claude Code, run this in the project:

```console
$ claude mcp add lidra -- lidra mcp
```

Many AI apps keep their MCP servers in a JSON file instead. The entry names the same command and word:

```json
{
  "mcpServers": {
    "lidra": { "command": "lidra", "args": ["mcp"] }
  }
}
```

Where that file lives, and whether the app starts the server in the project's folder, is said in the documentation of the AI app. If the app starts servers somewhere else, set the working folder of the entry to your project.

## What the agent is told first

An agent that connects gets the server's name and version, and instructions. The instructions are the opening of [the guide](kit.md#the-guide) and the order in which to call the tools:

```text
Lidra is a small typed language where the reason for the code is part of the code. Trust this
page and the checker, not habit. Call the guide tool with no word before you write any Lidra,
intent before you change a program, check after each change, and test at the end.
```

So an agent that has only this server is sent to the guide before it writes a line, and no other instruction is needed.

## The tools

The server lists its tools always in the same order.

| Tool | Inputs | Gives | Marked as only reading |
|---|---|---|---|
| [`guide`](#guide) | `word` (text, optional) | What `lidra guide` prints | Yes |
| [`intent`](#intent) | `file` (text) | The goals, rules and choices of a program, and the code and tests behind each | Yes |
| [`check`](#check) | `file` (text) | `OK`, or each problem with its place and how to fix it | No |
| [`test`](#test) | `file` (text) | The same, and it fails if a rule has no test | No |
| [`run`](#run) | `file` (text), `words` (list of texts, optional), `input` (text, optional), `limit` (number, optional) | What the program printed, its standard error and its exit code | No |

Under each tool below stand its description and inputs, as the server answers them to `tools/list`. Every shape refuses an input that it does not name (`"additionalProperties": false`).

A tool's answer is a result with `content`, a list of texts, and `isError`. When `check`, `test` or `run` finds problems, the result is marked as an error and holds them. They are never a fault of the protocol, so the agent reads the message and tries again.

### guide

```text
Teaches the Lidra language. With no word: one page to read before writing any Lidra. With a word: that type, function, keyword, error or example, such as List, while or word_count, or a type of this folder's programs.
```

| Input | Type | Meaning |
|---|---|---|
| `word` | text | What to look up. Leave it out for the whole page |

The request and the answer, as they travel. The answer is one line; it is laid out here to be read.

```json
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientCapabilities":{}},"name":"guide","arguments":{"word":"Queue"}}}
```

```json
{
  "jsonrpc": "2.0",
  "id": 3,
  "result": {
    "resultType": "complete",
    "content": [
      {
        "type": "text",
        "text": "export type Queue<T: Data>\n  .put(item: T)\n  .finish()\n  .waiting -> Int\nQueue(limit: 10) makes one: const found: Queue<Text> = Queue(limit: 10)\nfor item in found { ... } takes items out until .finish() was called and none are left"
      }
    ],
    "isError": false,
    "_meta": {
      "io.modelcontextprotocol/serverInfo": {
        "name": "lidra",
        "version": "0.2.0"
      }
    }
  }
}
```

A word of several parts is given as one text, such as `"js slugify"`. A word that Lidra does not have gives the closest one and the list of everything that can be asked for, marked as an error. The topics are those of [`lidra guide`](kit.md#topics-of-lidra-guide).

The other tools answer in the same envelope. From here on, this page shows the arguments and the texts of the answer.

### intent

```text
Shows why a program is as it is: its goals, rules and choices, and the code and tests behind each. Read it before changing a program.
```

| Input | Type | Meaning |
|---|---|---|
| `file` | text, required | A Lidra file in this folder, such as `late_fees.lid` |

With `{"file": "late_fees.lid"}`, where the file is the first program of the guide:

```text
goal LateFees: Tell a library what each reader owes for late books.
  rule never_negative: A book brought back early costs nothing.
    kept by fn fee
    proved by the test on line 30
  rule top_fee: One book never costs more than 5.
    kept by fn fee
    proved by the test on line 31
  fn fee
    choice whole_days: Counts whole days. Hours lost: the desk writes only dates.
      not proved yet
```

This is what [`lidra intent`](../tool/intent.md) prints.

### check

```text
Checks a program and runs the tests that a change could affect. Gives OK, or each problem with its place and how to fix it. It also puts the file in Lidra's one layout, so read the file again before editing it.
```

| Input | Type | Meaning |
|---|---|---|
| `file` | text, required | A Lidra file in this folder |

With `{"file": "late_fees.lid"}` the result is not an error:

```text
OK: 1 goal, 5 functions, 4 tests (unchanged)
Not proved yet:
  choice whole_days: Counts whole days. Hours lost: the desk writes only dates.
native: yes. page: no, it has no Screen. wasm: yes.
```

A file `bad.lid` holds one function with a misspelled name:

```lidra
goal Bad "Show what a problem looks like."

module Bad for Bad

fn doubled(count: Int) -> Int { cuont * 2 }
```

With `{"file": "bad.lid"}` the result has `"isError": true` and this text:

```text
bad.lid:5:12: count is never used
  fn doubled(count: Int) -> Int { cuont * 2 }
             ^
  try: _ in its place, or take it out
  goal Bad: Show what a problem looks like.
bad.lid:5:33: nothing here is called cuont
  fn doubled(count: Int) -> Int { cuont * 2 }
                                  ^
  try: count
  goal Bad: Show what a problem looks like.
```

:::warning
`check` changes the file: it rewrites it in Lidra's layout, also when it reports problems. An agent that edits by exact text must read the file again after each `check`. This is why the tool is not marked as only reading. See [lidra check](../tool/check.md).
:::

### test

```text
Does what check does, and fails if a rule has no test. Finish every change with it.
```

| Input | Type | Meaning |
|---|---|---|
| `file` | text, required | A Lidra file in this folder |

With `{"file": "late_fees.lid"}`:

```text
OK: 1 goal, 5 functions, 4 tests (unchanged)
Not proved yet:
  choice whole_days: Counts whole days. Hours lost: the desk writes only dates.
```

This tool runs [`lidra test`](../tool/test.md), which does not rewrite the file.

### run

```text
Runs a program, which can do whatever its main asks for, such as writing files. Gives what it printed, its standard error and its exit code.
```

| Input | Type | Meaning |
|---|---|---|
| `file` | text, required | A Lidra file in this folder |
| `words` | list of texts | The words after its name, as on a command line. Each item is one word, also when it holds a space or starts with `--` |
| `input` | text | What the program reads from standard input |
| `limit` | number | After how many seconds to stop it, 30 if left out |

The answer has up to three texts: what the program printed, then `Standard error:` with what it wrote there if anything, then the exit code. This program repeats its input and its words:

```lidra
goal Echo "Say back what was typed, and the words it was started with."

module Echo for Echo

fn main(terminal: Terminal, settings: Settings) {
  for line in terminal.lines() { terminal.print("heard {line}") }
  for word in settings.words { terminal.print("word {word}") }
  terminal.complain("done")
}
```

With `{"file": "echo.lid", "words": ["x y", "--z"], "input": "one\ntwo\n"}`, the result's `content` is:

```json
[
  { "type": "text", "text": "heard one\nheard two\nword x y\nword --z" },
  { "type": "text", "text": "Standard error:\ndone" },
  { "type": "text", "text": "Exit code 0" }
]
```

| What happens | The answer |
|---|---|
| The program ends with exit code 0 | Not an error |
| It ends with another code, such as 1 for an error that leaves `main` | Marked as an error. With `late_fees.lid` and the words `["none.csv"]`: an empty text, `Standard error:\nThere is no file called none.csv.`, and `Exit code 1` |
| It is still running after its limit | It is stopped, with everything that it started. Marked as an error, with what it had printed and, for a limit of 0.5: `It was still running after 0.5 seconds, so it was stopped.` |
| The file does not check, or a test fails | The program does not start. The answer is the checker's message alone, marked as an error, as for `check` |
| It prints more than 100,000 bytes to one stream | The start is given, and a line says how many bytes were left out |

The limit counts from the moment the program itself starts, after it was checked and built.

:::warning
A program that runs has the access that its `main` asks for, as it has from a terminal: it can write files, reach the network and start other programs. The server refuses files outside its folder, but it does not confine the program. Let your AI app ask you before it calls `run`. The tool is marked as not only reading so that the app can.
:::

## Inputs that do not fit

A call with a missing input, an unknown input or a value of the wrong type does not run a command. The answer is a result marked as an error, with one sentence:

| Arguments of `check` | Text of the answer |
|---|---|
| `{}` | `check needs file.` |
| `{"file": "late_fees.lid", "fiel": 1}` | `check has no input called fiel. It has file.` |
| `{"file": "../kit/own/invoices.lid"}` | `../kit/own/invoices.lid is outside the folder that Lidra was started in, or in a folder that is not there.` |

A file is refused when it is outside the folder by any way: a path with `..`, a whole path that leads elsewhere, or a link inside the folder that points out of it (`AGENT-007`).

## The protocol

Lidra writes the protocol itself, on its own JSON, and needs no MCP library.

| Part | What the server does |
|---|---|
| Version | 2026-07-28, in which each request stands alone. Every request says its version and the client's capabilities in `params._meta`, as `io.modelcontextprotocol/protocolVersion` and `io.modelcontextprotocol/clientCapabilities` |
| Older clients | A client that starts with `initialize` is answered as version 2025-11-25, 2025-06-18 or 2024-11-05, whichever it asks for, and 2025-11-25 for any other. After that, its requests need no `_meta`, and `ping` is answered |
| `server/discover` | Gives the supported version, the capabilities (`tools` only) and the instructions |
| `tools/list` | Gives the five tools. A client may keep the list for an hour (`ttlMs`, `cacheScope`) |
| `tools/call` | Calls one tool. One call runs at a time |
| While a call runs | Requests that call no tool are answered at once, and further calls wait. A `notifications/cancelled` with the call's `requestId` stops the call, and it gets no answer |
| Prompts, resources | Not offered. Tools are the part that every AI app supports |

What is wrong with a request itself is answered with the protocol's error, and the server carries on with the next line:

| Request | Code | Message |
|---|---|---|
| A line that is not JSON | -32700 | `This line is not JSON` |
| No method, an id that is neither text nor number, or params that are not an object | -32600 | `This is not a request: ...` |
| A method that the server does not have, such as `resources/list` | -32601 | `There is no method resources/list` |
| A tool that the server does not have, such as `cook` | -32602 | `Unknown tool: cook` |
| No version in `_meta`, without an `initialize` before | -32602 | `Each request says its version in _meta, as io.modelcontextprotocol/protocolVersion. This server has 2026-07-28, and older ones after initialize` |
| A version that the server does not have | -32022 | `Unsupported protocol version`, with the supported and the requested version as data |

A message without an id is a notification and gets no answer.

## Talk to it by hand

You can try the server with any program that writes lines to it. An older start, as a client of version 2025-06-18 makes it:

```json
{"jsonrpc":"2.0","id":0,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"example","version":"1"}}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":1,"method":"ping"}
{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"guide","arguments":{"word":"keeps"}}}
```

The server answers the three lines that have an id:

```json
{"jsonrpc":"2.0","id":0,"result":{"protocolVersion":"2025-06-18","capabilities":{"tools":{}},"serverInfo":{"name":"lidra","version":"0.2.0"},"instructions":"Lidra is a small typed language where the reason for the code is part of the code. Trust this page and the checker, not habit. Call the guide tool with no word before you write any Lidra, intent before you change a program, check after each change, and test at the end."}}
{"jsonrpc":"2.0","id":1,"result":{}}
{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"fn sell(seat: Int) -> Sale keeps never_twice { ... }    links code to the rules and choices at the top of the file"}],"isError":false}}
```

## What it leaves out

- Reading and writing files. The AI app does that itself.
- The other commands of the tool, such as `cover`, `build` and `add`. An agent that needs them uses a terminal.

:::why
MCP stands beside the commands and does not replace them. An agent with a terminal needs no more than the commands, and the five tools are the loop that every change goes through: learn, read the intent, check, test, run.
:::

## See also

- [The agent kit](kit.md): what the `guide` tool teaches
- [Tools in your own app](app-tools.md): a Lidra program as an MCP server
- [A one-page guide for agents](writing-lidra.md)
- [lidra check](../tool/check.md), [lidra test](../tool/test.md) and [lidra run](../tool/run.md): the commands behind the tools
- [Other commands](../tool/other-commands.md)
