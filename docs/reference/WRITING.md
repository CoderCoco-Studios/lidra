# Writing Lidra's documentation

The documentation reads like that of Kotlin, Rust, TypeScript, Go or Swift: complete,
exact, professionally written, and true. These are the rules every page follows.

## Every example is run

Every code block tagged `lidra` is a whole file, or a fragment of a file, that passed
`lidra check` (and `lidra run` or `lidra test` where output is shown) with the tool built
from the branch. The file is kept under `examples/<section>/<page>/`. Output blocks are the
tool's real output, pasted (long output is trimmed with a line `...`). Error messages are
real ones, produced by a real wrong program. Never write a function, flag, keyword, option
or behavior that the tool, the code or the specs do not show.

Where sources disagree, the truth is, in this order: what the tool does and the code under
`src`; the designs and EARS specs under `docs/intent`; everything else.

## Voice

- Audience: working programmers and AI agents who know another language. Precise, calm,
  direct, second person ("you"), present tense, active voice. No marketing, no jokes, no
  exclamation marks, no "simply", "just", "easy", "powerful". No rhetorical questions.
- Lidra's own words are fixed vocabulary: goal, rule, choice, intent, app, state, action,
  view, look, access, typings, stand-in, mock, recording, place (where an app runs), bug,
  fail/fails, keeps, task, job. Use the words of `docs/high-level-design.md` and the
  reference for Lidra's concepts and do not rename them. When a Lidra word has a well-known
  name elsewhere, give it once in passing on first use ("a choice type, called a sum type or
  tagged union elsewhere"), then use Lidra's word.
- Standard technical terms are welcome where they are exact: expression, statement,
  declaration, parameter, argument, scope, pattern, operator precedence, type inference.
- Define each term where it first appears on a page, or link to where it is defined.
- Explain why, not only what: the reason for a design is part of Lidra's point. Reasons are
  in the designs under `docs/intent` (their "Decisions" tables). State them briefly.
- No history: describe the language as it is. Never "used to", "now", "new in", "we changed".
- Short paragraphs. Prefer a table for parallel facts and a numbered list for steps.
- American spelling. Sentence-case headings. No emoji. No em-dashes; use commas, colons
  or two sentences.

## Markdown rules (the site generator depends on these)

Each file starts with front matter, then the body with NO `# H1` (the title is rendered from
front matter). Use `##` and `###` only.

```
---
title: Errors
summary: One sentence, under 160 characters, saying what the page covers.
---
```

- Code fences are always tagged: `lidra` (Lidra code), `console` (a command with `$ ` and
  its output), `text` (plain output or file listings), `grammar` (grammar productions),
  or the other language's name (`js`, `python`, `java`, `kotlin`, `rust`, `go`, `c`, `json`,
  `sh`, `html`, `css`).
- In `console` blocks write the command as `$ lidra run hello.lid` (never the long path to
  the binary) and the output below it.
- Links to other pages: `[Errors](../guide/errors.md)` or with an anchor
  `[fails](../reference/declarations.md#functions)`. Only link to slugs in nav.txt. Heading
  anchors are the heading in lower case with spaces as hyphens and punctuation dropped.
  Link generously: guide pages link to their reference page and back.
- Notes use fenced divs with exactly these four kinds:

```
:::note
Something worth knowing.
:::

:::warning
Something that will hurt if missed.
:::

:::planned
Not in Lidra 0.2.0. What is designed, and what happens today instead.
:::

:::why
The reason for this design, in two or three sentences.
:::
```

- Tables are GitHub pipe tables. Inside a table cell write `\|` for a bar in code.
- No HTML, no images, no footnotes. Diagrams, where they help, are plain `text` blocks.
- Every page ends with a `## See also` list of 2 to 6 links (guide pages also give the next
  page there).

## Page templates

**Guide and task pages** (start, guide, screens, platforms, interop, packages, testing,
agents): open with one or two paragraphs saying what the thing is and when you use it.
Then sections that each introduce one idea: the smallest whole example, its real output,
the rule in words, a common mistake with the checker's real message. End with See also.
Aim for depth: 700 to 2,000 words a page, more where the subject needs it. A page is done
when a reader needs no other source to use the feature.

**Language reference pages** (reference/*): normative and exhaustive, the style of the Rust
Reference and the Go specification. For each construct: a `grammar` block, then the static
rules (what the checker requires), then run-time behaviour, then one or two examples
(including one the checker refuses, with its real message), then notes. Derive the grammar
from the parser (`src/compiler/ast/reader*`, `lex.rs`), not from the old reference.
Where a rule comes from an EARS spec, you may end the paragraph with its ID in backticks
in parentheses, like (`FLOW-012`), so that agents can trace it. Grammar notation, used by
every reference page:

```grammar
FunctionDecl = [ "export" ] [ "recursive" ] "fn" name "(" [ Params ] ")" [ "->" Type ] { Clause } Block .
Params       = Param { "," Param } .
```

`=` defines, `|` separates alternatives, `[ ]` optional, `{ }` zero or more, `( )` groups,
`"quoted"` is literal text, CamelCase names are productions, lower-case names are tokens
defined in Lexical structure, each production ends with ` .`.

**Standard library pages** (library/*): after a short introduction and a summary table of
everything on the page, one entry per function, method, type or value, each under a `###`
heading that is its name, in this fixed shape: a `lidra` block with the exact signature as
declared in `src/library/core.lid`; one sentence saying what it gives back; details; `Fails:`
the errors it lists; `Access:` what it must be handed, if any; `Runs on:` only where it does
not run everywhere (native, page, wasm, phone); an example with real output. Cover EVERY
exported name in your area of core.lid, not only those in the old reference.

**Command pages** (tool/*): man-page shape. `## Synopsis` (console block), `## Description`,
`## Arguments`, `## Options` (table: option, value, default, effect), `## Files it reads and
writes`, `## Exit status`, `## Examples` (real command and real output), `## See also`. Take
options from `src/tool` (command.rs, options.rs) and from `lidra --help`, and try each.

## Marks for what is not there

Mark with `:::planned` only what is designed and approved but not in the released version,
and say what the released version does instead. Remove the mark in the pull request that
builds the feature.
