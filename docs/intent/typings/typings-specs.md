---
prefix: TYPING
---
# Typings Specs

## Sources

- [x] **TYPING-001**: The tool shall take each part of a shape from the first of these that has it: the library's own types, the community's types, the library's code.
- [x] **TYPING-002**: Where the community's types are used, the first line of the typings file shall name their package and version.
- [x] **TYPING-003**: Where a JavaScript package has no types, the tool shall list its functions and how many inputs each takes by loading it in a Node that may only read files.
- [x] **TYPING-004**: Where a JavaScript package has no types, the tool shall work out inputs and results from its code, and mark each such line `guess`.
- [x] **TYPING-005**: Where no source says what a result is, the tool shall write `Any`.
- [x] **TYPING-006**: When a better source or a new version of the library is there, the tool may replace a line marked `guess`, and shall not change any other.

## Guesses

- [x] **TYPING-010**: When a call gives an input of another type than a `guess` says, the checker shall accept the call, write `Any` in the guess's place, and warn with what the guess was.
- [x] **TYPING-011**: When a value that comes back does not fit a line marked `guess` or `ai`, the call shall fail and its message shall say that the line is a guess or came from an AI.

## Any

- [x] **TYPING-020**: If `Any` is written anywhere but in a typings file, then the checker shall reject it.
- [x] **TYPING-021**: If a program does anything with an `Any` but read it with `Any.read`, give it to a library's function, or drop it, then the checker shall reject it and show `Any.read`.
- [x] **TYPING-022**: `Any.read` shall give the value as the type that its place wants, or fail with `WrongKind`, which says where and what was found.
- [x] **TYPING-023**: If a typings file for C has `Any` or `guess`, then the checker shall reject it.
- [x] **TYPING-024**: Where a shape has `Any` in an input, the checker shall accept whatever the call gives there that is data.

## Settling

- [x] **TYPING-030**: When `lidra test` runs, the tool shall note the kinds of value that came back for each line that has `guess` or gives `Any`.
- [x] **TYPING-031**: `lidra typings` shall list each line that has `guess` or gives `Any`, with what tests saw, and with a library's name also the places in its code and docs.
- [x] **TYPING-032**: If `ai` has no text that says where the type was found, then the checker shall reject it.
- [x] **TYPING-033**: `lidra guide typings` shall print the typings agent's steps.
- [x] **TYPING-034**: `lidra intent` shall say for each library how many lines are guessed, came from an AI, contradict the library's types, or give `Any`.
