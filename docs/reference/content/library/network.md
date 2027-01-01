---
title: Network
summary: The Network access: requests and answers over HTTP, downloads, WebSocket lines, serving requests, narrowing to one host, mocks, and NetworkError.
---

A Lidra program reaches the network only through a `system.Network` value. `system.Network` is an access: `main` asks for it as an input and hands it on, as [Access](../guide/access.md) describes. A function that was given no `system.Network` cannot send anything anywhere, and its signature shows that.

With a `system.Network` a program asks services over HTTP and HTTPS, keeps a WebSocket line open, and answers requests as a server. Three things hold for all of it:

1. **It can be narrowed.** `net.only("api.example.com")` gives the same access for that host alone.
2. **Everything can fail, and says so.** Each call lists `NetworkError`, whose message can be shown to a person as it is.
3. **It has a mock form.** `system.Network.mock(...)` answers from memory, so a test reaches nothing real.

## How to read the signatures

Signatures are shown as the library declares them in `core.lid`. `fn Network.get(address: Text) -> Text fails NetworkError` is a method: with `net: system.Network` you write `net.get(address)`. `fn Request..to` with two dots is a function of the type itself: `Request.to(address)`. A signature without parentheses, such as `fn Request.path -> Text`, is read without them.

## Summary

| To | Write | Gives |
| --- | --- | --- |
| Fetch text | [`net.get(address)`](#networkget) | `Text` |
| Send text | [`net.post(address:, body:)`](#networkpost) | `Text` |
| Set the method, headers and body | [`net.ask(Request.to(...))`](#networkask) | [`Answer`](#answer) |
| Save a big download | [`net.download(address:, into:)`](#networkdownload) | |
| Keep a line open (WebSocket) | [`net.connect(address)`](#networkconnect) | [`Connection`](#connection) |
| Answer others: a server | [`net.serve(port:, answer:)`](#networkserve) | |
| Hand on one host only | [`net.only(address)`](#networkonly) | `system.Network` |
| Stand in for the network in a test | [`system.Network.mock(...)`](#networkmock), [`net.asked()`](#networkasked) | `system.Network`, `List<Request>` |

| Type or error | Is |
| --- | --- |
| [`Request`](#request) | An address, a method, headers and a body |
| [`Answer`](#answer) | A status, headers and a body |
| [`Reach`](#reach) | Whom a server listens to: `ThisMachine` or `Everyone` |
| [`Connection`](#connection), [`Messages`](#messages) | An open line, and what comes over it |
| [`NetworkError`](#networkerror) | `address`, `status`, `why` |

## Where it runs

| Place | `system.Network` |
| --- | --- |
| Native program on Linux and macOS | Through the system's libcurl, loaded when `main` asks for a `system.Network` |
| Native program on Windows | Through WinHTTP, which comes with Windows |
| Web page (`lidra build --page`) | Through the browser, to sites that allow pages to ask them. No `serve` |
| `.wasm` file for the command line (`lidra build --wasm`) | No. The tool refuses to build it |
| Phone | Through the phone's own network calls. No `connect` and no `serve` |

Where a Linux system has no libcurl, the program says so, names the package to install, and ends before `main` starts (`OUT-007`). It needs libcurl 7.66 or newer, and says so where the system's is older, as on CentOS 7 and Debian 10. A program that uses `system.Network` takes the system's C library as well: see [Static programs, and programs of the system](../platforms/systems.md#static-programs-and-programs-of-the-system).

`lidra check` says where a program can be built. For a program whose `main` takes a `system.Network`:

```console
$ lidra check asker.lid
OK: 1 module, 3 functions, 2 tests (2 run)
native: yes. page: no, it has no Screen. wasm: no, it reaches the network.
```

:::why
Encrypting traffic is the system's work, and the system's updates fix it. A library packed into every program would need each program built again for each security fix.
:::

## The examples

The examples are fragments of three programs. `greeter.lid` is a server. `asker.lid` asks it, and was run on the same machine while the server ran. `prices.lid` shows mocks. Each fragment is followed by what it prints.

```console
$ lidra run greeter.lid
Listening on http://localhost:8080
```

```console
$ lidra run asker.lid
Hello, Ann!
...
```

`asker.lid` names the server once:

```lidra
const home = "http://localhost:8080"
```

## Network

```lidra
export type Network native
```

The access to the network. It is not data: it cannot be compared, written as JSON or kept in an app's state.

Rules for every address:

- An address starts with `http://` or `https://`, or with `ws://` or `wss://` for `connect`. Anything else is refused.
- An `https` address is checked against the certificates the system trusts. Nothing in Lidra switches that off (`OUT-003`).
- An address that holds a name, a password or a space is refused, since programs disagree about where it leads.
- A redirect is followed. One to another host is followed without the headers and the body that were meant for the first. One that leads outside what `only` allows fails.
- Nothing gives up by itself. A limit is written with [`clock.within`](system.md#clockwithin).

### Network.get

```lidra
fn Network.get(address: Text) -> Text fails NetworkError
```

Gives the text of the answer to a `GET` request.

Fails: `NetworkError(address, status, why)` when no answer comes, when its status is not from 200 to 299, and when its body is not UTF-8 text (`OUT-001`).

```lidra
fn greeting(net: system.Network, name: Text) -> Text fails NetworkError {
  try net.get("{home}/hello/{name}")
}
```

```lidra
terminal.print(try greeting(net, name: "Ann"))
```

```text
Hello, Ann!
```

A status such as 404 is an error, with the status in it:

```lidra
match net.get("{home}/nowhere") {
  text => terminal.print(text)
  NetworkError(address, status, why) => terminal.print(
    "{address} gave {status else 0}: {why}",
  )
}
```

```text
http://localhost:8080/nowhere gave 404: it answered 404, not found
```

:::why
A 404 from `get` is an error, not an answer to look at, because code that forgets to look would treat an error page as the data. `ask` gives every answer back, for code that wants to look.
:::

### Network.post

```lidra
fn Network.post(address: Text, body: Text, kind: Text = "text/plain; charset=utf-8") -> Text fails NetworkError
```

Sends a text with a `POST` request and gives the text of the answer. `kind` is the `Content-Type` header, for example `"application/json"`.

Fails: `NetworkError`, as `get` does.

```lidra
match net.post(address: "{home}/echo", body: "ping") {
  text => terminal.print(text)
  NetworkError as problem => terminal.print(problem.message)
}
```

```text
ping
```

### Network.ask

```lidra
fn Network.ask(request: Request) -> Answer fails NetworkError
```

Sends a [`Request`](#request) with any method, headers and body, and gives the [`Answer`](#answer) for any status.

Fails: `NetworkError` only when no answer comes, or the address or request is refused (`OUT-002`). A status such as 404 or 500 is an answer, not an error.

```lidra
const found = try net.ask(Request.to("{home}/nowhere"))
terminal.print("{found.status} {try found.body.to_text()}")
terminal.print(found.headers["content-type"] else "no kind")
```

```text
404 There is nothing here.
text/plain; charset=utf-8
```

```lidra
const sent = try net.ask(Request.to(
  address: "{home}/echo",
  method: "PUT",
  headers: ["Content-Type": "application/json"],
  body: "[1, 2]".bytes,
))
const method = sent.headers["x-method"] else ""
terminal.print("{sent.status} {method} {try sent.body.to_text()}")
```

```text
201 PUT [1, 2]
```

### Network.download

```lidra
fn Network.download(address: Text, into: Writer) fails NetworkError, FileError
```

Fetches an address and writes the answer's body to an open file as it comes, without holding it all in memory. `into` is a [`Writer`](files.md#writer) from `files.create` or `files.add_to`. Nothing is written when the status is not from 200 to 299 (`OUT-005`).

Fails: `NetworkError` as `get` does, except that the body need not be text. `FileError` when the file cannot be written.

Access: a `system.Network`, and a `system.Files` to open the file with.

```lidra
try with file = files.create("page.html") {
  try net.download(address: "{home}/page", into: file)
}
terminal.print(try files.read_text("page.html"))
```

```text
<h1>Hi</h1>
```

### Network.connect

```lidra
fn Network.connect(address: Text) -> Connection fails NetworkError
```

Opens a WebSocket to a `ws://` or `wss://` address and gives a [`Connection`](#connection). A connection must be closed, so only a `with` can name it, as with an open file.

Fails: `NetworkError` when the line cannot be opened, for example when the other side does not keep lines open.

Runs on: native programs and web pages. Not on a phone, and not in a `.wasm` file for the command line.

```lidra
fn heard(net: system.Network) -> List<Text> fails NetworkError {
  var all: List<Text> = []
  try with line = net.connect("wss://shop.example.com/news") {
    try line.send("hello")
    for message in try line.messages() { all = all.add(message) }
  }
  all
}
test heard(system.Network.mock([
  "wss://shop.example.com/news": "tea is in\nmilk is out",
])) == ["tea is in", "milk is out"]
```

In a mock, the messages of a line are the lines of the text given for its address.

### Network.serve

```lidra
fn Network.serve(port: Int, answer: fn(Request) -> Answer, to: Reach = ThisMachine, largest: Int = 10000000, at_once: Int = 64) fails NetworkError
```

Listens on a port and calls `answer` with a [`Request`](#request) for each request that arrives. It returns only when it fails or the program is stopped.

| Input | Says |
| --- | --- |
| `port` | The port to listen on, from 1 to 65535 |
| `answer` | The function that turns a request into an [`Answer`](#answer) |
| `to` | Whom to listen to. `ThisMachine`, the default, answers only programs on the same machine. `Everyone` listens on every address |
| `largest` | The largest body of a request, in bytes. A larger one is refused with status 413 |
| `at_once` | How many requests run at the same time. Each request is a task |

`answer` lists no errors: it must turn each into an `Answer`. A bug in it ends the program, as a bug does everywhere. What is not HTTP is refused with status 400.

The server speaks plain HTTP. The usual front door, a proxy or a host's own, adds the encryption.

Fails: `NetworkError` when it cannot listen, with `address` set to `port` and the number: another program listens there, the port is no port, or the `system.Network` was made by `only` (`OUT-011`, `OUT-012`).

Runs on: native programs only.

```lidra
fn answer(request: Request) -> Answer {
  match request.path {
    "/hello/{name}" => Answer.text("Hello, {name}!")
    "/page" => Answer.text(text: "<h1>Hi</h1>", kind: "text/html")
    "/search" => {
      const wanted = request.query["q"] else "nothing"
      Answer.text("You asked for {wanted}.")
    }
    "/echo" => Answer(
      status: 201,
      headers: ["x-method": request.method],
      body: request.body,
    )
    _ => Answer.none()
  }
}
test answer(Request.to("/hello/you")).body == "Hello, you!".bytes
test answer(Request.to("/nowhere")).status == 404
test answer(
  Request.to("/search?q=tea&page=2"),
).body == "You asked for tea.".bytes

fn run(terminal: system.Terminal, net: system.Network) fails NetworkError {
  terminal.print("Listening on http://localhost:8080")
  try net.serve(port: 8080, answer)
}

fn main(terminal: system.Terminal, net: system.Network) exits 1 {
  match run(terminal, net) {
    NetworkError as problem => system.exit(1, saying: problem.message)
  }
}
```

`answer` is a plain function of its request, so the tests call it with `Request.to(...)` and need no network.

When the server cannot start:

```lidra
match net.only("example.com").serve(port: 8081, answer) {
  NetworkError as problem => terminal.print(problem.message)
}
match net.serve(port: 70000, answer) {
  NetworkError as problem => terminal.print(problem.message)
}
```

```text
port 8081 could not be used: only example.com may be reached here.
port 70000 could not be used: a port is a number from 1 to 65535.
```

:::why
A server listens to its own machine unless told otherwise, because opening a machine to others should be written out in the code.
:::

:::planned
Not in Lidra 0.2.0: serving with encryption, and WebSockets on the serving side. Today a proxy in front of the program does both.
:::

### Network.only

```lidra
fn Network.only(address: Text) -> system.Network
```

Gives the same access for one host alone. `address` is a host such as `api.example.com`, with or without a port. Every call that would reach another host fails with `NetworkError`, itself or by a redirect, and nothing is sent there (`OUT-004`). Narrowing an already narrowed `system.Network` to a different host gives one that reaches nothing.

Hand this to code that talks to one service, so that its signature says how far it reaches.

```lidra
const local = net.only("localhost:8080")
terminal.print(try local.get("{home}/hello/Bo"))
match local.get("https://example.com/") {
  text => terminal.print(text)
  NetworkError as problem => terminal.print(problem.message)
}
```

```text
Hello, Bo!
https://example.com/ could not be used: only localhost:8080 may be reached here.
```

### Network.mock

```lidra
fn mock_network(answers: Map<Text, Text> = [:], never_answers: List<Text> = [], by: fn(Request) -> Answer = no_answer, services: List<Service> = []) -> system.Network
```

Gives a `system.Network` that answers from memory, for tests. It is declared as `mock_network` and called as `system.Network.mock(...)`. Only a test can make one.

| Input | Says |
| --- | --- |
| `answers` | Addresses and the text each answers with, status 200 |
| `never_answers` | Addresses that wait for ever, to test a time limit |
| `by` | A function that answers every address not listed |
| `services` | Mock services, declared with `mock Name at "https://..."` in a tests file. See [Mocks](../testing/mocks.md) |

An address that nothing answers fails with `NetworkError(address, status: None, why: "nothing answers there")`. A mock `system.Network` cannot `serve`.

```lidra
fn price(net: system.Network, clock: system.Clock, tea: Text) -> Text
  fails TooSlow, NetworkError
{
  try clock.within(
    limit: 5.seconds,
    do: fn() { try net.get("{shop}/price/{tea}") },
  )
}
test {
  const net = system.Network.mock([
    "https://shop.example.com/price/green": "4.50",
  ])
  price(net, clock: system.Clock.mock(), tea: "green") == "4.50"
}
test price(
  net: system.Network.mock(
    never_answers: ["https://shop.example.com/price/green"],
  ),
  clock: system.Clock.mock(),
  tea: "green",
) fails TooSlow
```

With `by`, one function answers everything:

```lidra
fn by_path(request: Request) -> Answer {
  match request.path {
    "/price/{tea}" => Answer.text("{tea.characters.count}.00")
    _ => Answer.none()
  }
}
test {
  const net = system.Network.mock(by: by_path)
  price(net, clock: system.Clock.mock(), tea: "black") == "5.00"
  net.ask(Request.to("{shop}/stock")).status == 404
  net.asked().count == 2
}
```

```console
$ lidra test prices.lid
OK: 1 module, 5 functions, 5 tests (5 run)
```

### Network.asked

```lidra
fn Network.asked() -> List<Request>
```

Gives the requests that a mock `system.Network` was asked, in order, so that a test can say what was sent.

```lidra
test {
  const net = system.Network.mock([
    "http://localhost:8080/hello/Ann": "Hello, Ann!",
  ])
  greeting(net, name: "Ann") == "Hello, Ann!"
  net.asked().count == 1
  net.asked()
    .map(fn(request) {
      "{request.method} {request.path}"
    }) == ["GET /hello/Ann"]
}
```

## Request

```lidra
export type Request {
  address: Text
  method: Text
  headers: Map<Text, Text>
  body: Bytes
}
```

A request: what `ask` sends, and what a server's `answer` function is given. It is plain data. For a request that arrives at a server, `address` is the path with its query, such as `/search?q=tea`, and the names of headers are in small letters.

### Request..to

```lidra
fn Request..to(address: Text, method: Text = "GET", headers: Map<Text, Text> = [:], body: Bytes = "".bytes) -> Request
```

Gives a request to an address, with `GET`, no headers and no body unless they are given. With an address alone it needs no names: `Request.to("https://example.com/")`.

When sent, a method that is no HTTP method and a header that holds a line break are refused with `NetworkError`.

### Request.path

```lidra
fn Request.path -> Text
```

Gives the path of the address, without the host and without the query. Read without parentheses. A server usually matches on it, with a text pattern such as `"/hello/{name}"`.

### Request.query

```lidra
fn Request.query -> Map<Text, Text>
```

Gives what follows `?` in the address, as names and values, with `%20` and the like turned back into the characters they stand for. Read without parentheses.

```lidra
terminal.print(try net.get("{home}/search?q=green%20tea"))
```

```text
You asked for green tea.
```

## Answer

```lidra
export type Answer {
  status: Int
  headers: Map<Text, Text>
  body: Bytes
}
```

An answer: what `ask` gives, and what a server's `answer` function gives back. It is plain data.

In an answer that comes from the network, the names of headers are in small letters. A header that comes twice is one text with a comma between, and `set-cookie` with a line break between.

### Answer..text

```lidra
fn Answer..text(text: Text, kind: Text = "text/plain; charset=utf-8", status: Int = 200) -> Answer
```

Gives an answer with a text as its body. `kind` is its `content-type`, such as `"text/html"` or `"application/json"`.

### Answer..none

```lidra
fn Answer..none() -> Answer
```

Gives the answer for what is not there: status 404, with the text `There is nothing here.`

## Reach

```lidra
export type Reach = ThisMachine | Everyone
```

Whom a server listens to, for the `to` input of [`serve`](#networkserve).

## Connection

```lidra
export type Connection native
```

A WebSocket line that stays open, from [`net.connect`](#networkconnect). The `with` that opened it closes it.

### Connection.send

```lidra
fn Connection.send(text: Text) fails NetworkError
```

Sends a text message over the line.

Fails: `NetworkError` when the line broke.

### Connection.messages

```lidra
fn Connection.messages() -> Messages
```

Gives the messages that come over the line, for a `for` to go through. The loop waits for each message and ends when the other side closes the line. Going through them can fail with `NetworkError`, so the `for` says `try`: `for message in try line.messages() { ... }`.

## Messages

```lidra
export type Messages native
```

What `messages()` gives. It has no functions of its own: a `for` goes through it and gets each message as a `Text`.

## NetworkError

```lidra
export error NetworkError(address: Text, status: Option<Int>, why: Text) "{address} could not be used: {why}."
```

The one error of the network.

| Field | Holds |
| --- | --- |
| `address` | The address that was asked, or `port` and a number for `serve` |
| `status` | The status of the answer, where one came: `Some(404)`. `None` where none came |
| `why` | What went wrong, in words |

Some of the words, each from the program `asker.lid`:

```lidra
match net.get("http://ann:secret@localhost:8080/") {
  text => terminal.print(text)
  NetworkError as problem => terminal.print(problem.message)
}
match net.get("ftp://localhost/") {
  text => terminal.print(text)
  NetworkError as problem => terminal.print(problem.message)
}
match net.get("http://localhost:9/") {
  text => terminal.print(text)
  NetworkError as problem => terminal.print(problem.message)
}
```

```text
http://ann:secret@localhost:8080/ could not be used: an address may not hold a name or a password.
ftp://localhost/ could not be used: that is not an http or https address.
http://localhost:9/ could not be used: nothing answers there.
```

Others are `no machine has that name`, `its certificate is not one that this system trusts`, `no secure line could be made`, `the line broke` and `it is not UTF-8 text`.

In a test, an error is compared whole:

```lidra
test greeting(net: system.Network.mock(), name: "Ann") fails NetworkError(
  address: "http://localhost:8080/hello/Ann",
  status: None,
  why: "nothing answers there",
)
```

## Limits on time

No call here gives up by itself. Put a limit around it with [`clock.within`](system.md#clockwithin), which stops the call and fails with `TooSlow`:

```lidra
try clock.within(
  limit: 5.seconds,
  do: fn() { try net.get("{shop}/price/{tea}") },
)
```

While a call waits for the network, a time limit or a stop of its task ends the wait (`OUT-008`).

:::planned
Not in Lidra 0.2.0: plain sockets, mail and other protocols, which are left to libraries, and the network in a `.wasm` file for the command line.
:::

## See also

- [Access: what a program can reach](../guide/access.md): how `main` hands `system.Network` on
- [Mocks](../testing/mocks.md): mock services that behave badly on purpose
- [Recordings and saved results](../testing/recordings.md): tests held to what the real service says
- [JSON](json.md): reading the text of an answer into types
- [Clock, random, environment and the rest](system.md): `clock.within` and `TooSlow`
- [Where a program runs](../platforms/overview.md): what each place offers
