# Trial: can an agent new to Lidra write it?

What is measured and why is in the [kit design](../../intent/kit/kit-design.md).

    LIDRA=target/release/lidra python3 docs/trials/agents/check.py 01-roman folder

checks one finished task. A trial gives an agent the steps in `kit/lidra-author.md`, a folder
with the task's `request.md` and what is in its `start`, and the tool. It never gives it
`check.json`.

## First run, 2026-12-25

Ten agents, Claude Sonnet at its usual settings, one task each, one try each.
**All 10 passed.** The goal was 8.

| Task | Kind | Result | Times it ran `lidra` | Of those, with a problem |
|---|---|---|---|---|
| 01-roman | New program | Passed | 47 | 33 |
| 02-expenses | New, over a file | Passed | 29 | 11 |
| 03-undo | Two commands added to a program | Passed | 21 | 7 |
| 04-repair | A program full of other languages' habits | Passed | 18 | 6 |
| 05-stock | New app, typed commands | Passed | 35 | 14 |
| 06-score | New screen | Passed | 16 | 3 |
| 07-birthdays | New, JSON and dates | Passed | 40 | 15 |
| 08-lines | New, files read side by side | Passed | 47 | 19 |
| 09-offers | A second file, and a rule to add | Passed | 29 | 10 |
| 10-tree | New, a function that calls itself | Passed | 22 | 5 |

A run "with a problem" includes those made on purpose, such as trying a wrong input. Each
agent worked for 39 to 79 seconds.

## Second run, 2026-12-29, before version 0.1

Ten agents new to Lidra again, Claude Sonnet at its usual settings, with the tool as it is released: LLVM and the runtimes inside. **All 10 passed.** The goal was 8. Each worked
for 59 to 116 seconds and used 87,000 to 101,000 tokens. What slowed them down is answered: that `main.start` belongs in a `.tests.lid` file, that `LIDRA_ON=lines` is for apps that
list `terminal`, and where a `choice` stands.

**What this does not show.** One model, one try each time, small tasks. The agents were
told to read nothing but the kit, and nothing enforced it. That the code was good to read
was not judged.

## What slowed them down, and the answer

| Seen | Answer |
|---|---|
| A test that calls `main` | The message says what to do; a line in the guide |
| A branch for the result of a call that gives nothing | The message says to take it out; `lidra guide match` |
| Whether an error from `main` ends the program with exit code 1 | A line in the guide |
| `lidra guide while`, `lidra guide map_together` and `lidra guide Shared` told too little | Every word of the language, every function by its name, and how a value is made can be looked up |
| `"{problem}"`, `"{date}"` | The message gives `{problem.message}`, `{date.to_text()}` |
| Types in a call, `Json.read<List<Person>>(text)` | Its own message |
| A result type on an `fn` without a name; `fails` inside a longer test; a function asked of a range | Their own messages |
| `"-5".words()` gives `5` | A line in the guide |
| Values without their names | None needed: the message gives the whole call, and each agent used it |
| `check` rewrites the file, so an edit by exact text misses | A line in the guide |

These answers came after the run, so it did not measure them.
