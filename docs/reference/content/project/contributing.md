---
title: Contributing and the design tree
summary: How to report a problem, build and test the lidra tool, and how a change travels from the design through EARS specs and tests to code.
---

Lidra is designed before it is built. Every behavior of the language and the tool is written down three times, each more exact than the last: in a design, in a list of one-line specs, and in tests. The code comes fourth and points back at the specs. This page says how to report a problem, how to build and test the tool, and how a change travels through that chain.

The page gathers what the repository's `CONTRIBUTING.md`, `SECURITY.md`, `AGENTS.md` and `docs/intent/README.md` say. People and AI agents follow the same steps.

## Before you change anything

Report a problem or an idea as an issue first, at `https://github.com/CoderCoco-Studios/lidra/issues`, so that nobody builds something that will not be taken.

What you send comes under [Lidra's license and its exception](license.md).

## Reporting a security hole

Do not report a security hole as a public issue. Use "Report a vulnerability" on the repository's Security page on GitHub, which only the owner can read. Say what somebody could do with it, and how to see it happen.

Only the newest version gets repairs. `lidra upgrade` takes it.

Of most interest is whatever lets a package, a web page or a sealed library do more than the program allowed, and whatever lets somebody change what `lidra` or its installer fetches.

:::note
One limit is known: on a machine where several people are logged in at once, the others can see the address of a screen that opens in the browser, and be quicker. Show a screen in the terminal or in a window there. See [The browser](../platforms/browser.md).
:::

## Building the tool

The tool is written in Rust. Building needs Rust and nothing else:

```sh
cargo build --release
target/release/lidra run examples/hello.lid
```

A tool built this way has the installed Clang do part of its work. The released tool has LLVM inside and needs no Clang. See [How code becomes a program](../platforms/compilation.md).

What programs need beyond the tool:

| A program that | Needs |
|---|---|
| Uses JavaScript packages | Node |
| Uses Python packages | Python 3.10 |
| Uses Java packages | Java 17, and Maven to build |
| Uses Rust or Go packages | Rust 1.93 or Go to build |
| Seals a library, or is built with `--wasm` or `--page` by a tool without LLVM inside | On Ubuntu: `wabt`, `lld`, `wasi-libc`, `libclang-rt-dev-wasm32`, and for Rust the target `wasm32-wasip1` |
| Opens a window | `libwebkitgtk-6.0-4` on Linux, or WebView2 on Windows, which comes with Edge |
| Runs on a phone | Android's build tools and Java |

## Running the tests

`cargo test` runs all tests, and `cargo test --test page` runs one group. The groups are the files in `tests`, one for each part of the design, such as `kit.rs`, `agents.rs` and `page.rs`. Some need more installed:

| Tests that | Need |
|---|---|
| Draw a page | Node with Playwright and its Chromium |
| Draw in a terminal | tmux |
| Open a window | On Ubuntu: `xvfb`, `xdotool`, `imagemagick`, `libwebkitgtk-6.0-4`, `libgtk-4-1`, `gstreamer1.0-plugins-good`, `at-spi2-core`, `gir1.2-atspi-2.0` |
| Debug | `gdb` and `lldb` |
| Use a phone | `LIDRA_PHONE=1`, `ANDROID_HOME`, and a phone or emulator that is plugged in |

All tests run on Linux for every change. GitHub runs a quick set on Windows once a day when `main` has changed, and all tests on Linux and Windows before a release. See [Release notes](releases.md#how-a-release-is-made).

## Where the code is

A program travels through the compiler from top to bottom.

| Folder in `src` | What it holds |
|---|---|
| `shared` | What every part uses and that belongs to none: names of files and folders, fingerprints, JSON, and the memory of which tests passed |
| `compiler/ast` | Text into a syntax tree: `lex.rs` splits text into words, `reader.rs` builds the tree, `tree.rs` says what it is made of |
| `compiler/check` | The tree into a checked program: every name found, every type known |
| `compiler/steps` | The checked program into steps, one function at a time |
| `compiler/output` | Steps into a program that runs |
| `library` | Lidra's own library: the `.lid` files written in Lidra, and `native`, the part in C, JavaScript and Java, in folders by subject |
| `languages` | Libraries from other languages, one folder each, `imports` for what they all share, and `called` for other languages calling Lidra |
| `tool` | The commands of `lidra`: `command.rs` chooses one, `load.rs` reads the program and `build.rs` builds it |

Beside `src`: `kit` holds [the agent kit](../agents/kit.md), `examples` the sample programs that `lidra guide` prints, `release` the scripts of a release, and `docs` the designs.

## The design tree

Lidra is built with Linked-Intent Development (LID), the way of working that inspired the language. All changes flow in one direction, called the arrow of intent:

```text
High-level design  ->  Designs  ->  EARS specs  ->  Tests  ->  Code
```

| Level | Where it is | What it says |
|---|---|---|
| High-level design | `docs/high-level-design.md`, one document | What Lidra is for: the problem, the goals with their measures, what is left out on purpose, the tenets that settle a tie, and the system as a whole |
| Designs | `docs/intent/<component>/<component>-design.md`, one folder for each component | How one component works and why. Each ends with a table "Decisions & Alternatives" (what was chosen, what was considered, the reason) and a list of open and deferred questions |
| EARS specs | `docs/intent/<component>/<component>-specs.md`, beside the design | One line for each behavior that can be tested, with an ID |
| Tests | `tests/*.rs`, and tests in `src` | Each test names the specs it proves |
| Code | `src` | The entry point of each behavior names the specs it carries out |

The tree has 57 components. The table in `docs/intent/README.md` lists them with the prefix of their spec IDs and what each owns, from `language` (LANG) and `expressions` (EXPR) to `agents` (AGENT) and `kit` (KIT). A component that outgrows one document becomes a design with children below it.

:::why
Lidra asks its users to keep the reason for code beside the code, in goals, rules and choices. The project holds itself to the same idea one level up: no behavior of the tool exists without a sentence that asks for it, and a sentence cannot change without the tests and code below it changing too.
:::

### EARS specs

EARS is the Easy Approach to Requirements Syntax: each requirement is one sentence in one of five shapes, and says "shall". These lines are from the repository:

| Shape | Example |
|---|---|
| Always | **KIT-002**: The guide shall be at most 7,000 bytes, which is under 2,000 tokens. |
| When something happens | **KIT-001**: When `lidra guide` is used, the tool shall print the guide and exit with 0, without needing Clang or a file. |
| While something holds | **SYS-002**: While the tests do not run on a system, the tool shall say there that Lidra is not tested on it yet, and go on. |
| Where a feature applies | **TOOL-011**: Where the file's `module` or `app` line could be read, the tool shall end each problem with that word, the name and the goal, or for a file without a goal of its own, those of the nearest module above that has one. |
| If something goes wrong | **KIT-013**: If `lidra guide` is given a word that Lidra does not have, then the tool shall name the closest one if it differs by one or two characters, list what can be asked for, and exit with 2. |

An ID is the component's prefix and a number. Each line starts with a mark:

| Mark | Meaning | Count on `main` |
|---|---|---|
| `[x]` | Implemented | 1,507 |
| `[ ]` | An active gap: wanted, and not built | 28 |
| `[D]` | Deferred | 38 |

The reference pages of this documentation cite spec IDs in parentheses, such as (`AGENT-007`), so that you can find the sentence behind a rule. To read every spec of one component, search for its prefix in `docs/intent`.

### `@spec` marks

Code and tests point back at the specs with a comment:

```rust
// @spec KIT-013, KIT-014
#[test]
fn a_word_that_is_not_there_gets_the_closest() {
```

The mark stands at the entry point of a behavior: the topmost function or module that owns it, not every helper. When a behavior spans several parts, such as the checker and the command line, each part marks its own entry point. A test is marked where it directly exercises the spec.

So the chain can be walked in both directions. From a sentence in a design, the spec ID leads to the test that proves it and the code that does it. From a line of code, the `@spec` mark leads back to the reason.

## How a change is made

A change walks the arrow from the top, and each step is looked at before the next begins.

1. **Check the high-level design.** Does the change fit the goals and tenets? If it changes one of them, that is settled first.
2. **Write or change the design** of the component. Record what was chosen, what was considered and why, in its table of decisions.
3. **Write or change the EARS specs.** Every change of a design changes its specs.
4. **Look for the edges.** Ask what the new sentences leave open, and settle it in the specs.
5. **Write the tests first**, marked with the spec IDs, and see them fail.
6. **Write the code**, marked with the same IDs, until the tests pass.

A bug fix goes the same way, with no shortcut: find where the behavior left the intent, and change everything from there down.

The rules of the repository for this work:

| Rule | What it means |
|---|---|
| Branches and pull requests | Nothing is committed to `main`. Work on a branch and open a pull request |
| Commit messages | They follow Conventional Commits (`feat:`, `fix:`, `docs:`, `test:`). The changelog of a release and the next version number are made from them |
| Design before code | The high-level design is approved before designs are drafted, and a design and its specs are approved before tests and code for it land |
| Picture first | The owner reviews a one-page visual of a design, with a diagram or a worked example and the decisions that need an answer. The detailed document is written for agents and stays in the repository |
| Docs carry current intent | A document reads as if written fresh today. It tells no history of how it changed. Rejected alternatives go into the table of decisions, not into asides |
| Short documents | The guide has at most 2,000 tokens, the high-level design at most 2,400 words, each component design at most 1,500 |
| One vocabulary | The documents use the words of the high-level design and introduce no synonyms |

For an AI agent, `AGENTS.md` and `CLAUDE.md` at the top of the repository hold these instructions, and `docs/lid/workflow.md` holds the whole LID workflow.

## Trials

Where a design rests on a claim that can be measured, the repository keeps the trial that measured it under `docs/trials`, such as whether an agent new to Lidra can write it and whether rules in the code stop an agent from breaking them. See [How well the kit works](../agents/kit.md#how-well-the-kit-works).

## See also

- [License](license.md)
- [Release notes](releases.md)
- [What works today](stability.md)
- [The agent kit](../agents/kit.md)
- [Intent: goals, rules and choices](../guide/intent.md)
- [About the language reference](../reference/introduction.md)
