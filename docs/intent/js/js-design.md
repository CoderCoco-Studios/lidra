---
prefix: JS
---
# JavaScript libraries

Status: approved by the owner.

## Context and Design Philosophy

Any package on npm, and Node's own modules, work as published, through the Node that is on the
machine. The [imports](../imports/imports-design.md) design says what an import looks like.
This one says how the JavaScript side is read, called and held back. Figures come from
[trials](../../trials/libraries/README.md).

## Reading its types

Types come from the package's TypeScript declarations, or from its `@types` package. Lidra
reads them with TypeScript's own compiler, which npm fetches once into Lidra's folder for
caches. Only checking a new or changed import needs it: a program that runs does not.

| TypeScript | Shape |
|---|---|
| `string`, `boolean`, `bigint` | `Text`, `Bool`, `Int` |
| `number` | `Int` where the program gives one, otherwise `Float`. A result is `Float` |
| `T \| undefined`, `T \| null`, `x?: T` | The type itself where the program always gives it, otherwise `Option<T>` |
| `T[]`, `Record<string, T>` | `List<T>`, `Map<Text, T>` |
| `Promise<T>` | `T`: the call waits |
| `Uint8Array`, `Buffer`, `Date` | `Bytes`, `Time` |
| An object with only values | A record with the name that it has there. A field named like one of Lidra's own words, such as `type`, is left out |
| A class, or an object with functions | A held `type` |
| An object of options | `options { lower: Bool }`: each is named at the call like any input |
| One of several, such as `string \| Buffer` | The one that the program gives |
| One of several texts, `"asc" \| "desc"` | `"asc" or "desc"`: a `Text`, checked to be one of them when it is written in the call |
| `...words: string[]` | `each words: List<Text>`: the call gives one list |
| A generic type, `T` | The same: `fn chunk<T>(array: List<T>, size: Int) -> List<List<T>>` |
| `(item: T, at: number) => unknown` | `fn(T) -> Any`, with as many inputs as the program's function takes |
| `any`, `unknown`, or a result of several kinds | `Any`, or a guess from the code ([typings](../typings/typings-design.md)) |

In ten libraries, 217 of 581 functions mapped with nothing left open. Generic types stopped most of the
others, nearly all of them in lodash and marked. One of several kinds came next, and the call
itself answers that.

An import names a function (`slugify`), a class (`Database`) or a member of what the package
exports (`marked.parse`, imported as `parse`). The default export is used where it has the name asked for or the package's own name, and where the typings call it `"default"`, as Lidra does for a name that only the types have.

## Running

One Node serves all JavaScript imports of a program, because one library's objects are often
given to another. Where a call to it can be reached, it starts in the background as `main` begins, loads
the imported libraries, and ends with the program ([libraries](../libraries/libraries-design.md)). A first call then takes
under 1 ms, and waits only if the program calls sooner than Node is ready.

- **Messages** are lines of JSON, with bytes sent raw behind them. Each has a number, so many
  calls run at once: 20 that each wait 200 ms took 202 ms together.
- **A call costs about 60 µs**, or 5 µs each when many are sent without waiting.
- **A function given to a library** has to return at once, as JavaScript expects. While it
  waits for Lidra, the helper reads its messages directly and keeps those of other calls for afterwards. Between
  calls it listens through Node, so timers and connections carry on.
- **The function says how many inputs it has**, since some libraries look.
- **What a library prints** goes to standard error, never into the program's own output.

## Holding it back

Node starts with its permission mode on. Unless the import says more, a library may read its
own packages and nothing else.

| Line | Allows |
|---|---|
| None, or `access none` | Nothing |
| `access Files`, `access Programs` | That |
| `access Network` | The network, where Node can refuse it |
| `access Browser` | The library runs on the page and not in Node ([webjs](../webjs/webjs-design.md)) |
| `access everything "reason"` | All, native code included |

A library that tries more fails with an error that names the line to add:

```
sharp needs native code
  try: access everything "why this program trusts it"
```

- **It guards against accidents only.** Node says itself that its permissions do not stop
  malicious code.
- **Node 22 cannot refuse the network.** `lidra check` says so for a program that runs on it.
- **One Node means one list**: what one import may do, the others can do too. `lidra intent`
  shows the whole list.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Reading types | TypeScript's compiler | A reader of our own | The type language is large and changes each year |
| Options | Named at the call | A record made for each call | The call reads like any other in Lidra |
| Access when nothing is said | None | All, with a warning | A library that needs more fails at the first test, so the line gets written when it matters |
| How many Nodes | One | One for each library | 37 MB each, and objects could not pass between them |
| Messages | JSON | gRPC | Slower and with 35 packages more, in an earlier trial |

## Open Questions & Future Decisions

### Deferred
1. Bun and Deno in place of Node.
2. Streams, and lists that arrive piece by piece.
3. Giving a function that asks for a `bigint` one. It gets a `number`, and most such functions refuse that.
