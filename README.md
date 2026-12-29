# Lidra

A programming language made for AI to write and understand. Code says why it exists, and the `lidra` tool checks that it still does.

```
goal Shop "People finish their order, because nothing surprises them at the end."
  rule free_from_fifty "An order of 50 dollars or more ships free."

module Shop for Shop

fn shipping(total: Decimal) -> Decimal
  keeps free_from_fifty
{
  if total >= 50 { 0 } else { 5 }
}
test free_from_fifty: shipping(50) == 0
```

An AI that changes this code meets the reason and the rule on the way, and `lidra check` stops it when the rule breaks.

## Get it

On Linux:

```
curl -fsSL https://github.com/CoderCoco-Studios/lidra/releases/latest/download/install.sh | sh
```

On Windows, in PowerShell:

```
irm https://github.com/CoderCoco-Studios/lidra/releases/latest/download/install.ps1 | iex
```

It needs no administrator, and nothing else has to be installed first. Open a new terminal afterwards, which finds `lidra` by itself. `lidra upgrade` takes the newest version. The files alone come with `gh release download --repo CoderCoco-Studios/lidra`. A Mac has to [build it](CONTRIBUTING.md#building-the-tool), and is not tested.

## Try it

Save this as `hello.lid`, and run it with `lidra run hello.lid`:

```
goal Hello "Greet someone. The smallest useful program."

module Hello for Hello

fn greeting(name: Text) -> Text { "Hello, {name}!" }
test greeting("world") == "Hello, world!"

fn main(terminal: Terminal) { terminal.print(greeting("world")) }
```

- **With an AI agent:** ask it to run `lidra guide` and then to write what you want. The [agent file](kit/lidra-author.md) holds the steps for it to follow.
- **With your own eyes:** the [samples](examples) go from a line of text to apps with screens, and the [language reference](docs/reference/README.md) explains everything.

## What it can do

- Programs for the command line, and apps with a screen: in the browser, in a terminal, in a window of their own, and on Android phones.
- Libraries of JavaScript, Python, Java, Rust, Go and C, called from Lidra.
- Native programs, web pages and WebAssembly files to hand to somebody.
- Tests that belong to the rules they prove, with mocks and coverage.

This is version 0.1. It works, and it will still change in ways that break programs. iPhone and macOS come later.

## Questions and problems

Open an [issue](https://github.com/CoderCoco-Studios/lidra/issues). For a security hole, see [SECURITY.md](SECURITY.md). To change Lidra itself, see [CONTRIBUTING.md](CONTRIBUTING.md).

## Thanks

Lidra is inspired by [Linked-Intent Development](https://github.com/jszmajda/lid) (LID) by Jess Szmajda, a way of working with AI agents in which the intent comes before the code and stays linked to it. Lidra takes that idea into the language itself, and is built with LID too.

## License

Lidra is free software under the [GNU AGPL, version 3 or later](LICENSE), with [an exception](LICENSE-EXCEPTION.md): programs that you write in Lidra are yours, under any terms,
and their source can stay private. What Lidra holds of others is in [NOTICES.md](NOTICES.md).
