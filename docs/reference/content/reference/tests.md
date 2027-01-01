---
title: Test declarations
summary: The grammar and rules of test and speed declarations, the claims a test can make, and what a tests file may hold: mocks, test functions, steps and swaps.
---

A test is a declaration that makes a claim about the program. The checker checks its types
like any other code, and the tool runs it and reports whether the claim holds. Tests stand
in two places: beside the code in a program's own file, and in a tests file next to it.
This page specifies the declarations. The mock values that tests use, such as
`system.Files.mock()` and `main.start`, belong to the standard library and are described under
[Testing](../testing/overview.md).

## Test declarations

```grammar
TestDecl = "test" [ ReasonName ":" ] [ Skipped ] Claim
         | "test" ReasonName Skipped Claim
         | "test" lower_name Block .
Skipped  = "skipped" text [ ":" ] .
Claim    = FailsClaim | ExitsClaim | AfterClaim | TypingClaim | AskingClaim | DoingClaim
         | ForAnyClaim | Block | Expression .
```

A test is a declaration of a file and stands wherever a function may stand. By convention
a short test stands straight under the function it is about. A test is never exported and
has no name of its own.

`ReasonName` is defined in [Intent declarations](../reference/intent.md): the name of a
rule or a choice, with the name of its module and a dot before it when the module stands above
the file's own. A test that starts with such a name proves that rule or choice.

- The name is a rule or choice that the file can see (`APP-022`).
- The colon after the name may be left out before a block and before `skipped`.
- A rule counts as proved only when such a test exists and runs. A rule with no test is
  listed by `lidra check` as not proved yet, and makes `lidra test` fail (`APP-023`).
- `lidra intent` lists each rule with the tests that prove it (`APP-060`).

Calls in a test need no `try`. If a call gives back an error that the test does not
expect, the test fails and shows the error's words (`ERR-008`).

A built program holds no tests. The tool runs them when the file is checked, tested or run:
see [lidra test](../tool/test.md).

### Exits

```grammar
ExitsClaim = Expression "exits" whole_number .
```

The test passes when working the expression out ends the program with that code
(`ACCESS-016`). The program of the tests itself goes on. An exit that a test does not
expect fails it, and the message shows the code and the words.

### A condition

The claim is an `Expression`.

The expression is a `Bool`, and the test passes when it is `true` (`LANG-043`). When it is
a comparison with `==` that fails, the message shows what the left side gave and what was
expected.

```text
x.lid:7:1: test failed
  test label(1) == "items"
  ^
  label(1) gave "item"
  expected "items"
```

```text
x.lid:3:6: a test needs something that holds or not, but this gives an Int
  test 1 + 1
       ^
```

### Fails

```grammar
FailsClaim = Expression "fails" ErrorName [ Arguments ] .
```

The test passes when working the expression out gives back that error. With arguments,
the error's values are equal to them as well.

- The error is one the expression can give back.
- `fails` stands on the line of the expression, and only in a test of one line.

```text
x.lid:5:20: half(4) cannot fail with NotANumber
  test half(4) fails NotANumber
                     ^
```

### After

```grammar
AfterClaim = "after" ListLiteral Expression .
```

The list holds `Action` values, and the expression is a `Bool` that may use the app's
states by their bare names. The tool starts from the app's starting state, runs the
actions in order, and the test passes when the expression then holds (`APP-040`).

- The file declares an app.
- If an action gives back an error, the test fails and shows the error's words
  (`APP-041`).
- Only the app's state is used: a view's own state is not reachable here (`VIEW-114`).

### Typing

```grammar
TypingClaim = "typing" ListLiteral "shows" Expression .
```

Both sides are lists of `Text`, of the same length. The tool runs the program's `main`
with a mock terminal, types each line, and the test passes when the program answers each
line with the text in the same place (`APP-042`).

- The file has a `main` (`APP-044`).
- When the test fails, the message shows the first line whose answer differs
  (`APP-043`).

### Asking

```grammar
AskingClaim = "asking" ListLiteral "shows" Expression .
```

The first list holds calls that an AI agent might make to the program's tools, written as
calls of actions and functions. The tool runs `main` as an agent does, with `mcp` as the
program's words, and the test passes when each call is answered with the text in the same
place. A call of something the program does not offer as a tool is answered with a message
that says so.

- The file has a `main` that asks for `system.Agents`.
- The two lists have the same length.

See [Tools in your own app](../agents/app-tools.md).

### Doing

```grammar
DoingClaim = "doing" Expression "shows" Expression .
```

The first expression is a list of steps on a screen, such as `Press("Add")` and
`Type(into: "Name", text: "Bo")`. The second is a list of `Text`. The tool runs `main`
with a mock of every access it asks for, does the steps in order, and the test passes when
each of the texts is among those the screen then reads (`VIEW-071`).

- The file has a `main` that asks for a `system.Screen` (`VIEW-076`).
- A step that names a label that no element, or more than one, has fails the test, and the
  message lists the labels on the screen (`VIEW-073`).

See [Testing a screen](../screens/testing.md).

### For any

```grammar
ForAnyClaim = "for" "any" AnyName { "," AnyName } Block .
AnyName     = lower_name ( ":" Type [ "in" Expression ] | "in" Expression ) .
```

A `for any` test makes up values, and passes when its block holds for every set of values
tried. Each name is given a type, a source after `in`, or both.

- A type is data: numbers, `Text`, `Bool`, lists, options, records and choice types. A
  function type is refused.
- A source is a range or a list, and each value is picked from it.
- The block is a test block, as below.
- The tool tries 100 sets of values, the same ones on each run, with the values that most
  often break code among them. `lidra test --tries` tries more, from a new seed
  (`TESTLIB-042`).
- For a choice type that the standard library marks for it, such as `Trouble`, every case
  is tried (`TEST-035`).
- When a set of values fails, the message shows the values.

```text
x.lid:3:23: test failed
  test for any n: Int { n < 1000 }
                        ^
  with n = 1000
  n < 1000 gave false
  expected true
```

See [Tests with made-up values](../testing/property-tests.md).

### A block

The claim is a `Block`.

A test block is a block whose statements may be checks. Every statement that is an
expression of type `Bool` is a check, wherever it stands in the block, including inside an
`if` or a loop, where it counts each time it is reached (`TEST-010`).

- The test passes when every check that is reached holds.
- When a check fails, the rest of the test does not run (`TEST-012`).
- A test block has at least one check. One with none proves nothing and is refused
  (`TEST-011`).
- A test block may declare `const` and `var` names and use every statement of a function
  body.
- In a tests file, it may also hold `step` and `swap` statements.

```text
x.lid:3:1: nothing in this test holds or not, so it proves nothing
  test { const sum = 1 + 1 }
  ^
```

### Skipped tests

`skipped` and a reason make a test that is checked and not run (`TESTLIB-030`).

- The reason is not empty.
- The tool lists each skipped test with its reason every time it runs the tests.
- A skipped test proves nothing. A rule whose only test is skipped counts as a rule without
  a test.

## Speed declarations

```grammar
SpeedDecl = "speed" plain_text Block .
```

A `speed` names a piece of code to time. It is not a test: no check in it is counted, and
it never fails. Only `lidra speed` runs it, building the code as a finished program is
built, and prints the time it takes beside the last time measured on the same machine
(`TESTLIB-020`, `TESTLIB-021`). The text says in plain words what is timed, without
braces.

## Example

```lidra
module Bill "Split a bill so that nobody feels cheated."
  rule adds_up "The shares add up to the whole bill."
  choice first_pay_more "Leftover cents go to the first people. Rounding up lost: the table would overpay."

error NoPeople "Nobody is at the table."

fn split(cents: Int, people: Int) -> List<Int> fails NoPeople
  keeps adds_up, first_pay_more
{
  if people <= 0 { fail NoPeople }
  const each = cents.quotient(people)
  const left = cents.remainder(people)
  var shares: List<Int> = []
  for place in 0 until people { shares = shares.add(if place < left { each + 1 } else { each }) }
  shares
}

test split(cents: 1000, people: 4) == [250, 250, 250, 250]
test first_pay_more: split(cents: 1000, people: 3) == [334, 333, 333]
test split(cents: 1000, people: 0) fails NoPeople
test adds_up: for any cents in 0 to 100_000, people in 1 to 12 {
  const shares = split(cents, people)
  shares.sum() == cents
}
test {
  const shares = split(cents: 5, people: 2)
  shares.count == 2
  shares.first() == Some(3)
}
test adds_up skipped "The service it needs is down this week." { split(cents: 1, people: 1) == [1] }

speed "a long table" { split(cents: 1_000_000, people: 500) }
```

```console
$ lidra test bill.lid
OK: 1 module, 1 function, 6 tests (5 run, 1 skipped)
Skipped:
  bill.lid:30  The service it needs is down this week.
$ lidra speed bill.lid
a long table  471 ns ± 4 ns
```

The app below shows the three claims that run an app.

```lidra
app Notes "Keep short notes for a person or an agent."
  rule not_empty "An empty note is never kept."
  state notes: List<Text> = []

error Empty "A note needs some words."

action add(note: Text) fails Empty
  keeps not_empty
{
  if note.trimmed() == "" { fail Empty }
  notes = notes.add(note)
}

action clear() { notes = [] }

fn read(line: Text) -> Action { add(line) }

fn show(all: Notes) -> Text { "{all.notes.count} kept" }

fn main(
  terminal: system.Terminal,
  agents: system.Agents,
  settings: system.Settings,
) {
  if settings.words == ["mcp"] {
    agents.run(tools: [Tool(do: add, why: "Keep a note.")], show)
  } else {
    terminal.run(read, show)
  }
}

test after [add("Milk"), add("Tea")] notes == ["Milk", "Tea"]
test not_empty: after [add("Milk")] notes.count == 1
test typing ["Milk", "Tea"] shows ["1 kept", "2 kept"]
test asking [add("Milk"), clear()] shows [
  "1 kept",
  "There is no tool called clear, only add.",
]
```

## Tests files

```grammar
TestsFile   = "tests" "for" upper_name newline { TestsImport } { TestsItem } .
TestsImport = "import" ImportedName { "," ImportedName } "from" ( "tests" upper_name | upper_name ) newline .
TestsItem   = [ "export" ] ( MockDecl | TestFnDecl )
            | FunctionDecl | TypeDecl | ErrorDecl | ConstDecl | TestDecl | SpeedDecl .
```

A tests file holds the tests that are too long to stand beside the code, and everything
that stands in for the world outside the program. It is named after the program's file:
`kettle.tests.lid` belongs to `kettle.lid`. When a program is checked, the tool reads the
tests file beside each of its files and counts its tests as that file's (`TEST-001`).

Static rules:

- The file starts with `tests for` and the name of the module or app beside it
  (`TEST-002`).
- It has no `module` or `app` line, and no reasons of its own: no `goal`, `rule`
  or `choice` on its declarations. Reasons belong in the program's file.
- It may use every name of its program's file, exported or not, without importing it
  (`TEST-003`).
- It imports from Lidra modules, and from other tests files with `from tests Name`. It does
  not import a library or a file. What its program imports is usable already.
- It declares functions, types, errors and constants for its tests to share. It does not
  declare `main`, actions, views or app state.
- Only a mock or a test function is exported from it, and only another tests file imports
  those (`TEST-005`).
- Nothing in a tests file is part of a built program (`TEST-006`).

The forms in the rest of this section stand only in a tests file. In a program's own file
each is refused (`TEST-004`):

```text
x.lid:6:3: a swap stands only in a tests file, which is shop.tests.lid for shop.lid
    swap price with fn() { 5 } "The price changes."
    ^
```

### Test functions

```grammar
TestFnDecl = "test" "fn" lower_name [ Generics ] "(" [ Params ] ")" [ Result ] Clauses Block .
```

A test function holds setup that several tests share. Only tests, other test functions and
mocks call it.

- It lists no errors. A call in it that gives back an error ends the test that called it,
  as in a test.
- Its body may hold `step` statements straight in it, and `swap` statements.
- With `export`, another tests file imports it with `from tests`.

### Mocks

```grammar
MockDecl    = "mock" upper_name MockTarget "{" { StateDecl } { MockAction newline } "}" .
MockTarget  = "at" plain_text [ "like" plain_text ]
            | "for" LibraryName .
LibraryName = lower_name plain_text [ "module" plain_text ] .
MockAction  = "action" [ upper_name "." ] lower_name "(" [ Params ] ")" [ Result ] Clauses Block .
```

A mock stands in for something outside the program. It has state of its own and actions
that change it, like a small app. Using a mock's name with parentheses, as in `Maker()`,
makes a fresh one that starts from its starting state (`TEST-031`).

A mock **at** an address stands in for a service on the network.

- It has an action `answer` that takes a `Request` and gives an `Answer`. A `system.Network`
  made with `system.Network.mock(services: [maker])` runs it for each request to an address under
  the mock's (`TEST-030`).
- `like` and the name of a recording hold the mock to what the real service said. The
  checker asks a new mock each recorded request in order, and refuses the mock when a
  status, a field or a kind of value differs (`TEST-045`).

A mock **for** a library stands in for a library in another language. `LibraryName` is the
language and the library's name as its import writes them: `js "nodemailer"`. For Python,
`module` and the module's name may follow.

- Each action is a function of the library, with the shape its typings file gives
  (`TEST-050`). A function of one of the library's types is written with the type and a
  dot before its name.
- A function the mock lacks fails a test that calls it (`TEST-051`).
- The mock takes the library's place in a test after a `swap`.

For every mock:

- A test reads the mock's states with a dot, as in `maker.orders`, and never gives them a
  value (`TEST-032`).
- A mock's action lists no errors. If it gives one back, the test fails and shows the
  request or call (`TEST-033`).
- A mock runs its actions one at a time.

### Steps and swaps

```grammar
StepStmt = "step" text Block .
SwapStmt = "swap" lower_name "with" Expression text
         | "swap" LibraryName "with" Expression .
```

A `step` names a part of a test. Its block is a test block.

- A step stands straight in the block of a test, a `for any`, a test function or a
  `speed`, not inside an `if`, a loop or another step.
- A name made in a step is usable in the steps after it (`TEST-013`).
- When a test with steps fails, the message lists the steps in order as `ok`, `failed` or
  `not run` (`TEST-014`).

A `swap` puts something else in the place of a function or a library until the test ends.

- `swap function with value "why"` makes each call of that function of the program run the
  function value instead, in every task (`TEST-060`). The new function has the same
  inputs, result and errors, and the reason is required (`TEST-061`).
- `swap language "library" with mock` sends each call of that library to the mock
  (`TEST-052`). It takes no reason.
- A test that proves a rule does not swap a function that keeps that rule
  (`TEST-062`).
- A swapped function is not one that works out a `const` of the file (`TEST-063`).
- `lidra intent` lists the mocks and swaps that each rule's tests use (`TEST-070`).

```lidra
tests for Kettle

export mock Maker at "https://maker.example.com" {
  state orders: List<Order> = []

  action answer(request: Request) -> Answer {
    const order: Order = Json.read(request.body.to_text())
    const known = orders.any(fn(old) { old.id == order.id })
    if not known { orders = orders.add(order) }
    Answer.text("ok")
  }
}

export test fn sample() -> Order { Order.mock(id: "A-1") }

test once: for any trouble: Trouble {
  const maker = Maker()
  const net = system.Network.mock(services: [maker])
  const clock = system.Clock.mock()
  const order = sample()

  step "the maker has a bad day" {
    maker.becomes(trouble)
    match send(net, clock, order) {
      NoAnswer => {}
    }
  }
  step "the maker is well, and the order is sent again" {
    maker.becomes(Fine)
    send(net, clock, order)
    maker.orders.count == 1
  }
}

test says_so {
  const maker = Maker()
  maker.becomes(Down)
  const program = main.start(net: system.Network.mock(services: [maker]))
  match program.ended() {
    Some(ran) => ran.code == 1
    None => false
  }
}

test {
  swap price_today with fn(_) { 10 } "The real price changes every day."
  const program = main.start(net: system.Network.mock(services: [Maker()]))
  program.read() == ["Ordered for 10."]
}
```

```console
$ lidra test kettle.lid
OK: 1 module, 6 functions, 3 tests (3 run)
```

Another tests file imports the exported mock and test function:

```lidra
tests for Shop

import sample, Maker from tests Kettle

test {
  const maker = Maker()
  maker.orders == []
  label(sample()) == "1 x kettle (A-1)"
}
```

A tests file whose first line names another module is refused:

```text
x.tests.lid:1:11: a tests file starts with the name of the file beside it
  tests for Y
            ^
  try: tests for X
```

```text
x.tests.lid:5:5: a step stands straight in a test, not inside something else
      step "inside" { f() == 1 }
      ^
```

## Untested code

A function, action or view that no test can run says so with an `untested` clause and a
reason, as its last clause. The clause belongs to the function's declaration and is
specified in [Declarations](../reference/declarations.md).
[Coverage and broken lines](../testing/coverage.md) describes how the tool uses it.

## See also

- [Testing overview](../testing/overview.md)
- [Tests beside the code](../testing/short-tests.md)
- [Tests files and long tests](../testing/tests-files.md)
- [Mocks](../testing/mocks.md)
- [lidra test](../tool/test.md)
- [Intent declarations](../reference/intent.md)
