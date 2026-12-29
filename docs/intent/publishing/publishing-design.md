---
prefix: PUB
---
# Publishing packages written in Lidra

Status: approved by the owner. That packages are pulled from GitHub only, in a way that an index or a store can take over later, is the owner's decision.

## Context and Design Philosophy

A program can use packages of six other languages ([packages](../packages/packages-design.md)), but not yet one written in Lidra. This
design says how a person shares Lidra code, and how another uses it.

Two things make Lidra packages different. A function reaches only what it is handed, so a package of plain Lidra cannot
touch files or the network by itself. And a package carries its goals, rules and choices, so the one who uses it, and the tool, can
see what a new version changed in meaning, not only in form.

## A package lives in a Git repository

There is no Lidra registry, no Lidra account and nothing to upload. A package is a folder of Lidra files in a Git repository, and a version
is a tag. Go has worked this way since 2018 [R1].

```mermaid
flowchart LR
  A["Ann's folder"] -->|lidra publish --now| T["Tag v1.2.0 in her repository"]
  T -->|lidra add lidra ann/colors| B["Ben's program"]
  B --> L["packages.lock: version and fingerprint"]
```

`"ann/colors"` is the repository `colors` of `ann` on GitHub, and `"ann/tools/colors"` is a folder in the repository `tools`, whose tags are `colors/v1.2.0`. A package
kept elsewhere has a line with an address, as C has: `lidra "colors" 1.2.0 from "https://git.example.com/colors"`. Lidra fetches with
Git, so a private repository works for whoever can read it.

## Making one

```
packages for Colors
  publishes "ann/colors" 1.2.0
    license "MIT"
    module Palettes
  needs lidra 0.4
  lidra "ben/units" 2.0.1
```

- **`publishes`** gives the name and the version. A `license` must follow.
- **What others see** is what the module of the first line exports. Each `module` line adds another file. Exports of any other file
  stay inside the package, and `lidra check` refuses a public function that needs a type from one.
- **An `app` cannot be imported**, so a package has none. It can export views.
- **`needs lidra 0.4`** says the oldest Lidra that it works with. `lidra publish` asks for the line. An older tool refuses the package and says to update.

## Using one

```
lidra add lidra ann/colors
```

```
import shade, Shade from lidra "ann/colors" for Paint
import warm from lidra "ann/colors" module "Palettes" for Paint
  rule gentle "No color of the page is brighter than the background."
```

- **It is ordinary Lidra.** There is no typings file and no wrapped error. A function fails with the errors that it lists.
- **`lidra guide lidra ann/colors`** prints what it offers, with its goals and rules.
- **`lidra add` runs the package's tests** once on this machine, when everything in it is Lidra or sealed. They are given no access. Later its tests are its author's matter.
- **A package still being written** can come from a folder: `lidra "ann/colors" 1.2.0 from "../colors"`. A program with such a line runs, and cannot be published.

## What a package can do to a program

| | A usual npm package | A Lidra package |
|---|---|---|
| While it is fetched | May run a script | Runs nothing |
| Files, network, other programs | Whatever the program can | Only through a value that the program hands it |
| What it brings from other languages | Hidden in the tree | Must be allowed by the program, as below |

Self-spreading attacks on npm in 2025 and 2026 used install scripts and stolen publishing keys [R2]. Lidra has no scripts and no keys of its own.

**What a package brings along is said aloud.** A package can import libraries of other languages. A sealed one, held to its `access`, is
let in and listed. For the rest, the program's own import must say what the package's import says:

```
import thumbnail from lidra "ann/photos" for Album
  access everything "It uses sharp, which runs in Node."
```

The same goes for `unsafe`, and for `scripts` under the package's line. Without it `lidra check` refuses, names the library inside and shows the
line. So a new version cannot quietly begin to use one.

**Files of other languages** in the package's folder come along when they are C, Rust or Go. Python and Java files do not yet.

This is no promise that a package is good. It can give wrong answers, and misuse what it was handed.

## Version numbers mean something

Before publishing, Lidra compares the package with its last version and works out the smallest number that is honest:

| Changed since the last version | Next after 1.2.0 |
|---|---|
| Something public is gone or has another shape, a function has a new error, a type a new field or case | 2.0.0 |
| A public rule is gone or says something else, or more must be allowed | 2.0.0 |
| Something public is new | 1.3.0 |
| Only code inside | 1.2.1 |

What must be allowed is read from the lines under the package's imports. A library in C, Rust or Go is sealed as a rule, so only its `unsafe` counts. If
one stops being sealed, `lidra check` tells the program.

A lower number is refused, with the reason. A higher one is fine. Below 1.0.0 the middle number takes the place of the first. Whether code inside
still does the same, only its tests can say.

`lidra update` shows the one who uses the package the same comparison, rules first:

```
Updated ann/colors from 1.2.0 to 2.0.0.
  rule readable: "Text is readable on every shade." is now "Text is readable on light shades."
  fn shade: also fails BadShade
```

## Publishing

```
$ lidra publish
ann/colors 1.2.0 -> 1.3.0 is ready.
  new: fn blend(a: Shade, b: Shade) -> Shade
  2 files, 3 KB, from https://github.com/ann/colors at 8c1f0de:
    colors.lid
    packages.lid
Others may keep copies of it, as its license (MIT) allows, so it cannot be taken back.
Nothing is sent yet. Publish it: lidra publish --now
```

`lidra publish` changes nothing. It refuses, saying why, when:

1. a file is not in Git, or the commit is not in the repository online;
2. a test fails, or a rule has no test (`lidra test --all`);
3. the version is too low, or already there;
4. a package comes from a folder, or `license` or `needs lidra` is missing;
5. a file looks like a secret, such as `.env` or a private key, or is a link, which not every system has, or is one of Lidra's own notes in `.lid`;
6. a file name would not work on every [system](../systems/systems-design.md).

The tests run on a copy of the commit, so a file that only this machine has is missed there.

`--now` does the same and then pushes the tag with the person's own Git access. **It cannot be undone**, because others may have the version. So the
agent file tells an agent to ask the person first, and Lidra's MCP tool does not offer it.

**Taking a version back.** `lidra publish --withdraw 1.3.0 "It loses the last color."` writes a `withdrawn` line that goes out with the next version. The old one can still be
fetched, so nobody's program breaks, but `add` passes over it and `update` gives the reason.

## Fetching

- **The lock keeps a fingerprint** (SHA-256) of the names and contents of the files as Git holds them, not as a system writes them to disk. If a tag was
  moved, the fingerprint differs and the check stops.
- **One version for each first number.** When two packages ask for 1.2.0 and 1.4.1 of a third, both get 1.4.1, the highest that anyone asked
  for. No newer one is ever chosen, so nothing changes until somebody asks [R3]. 1.4.1 and 2.0.0 are both built in, and their types are different types.
  Below 1.0.0 the second number counts here, as it does for what a version may change.
- **Packages of other languages** go by the same rule, but each is there once: a different first number stops the
  check and names both sides.
- The program's own line may ask for a higher version than any package does, never for a lower one.

## Where packages are pulled from

From GitHub only, for now. The name, the import, the lock and every command would be the same with an index or a store, so one can grow into the next:

| | GitHub only | GitHub and an index | A store, like npm |
|---|---|---|---|
| The author | Pushes a tag | The same | Uploads, with an account there |
| `lidra add lidra ann/colors` gets it from | The author's repository | The index's copy, else the repository | The store |
| Searching | GitHub's search | `lidra find`, and a web page | The same |
| A deleted repository | Gone for new machines | The copy stays | Never matters |
| Someone takes over a dropped name | Not noticed for new versions | Noticed, as below | Cannot happen |
| Who runs it | Nobody | A robot in a public repository, and a person who answers complaints | A service with accounts, storage, guarding and bills |

### What an index would be

```mermaid
flowchart LR
  T["Public repositories with the topic lidra-package"] -->|once an hour| R["A robot: reads new tags, checks them"]
  R --> I["The index: one small file for each package"]
  R --> C["A copy of each version"]
  I --> L["lidra add, find, update"]
  C --> L
```

For each version it keeps the fingerprint, the date, the goal, the license, where the copy is, and the number that GitHub gives a repository. That number changes when
somebody else takes over a dropped name, which nothing else shows: about 15,000 repositories with Go modules stand open to that [R5]. Then the index takes no new
version until a person has looked.

It is served as plain files over the web, read one package at a time. Cargo, Homebrew and CocoaPods each began with a Git repository that every user
copied, and each had to leave it when it grew [R6].

### What has to be right from the first version

| Decided now | So that later |
|---|---|
| `packages.lid` and the lock hold a name, never GitHub's address | A copy can come from elsewhere |
| The fingerprint covers names and contents as Git holds them, and begins with the number of its method | A copy gives the same one. Tried: it does, also where a Windows checkout differs |
| `ann/Colors` and `ann/colors` are one name, written small | The index has one entry, as GitHub has |
| A package must have a license, and `lidra publish` says that others may keep copies | The index may keep them |
| `lidra publish` names the topic | The robot finds packages without asking authors for anything |
| A name without `/` is only for a line with `from` | A store could give out short names one day |

The tool asks the index only about names on its public list, which it fetches whole. So the name of a private package never leaves the machine. If the index cannot be reached, the
repository is asked, and the lock's fingerprint holds in either case.

## Finding one

`lidra find color` lists the packages in GitHub repositories with the topic `lidra-package`, each with its newest version and what the repository says of itself. The first
`lidra publish --now` of a package says to add the topic.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Where packages live | The author's Git repository | A registry of Lidra's own | Someone has to pay for it, guard it and answer for names and abuse, every day, from the first package on |
| | | npm, holding Lidra files | Free, but its names, accounts and keys come too, and people would fetch them with npm by mistake |
| Names | Owner and repository | One short name each | Whoever comes first takes `colors`, and a name one letter off fools people |
| Word before the name | `lidra`, like `js` or `rust` | None | One form for every language |
| Version number | Worked out, and a lower one refused | The author's judgment | Agents and people both forget, and the program that breaks is somebody else's |
| Changed rule | Counts as a break | Only shapes count | A program may lean on the rule. That is what rules are for |
| What it brings | The program repeats it | Shown in a list | A list nobody reads is how such things get in |
| Choosing versions | The highest asked for | The newest that fits | The newest may be an hour old, and the answer would change from day to day |
| Plain `lidra publish` | Only shows | Sends | It cannot be undone |

## Open Questions & Future Decisions

### Deferred
1. The index, once there are packages to keep. Until then, a deleted repository can no longer be fetched on a
   new machine, and the first person to fetch a moved tag cannot notice. Authors can lock tags with GitHub's immutable releases [R4].
2. Importing a library that its author already sealed as a WebAssembly component, and sending the sealed form of a Rust or Go library along,
   so that no Rust or Go is needed.
3. What happens to old packages when the language changes. To settle before Lidra 1.0.

## References

- R1: https://go.dev/blog/supply-chain
- R2: https://unit42.paloaltonetworks.com/monitoring-npm-supply-chain-attacks/
- R3: https://go.dev/ref/mod#minimal-version-selection
- R4: https://docs.github.com/en/code-security/concepts/supply-chain-security/immutable-releases
- R5: https://www.vulncheck.com/blog/go-repojacking
- R6: https://nesbitt.io/2025/12/24/package-managers-keep-using-git-as-a-database
