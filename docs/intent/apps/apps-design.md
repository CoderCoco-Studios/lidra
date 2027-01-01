---
prefix: APP
---
# Apps

Status: approved by the owner.

## Context and Design Philosophy

An app is a program that remembers something. It names what it remembers and
lists every action that can change it, so an agent can see all the ways the
program can change without reading any bodies. This is phase 2 of the
[high-level design](../../high-level-design.md): the command-line calculator, and
only the parts of the language it needs. The
[structure design](../structure/structure-design.md) adds how an app keeps its
state between runs, and how one action is run without the terminal.

## The calculator

```
app Calculator "Quick sums in the terminal, with a running total."
  rule safe_divide "Dividing by zero shows a message and keeps the total."
  choice in_order "2, then + 3, then * 4 gives 20. Math-class order (14) lost: people expect a running total."
  choice ten_places "Shows up to 10 decimal places. All 34 digits lost: too long to read. The total still keeps them."
  state total: Decimal = 0

error CannotDivide(total: Text) "Can't divide by 0. Still {total}."

action set(n: Decimal) { total = n }
action add(n: Decimal) { total = total + n }
action subtract(n: Decimal) { total = total - n }
action multiply(n: Decimal) { total = total * n }
action divide(n: Decimal) fails CannotDivide
  keeps safe_divide
{
  if n == 0 { fail CannotDivide(shown(total)) }
  total = total / n
}
action clear() { total = 0 }

fn shown(n: Decimal) -> Text
  keeps ten_places
{
  "{n.round(10)}"
}

fn read(line: Text) -> Action fails NotANumber {
  match line {
    "clear" => clear()
    "+{n}" => add(try Decimal(n))
    "-{n}" => subtract(try Decimal(n))
    "*{n}" => multiply(try Decimal(n))
    "/{n}" => divide(try Decimal(n))
    _ => set(try Decimal(line))
  }
}

fn show(calculator: Calculator) -> Text { shown(calculator.total) }

fn main(terminal: system.Terminal) { terminal.run(read, show) }

test in_order: after [set(2), add(3), multiply(4)] total == 20
test safe_divide: typing ["8", "/ 0"] shows ["8", "Can't divide by 0. Still 8."]
test ten_places: typing ["1", "/ 3", "* 3"] shows ["1", "0.3333333333", "1"]
```

## The parts

**App and state.** `app Name "why"` takes the place of the `module` line, one
to a file, and has the same form. Its `state` lines name what it remembers, each with a type and a
starting value.

**Actions.** An `action` is the only code that can give `state` a new value. It
works on a copy, which replaces the state when the action ends. If it gives back
an error, or meets a bug, the copy is dropped. An action gives nothing else back
and cannot call another action.

Outside an action, writing `add(3)` does not change anything. It makes a value of
type `Action` that says what to do, so reading a line can be tested without
running an app.

A function sees the state only when it is given the app, as `show` is. It cannot
change it.

**Rules and choices.** They are indented under the `app` or `module` line, with a name and a reason.
`keeps name` under a function or action says that its code upholds one, and
`test name:` proves one. Messages about that code or test show the reason. One
without a test is listed by `check` as not proved yet, so that a rule can be
written before the code. The [tool design](../tool/tool-design.md) says which
commands warn or fail for a rule.

**The terminal.** `terminal.run(read, show)` repeats until the input ends. It reads
a line, drops the spaces around it, makes it an action with `read`, runs the action, and prints `show`. If
either step gives back an error, it prints the error's words instead. Blank lines
are skipped. When a person is typing, each line starts with `> `. `read` takes a
`Text` and gives an `Action`; `show` takes the app, gives a `Text` and cannot
fail. These are the only functions passed by name in this phase. A bug in an
action is reported on standard error, and the app carries on with the next line.

**Tests.** `after [actions] name == value` runs actions from the starting state and
compares one piece of state. An action that fails there fails the test. `typing
[lines] shows [lines]` runs `main` with those lines typed. The answer to a line is
everything printed before the next one is read; what `main` prints before the
first line is not compared. `test call fails Error` expects an error. Any test may
start with the name of the rule or choice it proves. A bug fails a test.

## What it needs from the rest of the language

| Part | In this phase |
|---|---|
| Numbers | `Decimal` only, with `+ - * /`, a leading `-` and parentheses. `*` and `/` come before `+` and `-` |
| Limits | 34 digits, and sizes as in IEEE decimal128, up to just under 10^6145. Past that is a bug |
| Braces in a text | Hold any value that is a `Text` or `Decimal`, written without quotes |
| Showing one | `{n}` writes it with no exponent and no zeros at the end. `n.round(places)` rounds to the nearest, ties to even |
| Reading one | `Decimal(text)` takes digits, one point and a leading `-`, with spaces around. Anything else, or more than 34 digits, `fails NotANumber`, whose words are the text in quotes, then `is not a number.` |
| Conditions | `if` with `==` or `!=` between two `Text` or two `Decimal` values, and an optional `else`. With an `else`, it can give a value |
| Matching text | `match` with exact texts, a text ending in `{name}` that captures the rest, and `_`. The first that fits wins, and `_` is required |
| Errors | `error`, `fail`, `fails`, `try` and `match`, as in the [errors design](../errors/errors-design.md). In a `match`, an error's branch gives only its name |
| Memory | Everything made while handling a line is freed before the next, apart from the state |

`Decimal` is written in C with whole-number arithmetic, because Clang on x86 has
no 128-bit decimal type.

## Seeing the intent

`lidra intent file.lid` prints the app or modules, with their rules and choices, as a tree. Under
each it says which code keeps it and which lines hold tests that prove it. It runs
the tests first, because a failing one proves nothing.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| A line that starts with a sign | Changes the total, so `-3` takes 3 away | `-3` starts again from minus three | People type `+3` and `-3` without a space, and both should behave alike |
| Digits shown | Up to 10 decimal places | All 34 | 1 / 3 * 3 would show 34 nines |
| Reading lines | `terminal.run` | A loop in the program | Every terminal app needs the same loop, and one that is written once cannot forget to handle an error |
| Taking text apart | A pattern, `"+{n}"` | Splitting into a list of words | It mirrors how text is put together, and needs no lists |
| Rule with no test | Listed by `check` | An error everywhere | A rule often comes before its code; the list keeps it visible |
| Action used as a value | `Action` | Running it on the spot | The program can then change only where `terminal.run` changes it |

## Open Questions & Future Decisions

### Deferred
1. Recording that the owner approved a goal, rule or choice, so a changed one is
   caught: phase 5, which measures whether intent holds.
2. `lidra why` and the formatter: with the [tool design](../tool/tool-design.md).
