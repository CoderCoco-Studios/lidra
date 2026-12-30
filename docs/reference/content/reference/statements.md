---
title: Statements
summary: The statements of a block: const and var, assignment, for, while, expression statements, return, break and continue, and how lines end.
---

A statement is one step of a block. A block is the body of a function, an action, a view, a
test, a loop, a branch or a function value. This page specifies each kind of statement, how
a block gives its value, and how one statement is told from the next.

## Blocks and lines

```grammar
Statement = NameStmt | Assignment | ForStmt | WhileStmt | ExprStmt .
```

`Block` is defined in [Declarations](../reference/declarations.md) as `"{" { Statement } "}"`.
Three more statements exist in particular places: a view's element with children
([Views](../reference/apps-and-views.md#views)), and `step` and `swap` in a tests file
([Test declarations](../reference/tests.md#steps-and-swaps)).

Statements are separated by line breaks. There is no `;`.

- Each statement of a block after the first starts a new line.
- A block with one statement may stand on one line: `{ total += 1 }`.
- A statement ends at a line break, unless the break is inside `( )` or `[ ]`, the line
  ends with an operator whose right side is missing, or the next line starts with `.`
  (`EXPR-090`). See
  [Operators and line breaks](../reference/expressions.md#operators-and-line-breaks).
- The `{` that opens a block stands on the line of what it belongs to. The one exception is
  a function, action or view whose clauses (`fails`, `goal`, `rule`, `choice`, `keeps`,
  `ends`, `untested`) stand on lines of their own: its `{` then starts a line
  (`EXPR-092`, `LANG-028`).
- A block is not a statement by itself. Braces group statements only as part of an `if`,
  `match`, loop, `with`, `together`, function or test.

`lidra check` rewrites each file in Lidra's one layout before it checks it: one statement
on a line, two spaces of indentation for each level of nesting, and a short block kept on
one line (`LANG-060` to `LANG-067`). The layout changes only spaces, line breaks, trailing
commas and two short forms. [Layout and naming conventions](../guide/style.md) describes
it.

```text
x.lid:6:19: expected a line break or }, but found const
    const more = n  const most = more
                    ^
```

```text
x.lid:5:22: { goes at the end of this line
  fn next(n: Int) -> Int
                       ^
```

### The value of a block

The value of a block is the value of its last statement, when that statement is an
expression that gives a value (`LANG-023`). This is how a function gives its result, and
how the blocks of an `if` and the branches of a `match` give theirs.

- Every statement before the last gives nothing. An expression there whose value nothing
  uses is refused (`LANG-025`).
- The last statement of a function's body has the function's result type, or gives nothing
  when the function declares none (`LANG-024`).
- An empty block is refused wherever it is written, except as `{}` after `=>` in a `match`,
  which is a branch that does nothing (`FLOW-019`, `LANG-027`).
- No statement follows, in the same block, one that always leaves by `return`, `break`,
  `continue`, `fail` or `bug` (`FLOW-045`).

```text
x.lid:6:3: this gives an Int that nothing uses
    n + 1
    ^
```

```text
x.lid:8:3: this never runs, because return always leaves before it
    n
    ^
```

## Const and var

```grammar
NameStmt = ( "const" | "var" ) lower_name [ ":" Type ] "=" Expression Choices .
```

A `const` statement names a value for the rest of its block. A `var` statement declares a
variable: a name whose value later statements of the same function may change. `Choices`
is zero or more `choice` lines under the statement, indented further than it (see
[Intent declarations](../reference/intent.md)).

Static rules:

- The value is required. There is no declaration without a value.
- With a type written, the value has that type, and number literals and empty collections
  take it. Without one, the name has the type of the value. If neither says what an empty
  list, an empty map or `None` holds, the statement is refused (`EXPR-005`).
- The name is new: no other local name, parameter, function, constant or imported name
  usable at that place has it. One name means one thing, so an inner block cannot reuse an
  outer name.
- The name is used somewhere after it. `const _ = expression` works the expression out and
  drops its value, for a call whose result is not needed (`EXPR-094`).
- A `const`, and every part of it, is never given a new value (`LANG-050`).
- A `var` is given a new value somewhere after it. One that never changes is refused, with
  the advice to write `const` (`LANG-052`).
- A `var` stands only inside a function, action or test. Outside one, `var` is refused
  (`LANG-051`). A view has no `var`.
- The value is not a `for` or a `while`, which give no value (`FLOW-037`).
- A value that must be closed is named by `with`, not by `const` or `var`
  (`FLOW-052`).

The scope of the name is the rest of the block it stands in, including blocks nested in
it. A `var` is not usable inside a function value, and a `together` block does not change
one from outside it. See [Names and scopes](../reference/names-and-scopes.md).

At run time, giving a value to a name gives it its own value. Later changes to either the
name or the value it came from do not affect the other (`LANG-053`).

```text
x.lid:6:7: more never changes, so it is a const
    var more = n + 1
        ^
```

```text
x.lid:7:9: more is already a const on line 6, and one name means one thing
    const more = more + 1
          ^
```

```text
x.lid:6:9: more is never used
    const more = n + 1
          ^
  try: _ in its place, or take it out
```

:::why
A reader who sees `const` knows the value without reading on, and a reader who sees `var`
knows to look for the change. Because the checker enforces both, the word is never out of
date.
:::

## Assignment

```grammar
Assignment = Expression AssignOp Expression .
AssignOp   = "=" | "+=" | "-=" | "*=" | "/=" .
```

An assignment gives a variable, or a part of one, a new value. `a += b` means
`a = a + b`, and likewise `-=`, `*=` and `/=`. `lidra check` writes `n = n + 1` in the
short form (`EXPR-063`).

The left side is one of (`EXPR-060`):

| Target | Example | Meaning |
| --- | --- | --- |
| A `var` | `total = 0` | The variable has the new value |
| A state, inside an action | `count += 1` | The state has the new value when the action ends without an error |
| A `shared` parameter | `basket = basket.add(line)` | The caller's variable has the new value when the function ends without an error |
| A field of one of these | `order.note = Some("Later")` | The record is as before, with that field replaced |
| An item of a list | `prices[0] = 9` | The list is as before, with that item replaced |
| An entry of a map | `seen[word] = 1` | The map has that key with that value, added if it was not there |
| Any chain of these | `mine.prices[0] = 9` | Each level is replaced in turn |

Static rules:

- A `const`, a parameter that is not `shared`, and a state outside an action are refused
  as targets (`LANG-050`, `APP-003`).
- The new value has the type of the target.
- An assignment is a statement. It is refused inside an expression, including a condition,
  where the checker suggests `==` (`EXPR-061`).
- `+=`, `-=`, `*=` and `/=` need numbers, as the operators do. Because dividing whole
  numbers gives a `Decimal`, `/=` on an `Int` variable is refused.
- `/=` cannot fail, so its divisor is one the checker can see is not zero. Otherwise write
  `=` with `try` (`EXPR-062`).
- `+=` and the other short forms on a map entry are refused, because the entry may not be
  there. Write the lookup with `else`.

At run time:

- Assigning to a part never changes any other value. A record or list that was copied
  from the variable earlier, or that the variable was copied from, stays as it was
  (`LANG-053`).
- Assigning to a position that a list does not have is a bug.

```text
x.lid:7:3: more is a const, so it never changes
    more += 1
    ^
```

```text
x.lid:7:11: people may be 0 here, and /= cannot fail
    each /= people
            ^
  try: each = try each / people
```

```text
x.lid:7:3: seen[word] may not be there to change
    seen[word] += 1
    ^
  try: seen[word] = (seen[word] else 0) + 1
```

Functions of the standard library never change the value they are called on
(`VAL-003`). `names.add("Bo")` gives a new list, and a statement that drops it is refused:

```text
x.lid:6:3: names.add("Bo") gives a new List<Text>, and nothing keeps it
    names.add("Bo")
    ^
```

## For

```grammar
ForStmt = "for" lower_name [ "," lower_name ] "in" [ "try" ] Expression [ "keyed" Expression ] Block .
```

A `for` runs its block once for each item of a collection (`FLOW-030`). Either name may be
`_` when it is not needed.

| Collection | One name | Two names | Order |
| --- | --- | --- | --- |
| `List<T>` | The item | Position from 0, then the item | In order |
| `Map<K, V>` | The key | Key, then value | The order the keys were added |
| `Set<T>` | The item | Refused | The order the items were added |
| A range, `a to b` or `a until b` | The number | Refused | From the start upward |
| `Queue<T>` | The item | Refused | As items are taken, until the queue is finished |
| `Pool<T>` | The item | Refused | |
| What a library function gives to be gone through, such as `file.lines()` | The item | Refused | As the function says |

Static rules:

- The collection is one of the above. A `Text` is refused, with the advice to use its
  `characters` (`FLOW-033`). A number, an `Option` and a record are refused.
- Two names are for a list and a map only (`FLOW-031`).
- When going through the collection can fail part way, as reading the lines of a file
  can, `try` stands after `in`. When a step fails, the loop ends and the function gives
  back the error (`FLOW-034`).
- `keyed` belongs to a `for` in a view, where it is required. In other code it is refused.
  See [Views](../reference/apps-and-views.md#views).
- A `for` gives no value and is refused where a value is expected (`FLOW-037`).
- The block does something: an empty one is refused, and its last statement gives nothing.

At run time, the collection is worked out once, before the first turn. Code inside the
loop that gives a new value to the variable the collection came from does not change what
the loop goes through (`FLOW-032`). A range whose start is above its end runs the block no
times.

```text
x.lid:7:12: for cannot go through a Text. Its characters can be, with name.characters
    for _ in name { count += 1 }
             ^
```

```text
x.lid:6:15: for gives no value, so it stands on a line of its own
    const all = for n in numbers { n * 2 }
                ^
```

## While

```grammar
WhileStmt = "while" Expression Block .
```

A `while` tests its condition before each turn, runs its block when the condition holds,
and ends when it does not (`FLOW-035`).

- The condition is a `Bool` (`EXPR-015`).
- The condition may use `is` with a pattern that makes names. Those names are usable in
  the block (`EXPR-041`).
- A `while` gives no value, and is refused in a view.

## Expression statements

```grammar
ExprStmt = Expression .
```

An expression may stand as a statement in three cases:

- It is the last statement of a block, and its value is the value of the block.
- It gives nothing: a call of a function with no result, an `if` without `else`, a `match`
  whose branches give nothing, a `with` or a `together`.
- It leaves: `return`, `break`, `continue`, `fail` or `bug`.

Any other expression statement has a value that nothing uses, and is refused. To call a
function for what it does and drop what it gives, write `const _ = call()`.

In a view, an expression statement that gives a `View` is what the view shows.

## Return, break and continue

```grammar
JumpExpr = "return" [ Expression ] | "break" | "continue" .
```

These three are expressions in the grammar, so that they may stand as the right side of
`else` and as a branch of a `match`. They give no value and fit where any type is
expected.

### Return

`return` ends the function, action or function value that it stands in. With an
expression, it gives that value back as the result (`FLOW-040`).

- The value has the function's result type. A function with no result uses `return` alone,
  and a function with a result always gives one (`FLOW-042`).
- `return` is for leaving early. Where its value would be the result anyway, as the last
  statement of the body, it is refused (`FLOW-041`).
- `return` does not leave a `together` block (`TOG-006`), and is refused in a view.
- A `with` block that `return` leaves closes what it named first (`FLOW-051`).

```text
x.lid:5:26: return is for leaving early, and this is the result anyway
  fn next(n: Int) -> Int { return n + 1 }
                           ^
```

### Break and continue

`break` ends the nearest `for` or `while` around it. `continue` starts that loop's next
turn: the next item of a `for`, or the test of a `while` (`FLOW-036`).

- Either one outside a loop is refused.
- A function value is a function of its own. `break` and `continue` inside it do not reach
  a loop around it.
- Neither leaves a `together` block.

```text
x.lid:6:14: break leaves a loop, and there is none here
    if n > 3 { break }
               ^
```

## Example

```lidra
goal Tally "Show the statements of a block."

module Tally for Tally

type Basket {
  owner: Text
  prices: List<Decimal>
}

fn total(prices: List<Decimal>) -> Decimal {
  var sum = 0.0
  for price in prices { sum += price }
  sum
}

fn numbered(names: List<Text>) -> List<Text> {
  var lines: List<Text> = []
  for place, name in names { lines = lines.add("{place + 1}. {name}") }
  lines
}

fn stock(counts: Map<Text, Int>) -> Int {
  var all = 0
  for _, count in counts { all += count }
  all
}

fn evens(up_to: Int) -> List<Int> {
  var found: List<Int> = []
  for n in 1 to up_to {
    if n.remainder(2) != 0 { continue }
    if found.count == 3 { break }
    found = found.add(n)
  }
  found
}

fn halvings(start: Int) -> Int {
  var left = start
  var turns = 0
  while left > 1 {
    left = left.quotient(2)
    turns += 1
  }
  turns
}

fn renamed(basket: Basket) -> Basket {
  var mine = basket
  mine.owner = "Bo"
  mine.prices[0] = 9
  mine
}

fn counted(words: List<Text>) -> Map<Text, Int> {
  var seen: Map<Text, Int> = [:]
  for word in words { seen[word] = (seen[word] else 0) + 1 }
  seen
}

fn first_long(words: List<Text>) -> Option<Text> {
  for word in words {
    if word.characters.count > 3 { return Some(word) }
  }
  None
}

test total([1.5, 2]) == 3.5
test numbered(["Ann", "Bo"]) == ["1. Ann", "2. Bo"]
test stock(["tea": 3, "milk": 2]) == 5
test evens(100) == [2, 4, 6]
test halvings(16) == 4
test renamed(Basket(owner: "Ann", prices: [1, 2])) == Basket(owner: "Bo", prices: [9, 2])
test counted(["a", "b", "a"]) == ["a": 2, "b": 1]
test first_long(["tea", "milk"]) == Some("milk")
```

```console
$ lidra test tally.lid
OK: 1 goal, 8 functions, 8 tests (8 run)
```

## See also

- [Expressions](../reference/expressions.md)
- [Patterns](../reference/patterns.md)
- [Declarations](../reference/declarations.md)
- [Names and values](../guide/values.md)
- [Repeating: for and while](../guide/repeating.md)
- [Changing data](../guide/changing-data.md)
