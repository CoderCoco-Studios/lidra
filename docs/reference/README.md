# Lidra language reference

This is the Markdown copy of a document with pictures that the owner reads and comments on. Changes go there first, then here.

Lidra is a small programming language made for AI to write and understand, because the reasons for the code are part of the code. **Everything here works today, unless it is marked “not built yet”.**

## Where to look

| Page | Open it for |
| --- | --- |
| [Find a word](find-a-word.md) | Every word of the language, A to Z, with a tiny example |
| [Syntax](syntax.md) | The exact form of everything, with rules, pictures and examples |
| [The language](the-language.md) | How to write things: types, `match`, loops, errors, apps |
| [Standard library](standard-library.md) | Text, numbers, lists, dates, files, the internet |
| [Screens](screens.md) | Buttons, looks, motion, charts, video, terminal views |
| [Other languages](other-languages.md) | JavaScript, Python, Java, Rust, Go and C libraries |
| [Tests and the tool](tests-and-the-tool.md) | Commands, tests, mocks, the guide for AI agents |

## What works, and what comes next

**Works today:** the whole language; the standard library; browser, terminal, window; JS, Python, Java, Rust, Go, C; tests, mocks, coverage; the tool, its guide, MCP; programs as WebAssembly; sharing Lidra packages; Linux and Windows; others calling Lidra; Android phones; straight to LLVM; a debugger for Lidra.

**Next:** iPhones; macOS.

Others calling Lidra works on Linux only so far.

## A whole program

```
goal Bill "Split a bill so that nobody feels cheated."
  rule adds_up "The shares add up to the whole bill."
  choice first_pay_more "Leftover cents go to the first people. Rounding up lost: the table would overpay."

module Bill for Bill

error NobodyPays "A bill needs at least one person."

fn split(cents: Int, people: Int) -> List<Int>
  fails NobodyPays
  keeps adds_up, first_pay_more
{
  if people < 1 { fail NobodyPays }
  const each = cents.quotient(people)
  const extra = cents.remainder(people)
  var shares: List<Int> = []
  for person in 1 to people {
    shares = shares.add(if person <= extra { each + 1 } else { each })
  }
  shares
}
test adds_up: split(cents: 1000, people: 3) == [334, 333, 333]
test first_pay_more: split(cents: 5, people: 2) == [3, 2]

fn main(terminal: Terminal) fails NobodyPays {
  for share in try split(cents: 1000, people: 3) { terminal.print("{share}") }
}
```

| Part | Says |
| --- | --- |
| `goal` | Why this file exists |
| `rule` | What must never break |
| `choice` | What was decided, and what lost, so nobody “fixes” it later |
| `fails` | Every error this function can give back |
| `keeps` | Which rules and choices this code upholds |
| `test adds_up:` | The proof of that rule |

Break the code and the message names the rule, not only the line.

## The big ideas

| Idea | In short |
| --- | --- |
| Reasons are code | Goals, rules and choices are checked like the rest. There are no comments |
| Functions, no classes | What a program remembers lives in one `app`, and only its `action`s change it |
| Errors are given back | Never thrown. Every function lists its own, and a caller can’t ignore one |
| Access is handed over | A function reaches files or the internet only if it was given them |
| Values are named | `split(cents: 1000, people: 3)` reads without looking anything up |
| Numbers are exact | 0.1 + 0.2 is 0.3 |
| Data never changes | A change makes a new value, so tasks can’t trip over each other |
| One layout | `lidra check` puts every file in the same form |
