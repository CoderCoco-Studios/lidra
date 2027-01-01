---
title: Coming from another language
summary: How familiar things from TypeScript, Python, Rust, Go, Kotlin, Java and Swift are written in Lidra, and what will surprise you, with checked examples.
---

Lidra is built from parts you know: functions, records, lists and maps, loops and pattern matching. What differs is a short list of things it leaves out and a shorter list of things it adds. This page first shows what surprises everybody, then has a section for each of six languages with a side-by-side table and one whole program.

Every Lidra program on this page was checked and run, and every message is the checker's own. The messages are worth reading: when you type a habit from another language, the checker usually names the Lidra form.

## What surprises everybody

| You look for | Lidra has | Why |
| --- | --- | --- |
| Classes, methods, inheritance | `type` for data, plain functions, and one `app` for state | A method can change hidden state. An action is the only code that changes an app's state |
| Exceptions | Errors given back: `fails`, `fail`, `try`, `match` | A throw is invisible where a function is called |
| `null`, `nil`, `None` as a value of every type | `Option<T>`, only where something may be missing | The checker makes you deal with the missing case |
| Comments | `goal`, `rule`, `choice` | Nothing checks a comment |
| Positional arguments | Named arguments for calls with two or more values | A call reads without opening the function |
| Floating point by default | Exact `Int` and `Decimal`, with `Float` by name | 0.1 + 0.2 is 0.3 |
| Opening a file or a socket from anywhere | Access handed to `main` and passed on | A function's parameters say everything it can reach |
| Changing a list or record in place | A change gives a new value | Values can be shared between tasks without locks |
| Overloading, shadowing | One name means one thing | A name never needs a second look |

### No classes

Data is a `type`. Behavior is functions that take the data. Functions of the standard library are called with a dot, as in `name.uppercase()`. Functions you declare are called by name:

```text
habit.lid:6:13: double is a function of this program, so it is called by its name
    const n = 4.double()
              ^
  try: double(4)
```

State that outlives a call belongs to the one `app` of a program, and only its `action`s change it. A `var` outside a function is refused:

```text
habit.lid:3:1: a var lives inside one function. Outside, use const, or a state in an app
  var count = 0
  ^
```

See [Apps: state and actions](../guide/apps.md) and [Reusing types](../guide/reusing-types.md), which covers what inheritance and interfaces are used for elsewhere.

### No exceptions

A function lists the errors it can give back, and the caller must do something with each call that can fail. Forgetting is a problem at check time, not a crash later:

```text
habit.lid:11:13: half(4) can fail with Empty, and main does not list it
    const h = half(4)
              ^
```

Write `try half(4)` to pass the error on to your own caller, and list it after `fails`. Or `match` on the call, with a branch for the result and one for each error. There is no `catch` that takes everything, and no `finally`: a [`with` block](../guide/closing-things.md) closes what it opened however the block is left. See [Errors](../guide/errors.md).

### No null

```text
habit.lid:3:21: nothing here is called null
  fn name() -> Text { null }
                      ^
```

A `Text` is always a text. Where a value may be missing, the type says so, and the checker does not let an `Option<Text>` pass as a `Text`. Indexing a list is such a place:

```text
habit.lid:5:18: print needs a Text, but got an Option<Text>
    terminal.print(names[0])
                   ^
  try: names[0] else ...
```

`names[0] else "nobody"` supplies a value, `names[0] else fail Empty` or `else return` leaves, and `if names[0] is Some(first) { ... }` runs only when something is there.

### No comments

```text
habit.lid:4:3: Lidra has no comments. Put the reason in a goal, rule or choice, where it is checked
    // say hello
    ^
```

What a file is for stands on its `module` line. "This must stay true" is a `rule` with a test. "This looks odd and is deliberate" is a `choice` that names what lost. See [Intent](../guide/intent.md#no-comments).

### Named arguments

```text
habit.lid:5:55: price takes 2 values, so each needs its name
  fn main(terminal: system.Terminal) { terminal.print("{price(3, 2.50)}") }
                                                        ^
  try: price(cups: 3, each: 2.50)
```

A call with one argument needs no name. With two or more, each is named, in the declared order. A variable spelled like its parameter stands alone, so `price(cups, each: 2.50)` is complete.

### Exact numbers

`7 / 2` is `3.5`, a `Decimal`, and `0.1 + 0.2 == 0.3` is true. Whole-number division is asked for by name:

```text
habit.lid:3:26: half should give an Int, but its last line gives a Decimal
  fn half(n: Int) -> Int { n / 2 }
                           ^
  try: try Int(n / 2)
```

Write `n.quotient(2)`, with `n.remainder(2)` in place of `%`. Nothing converts between number types without being asked. `Float` exists for measurements and math, and `==` refuses it:

```text
habit.lid:6:6: == cannot compare a Float, because two sums that should be equal rarely are. Use near
    if x + y == 0.3 {
       ^
  try: a.near(other: b, within: 0.001)
```

### Access is handed over

There is no global `print`, `open`, `fetch`, `now` or `random`.

```text
noprint.lid:4:3: there is no function called print
    print("making a greeting")
    ^
```

`main` asks for a `system.Terminal`, `system.Files`, `system.Network`, `system.Clock` or `system.Random` in its parameters and passes each to the functions that need it. A function without a `system.Files` parameter cannot touch the disk, and a test hands in `system.Files.mock(...)`. See [Access](../guide/access.md).

### Values do not change

```text
habit.lid:5:3: names.add("Bo") gives a new List<Text>, and nothing keeps it
    names.add("Bo")
    ^
```

`add` gives a new list. Keep it: `names = names.add("Bo")` on a `var`, or a new `const`. This costs less than it sounds, because a value that nobody else holds is changed in place. See [Changing data](../guide/changing-data.md) and [Memory](../guide/memory.md).

### Small spellings

| Elsewhere | In Lidra | The checker says |
| --- | --- | --- |
| `a && b`, `a \|\| b`, `!a` | `a and b`, `a or b`, `not a` | `Lidra writes && as and` |
| `a ? b : c` | `if a { b } else { c }` | `Lidra writes a ? b : c as if a { b } else { c }` |
| `n++` | `n += 1` | `Lidra writes n++ as n += 1` |
| `"a" + "b"` | `"{a}{b}"` | `+ adds numbers, but got a Text. To join texts, put them in braces` |
| `;` | A line break | `Lidra does not use ;` |
| `let`, `val`, `:=` | `const`, or `var` inside a function | `total is a const, so it never changes` when you assign to one |
| An unused variable | `_`, or take it out | `spare is never used` |
| Two functions named `area` | Two names | `there is already a function called area` |

Mixing `and` with `or` needs parentheses. [Operators](../guide/operators.md#operators-that-lidra-does-not-have) has the full list.

## TypeScript and JavaScript

| TypeScript | Lidra |
| --- | --- |
| `const x = 1`, `let y = 2` | `const x = 1`, `var y = 2` (a `var` only inside a function) |
| `number` | `Int`, `Decimal`, or `Float` by name |
| `string`, `` `Hi ${name}` `` | `Text`, `"Hi {name}"` |
| `T \| null`, `T \| undefined`, `x?: T` | `Option<T>` |
| `a ?? b` | `a else b` |
| `interface User { name: string }` | `type User { name: Text }` |
| `type Shape = { kind: "dot" } \| { kind: "square"; side: number }` | `type Shape = Dot \| Square(side: Decimal)` |
| `switch (shape.kind)` | `match shape { ... }`, checked for every case |
| `class` with fields that change | One `app` with `state` and `action`s |
| `(x) => x + 1` | `fn(x) { x + 1 }` |
| `xs.map(f).filter(g)` | `xs.map(f).filter(g)` |
| `xs.reduce(...)` | A `for` that changes a `var`, or `sum`, `largest`, `join` |
| `{ ...user, name: "Bo" }` | `user.copy(name: "Bo")` |
| `throw new Error("...")`, `try`/`catch` | `fail SomeError`, `try` to pass on, `match` to handle |
| `async`/`await`, `Promise.all` | An ordinary call, `together { ... }`, `map_together` |
| `a === b` | `a == b`. There is one equality, and it compares values |
| `import { f } from "./orders"` | `import f from Orders` |
| `JSON.parse`, `JSON.stringify` | `Json.read`, `Json.write`, checked against a type |
| `console.log` | `terminal.print`, with a `system.Terminal` handed in |
| An npm package | `import slugify from js "slugify"`. See [JavaScript](../interop/javascript.md) |

What will surprise you:

- **Nothing is `undefined`.** A map lookup, an index and a `find` give an `Option`, and the checker stops you from using it as a value.
- **Errors are in the signature.** `fails NoSuchUser` is part of a function's type, and callers cannot ignore it.
- **Waiting is not marked.** A call that reads a file or fetches a page looks like any other call. Work runs side by side only where you write `together` or `map_together`.
- **Records are not open bags.** A record has exactly its declared fields, and making one names each of them.

```lidra
module Users "Greet a user by the name they chose."
  rule guests_welcome "Somebody without a nickname is greeted by their login."

type User {
  login: Text
  nickname: Option<Text>
}

error NoSuchUser(login: Text) "Nobody is called {login}."

const users = [
  User(login: "ann", nickname: Some("Annie")),
  User(login: "bo", nickname: None),
]

fn find(login: Text) -> User fails NoSuchUser {
  users.find(fn(user) { user.login == login }) else fail NoSuchUser(login)
}

fn greeting(login: Text) -> Text fails NoSuchUser
  keeps guests_welcome
{
  const user = try find(login)
  "Hello, {user.nickname else user.login}!"
}
test greeting("ann") == "Hello, Annie!"
test guests_welcome: greeting("bo") == "Hello, bo!"
test greeting("cy") fails NoSuchUser("cy")

fn main(terminal: system.Terminal) {
  for login in ["ann", "bo", "cy"] {
    match greeting(login) {
      words => terminal.print(words)
      NoSuchUser as problem => terminal.print(problem.message)
    }
  }
}
```

```console
$ lidra run users.lid
Hello, Annie!
Hello, bo!
Nobody is called cy.
```

`users.find(...)` gives an `Option<User>`, and `else fail NoSuchUser(login)` turns the missing case into an error. `user.nickname else user.login` is the `??` of TypeScript. The loop in `main` handles the error with `match`, so `main` lists none.

## Python

| Python | Lidra |
| --- | --- |
| `x = 1` | `const x = 1`, or `var x = 1` if it changes |
| Indentation for blocks | Braces. `lidra check` sets the indentation |
| `int`, `float`, `Decimal("0.1")` | `Int`, `Float`, and `Decimal` written as `0.1` |
| `7 // 2`, `7 % 2`, `2 ** 8` | `7.quotient(2)`, `7.remainder(2)`, `2.power(8)` |
| `f"Hi {name}"` | `"Hi {name}"` |
| `None`, `Optional[str]` | `None` and `Some(x)` of an `Option<Text>` |
| `x if cond else y` | `if cond { x } else { y }` |
| `elif` | `else if` |
| `[f(x) for x in xs if g(x)]` | `xs.filter(g).map(f)` |
| `d.get(key, 0)` | `d[key] else 0` |
| `for i, x in enumerate(xs)` | `for i, x in xs` |
| `range(1, 6)` | `1 to 5`, or `1 until 6` |
| `@dataclass class Line` | `type Line { name: Text, ... }` with one field to a line |
| `class` with methods | `type` and functions, or one `app` |
| `def f(a, b=0)` and `f(1, b=2)` | `fn f(a: Int, b: Int = 0)` and `f(a: 1, b: 2)` |
| `raise ValueError`, `try`/`except` | `fail BadValue`, `try`, `match` |
| `with open(name) as f` | `files.read_text(name)`, or `with file = files.open(name) { ... }` |
| `lambda x: x + 1` | `fn(x) { x + 1 }` |
| `# a comment`, a docstring | `goal`, `rule`, `choice` |
| `assert f(2) == 4` in a test file | `test f(2) == 4` under the function |
| `asyncio.gather` | `together`, `map_together` |
| A PyPI package | `import ... from python "name"`. See [Python](../interop/python.md) |

What will surprise you:

- **Types are checked before the program runs.** They are inferred for names inside a function. A declared function writes the type of each parameter and of its result.
- **Arguments are named.** Python allows `total(lines, 0.5)`. Lidra asks for `total(lines, discount: 0.5)`.
- **Money needs no library.** `0.10` is a `Decimal`.
- **A text and a number do not mix silently.** `"{count}"` puts a number into a text, and `Int("42")` reads one, which can fail with `NotANumber`.
- **`text.words()` drops punctuation.** It is not `str.split()`. Use `text.split(" ")` to keep every character.

```lidra
module Cart "Add up a shopping cart to the cent."
  rule to_the_cent "A total is exact: ten items at 0.10 cost 1."

type Line {
  name: Text
  price: Decimal
  count: Int
}

fn total(lines: List<Line>, discount: Decimal = 0) -> Decimal
  keeps to_the_cent
{
  const full = lines.map(fn(line) { line.price * line.count }).sum()
  full - full * discount
}
test to_the_cent: total([Line(name: "sweet", price: 0.10, count: 10)]) == 1

fn boxes(count: Int, in_each: Int) -> Int {
  if in_each < 1 { return 0 }
  count.quotient(in_each)
}
test boxes(count: 7, in_each: 2) == 3

fn main(terminal: system.Terminal) {
  const lines = [
    Line(name: "tea", price: 2.50, count: 3),
    Line(name: "sweet", price: 0.10, count: 3),
  ]
  const names = lines.filter(fn(line) { line.count > 1 })
    .map(fn(line) { line.name.uppercase() })
  terminal.print(names.join(", "))
  terminal.print("{total(lines)}")
  terminal.print("{total(lines, discount: 0.5)}")
}
```

```console
$ lidra run cart.lid
TEA, SWEET
7.8
3.9
```

The rule `to_the_cent` would fail with binary floating point: ten times 0.10 is not exactly 1 there. `discount` has a default value, so a call may leave it out, and gives it by name otherwise.

## Rust

| Rust | Lidra |
| --- | --- |
| `let x = 1;`, `let mut y = 2;` | `const x = 1`, `var y = 2` |
| `i64`, `f64`, `rust_decimal` | `Int`, `Float`, `Decimal`. Also `Int8` to `Int32` and `UInt8` to `UInt64` |
| `String`, `&str` | `Text`. There is one text type |
| `struct Book { title: String }` | `type Book { title: Text }` |
| `enum Round { Won(u32), Lost }` | `type Round = Won(points: Int) \| Lost` |
| `match`, exhaustive | `match`, exhaustive |
| `Option<T>`, `unwrap_or(d)` | `Option<T>`, `else d` |
| `if let Some(x) = v` | `if v is Some(x)` |
| `Result<T, E>` | `-> T fails E1, E2` |
| `?` | `try` |
| `Err(e)?` or `return Err(e)` | `fail e` |
| `panic!`, `unreachable!` | `bug "why"` |
| `impl Book { fn pages(&self) }` | `fn pages(book: Book) -> Int`, called `pages(book)` |
| `trait`, `impl Trait for T` | A part that records `include`, and `fn f<T: Part>(...)` |
| `&mut Vec<T>` parameter | `shared` on the parameter and at the call |
| `Rc<RefCell<T>>`, an arena | `Pool<T>` and `Ref<T>` |
| `Mutex<T>`, `Arc<Mutex<T>>` | `Locked<T>` |
| `\|x\| x + 1` | `fn(x) { x + 1 }` |
| `tokio::join!`, `rayon`'s `par_iter().map` | `together { ... }`, `map_together` |
| `#[test] fn` in `mod tests` | `test` under the function |
| `// SAFETY:` and doc comments | `goal`, `rule`, `choice` |
| A crate | `import ... from rust "name"`. See [Rust](../interop/rust.md) |

What will surprise you:

- **No ownership, borrowing or lifetimes.** Every value behaves as if it were copied. Passing a list to a function and using it afterward is always fine. Memory is freed by reference counting that the compiler places, and Lidra's own data cannot form a circle.
- **Errors are a list, not a type.** A function `fails NoRounds, BadLine`, with no error enum to declare and no `From` to write. `try` passes on whichever comes.
- **A field or case value is named.** `Won(points: 3)`, or `Won(3)` when there is one value.
- **No macros, no traits to implement.** `==` works on every type made only of data, apart from `Float`. A named type such as `type Seat: Int "..."` is Rust's newtype.
- **One name means one thing.** A pattern cannot reuse a name that is already visible, so a function `points` and a pattern name `points` in the same file collide.

```lidra
module Scores "Keep the scores of a game night."
  rule both_kept "Handing a list to a function leaves the caller's list as it was."

type Round = Won(points: Int) | Lost | Skipped(why: Text)

error NoRounds "Nobody has played yet."

fn score(round: Round) -> Int {
  match round {
    Won(points) => points
    Lost => 0
    Skipped(_) => 0
  }
}

fn best(rounds: List<Round>) -> Int fails NoRounds {
  rounds.map(score).largest() else fail NoRounds
}
test best([Won(3), Lost, Won(8)]) == 8
test best([]) fails NoRounds

fn with_bonus(rounds: List<Round>) -> List<Round> { rounds.add(Won(1)) }
test both_kept {
  const played = [Won(3), Lost]
  const longer = with_bonus(played)
  played.count == 2 and longer.count == 3
}

fn record(shared rounds: List<Round>, round: Round) {
  rounds = rounds.add(round)
}

fn run(terminal: system.Terminal) fails NoRounds {
  var rounds = [Won(3), Skipped("rain")]
  record(shared rounds, round: Won(8))
  const top = try best(rounds)
  terminal.print("{rounds.count} rounds, best {top}")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NoRounds as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run scores.lid
3 rounds, best 8
```

`with_bonus` gives a longer list and leaves the caller's list alone, which the test of `both_kept` proves. Where a function must change its caller's variable, both sides say `shared`: the parameter in `record`, and the call `record(shared rounds, round: Won(8))`. That is as close as Lidra comes to `&mut`. See [Pools and references](../guide/pointers.md).

## Go

| Go | Lidra |
| --- | --- |
| `x := 1`, `var y = 2` | `const x = 1`, `var y = 2` |
| `int`, `float64`, `string`, `bool` | `Int`, `Float`, `Text`, `Bool`, and exact `Decimal` |
| `[]string`, `map[string]int` | `List<Text>`, `Map<Text, Int>` |
| `append(xs, x)` | `xs.add(x)` |
| `v, ok := m[key]` | `m[key]`, an `Option`: `m[key] else 0` |
| `type Book struct { Title string }` | `type Book { title: Text }` |
| Zero values | None. Every field is given when a record is made |
| `func f() (int, error)` | `fn f() -> Int fails BadPort` |
| `if err != nil { return 0, err }` | `try` |
| `errors.Is`, `errors.As` | `match` with a branch for each error |
| `fmt.Errorf("bad port %q", s)` | `error BadPort(line: Text) "\"{line}\" is not a port."` |
| `panic`, `recover` | `bug "why"`. No code handles a bug |
| `defer f.Close()` | `with file = files.open(name) { ... }` |
| `for i, x := range xs` | `for i, x in xs` |
| `for cond { }` | `while cond { }` |
| `interface` | A part that records `include`, or a function value |
| `go f()`, `sync.WaitGroup` | `together { ... }`, `each_together` |
| `chan T` | `Queue<T>` |
| `sync.Mutex` | `Locked<T>` |
| `os.ReadFile(name)` | `files.read_text(name)`, with `system.Files` handed in |
| `gofmt` | `lidra check` |
| `go test`, `_test.go` | `lidra test`, `test` under the function |
| `go test -race` | `lidra test --race` |
| A module | `import ... from go "path"`. See [Go](../interop/go.md) |

What will surprise you:

- **An error cannot be dropped.** There is no `_ = f()`. A call that can fail has `try` or `match`, and the list after `fails` is exact: listing an error the function never gives back is a problem too.
- **No package reaches the world.** There is no `os`, `net/http` or `time.Now()` to import. `main` receives `system.Files`, `system.Network` and `system.Clock` and hands them on.
- **No zero values, no nil.** A map lookup that finds nothing gives `None`, not `0`.
- **Tasks have a clear end.** A `together` block ends when all its tasks have ended. Nothing runs on after the function that started it.
- **Unused names are problems**, as in Go, and so is an unused parameter.

```lidra
module Config "Read the port a server listens on from its settings file."
  rule has_default "Without a settings file the port is 8080."

error BadPort(line: Text) "\"{line}\" is not a port."

fn port(files: system.Files) -> Int fails BadPort, FileError
  keeps has_default
{
  match files.read_text("server.conf") {
    text => try parsed(text.trimmed())
    NoSuchFile => 8080
    FileError as problem => fail problem
  }
}
test has_default: port(system.Files.mock([:])) == 8080
test port(system.Files.mock(["server.conf": "9000\n"])) == 9000
test port(system.Files.mock(["server.conf": "http"])) fails BadPort("http")

fn parsed(line: Text) -> Int fails BadPort {
  match Int(line) {
    number => number
    NotANumber => fail BadPort(line)
  }
}

fn run(terminal: system.Terminal, files: system.Files)
  fails BadPort, FileError
{
  const found = try port(files)
  terminal.print("Listening on {found}")
}

fn main(terminal: system.Terminal, files: system.Files) exits 1 {
  match run(terminal, files) {
    BadPort | FileError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run config.lid
Listening on 8080
```

`port` handles one error itself, `NoSuchFile`, by giving the default, and passes the others on. `FileError as problem => fail problem` names the error value and gives it back unchanged. The three tests run without a disk: `system.Files.mock` holds the files each one needs.

## Kotlin and Java

| Kotlin or Java | Lidra |
| --- | --- |
| `val x = 1`, `var y = 2`, `final int x = 1` | `const x = 1`, `var y = 2` |
| `Int`, `Long`, `Double`, `BigDecimal` | `Int`, `Float`, `Decimal` |
| `String`, `"Hi $name"`, `"Hi " + name` | `Text`, `"Hi {name}"` |
| `String?`, `Optional<String>` | `Option<Text>` |
| `a ?: b`, `a?.b` | `a else b`, `match` or `if a is Some(x)` |
| `data class Book(val title: String)`, `record Book(String title)` | `type Book { title: Text }` |
| `book.copy(title = "Emma")` | `book.copy(title: "Emma")` |
| `sealed interface Shape` with subclasses | `type Shape = Dot \| Square(side: Decimal)` |
| `when (shape) { is Dot -> ... }`, pattern `switch` | `match shape { Dot => ... }` |
| `class Account { private var balance }` | `app Account` with `state balance` and `action`s |
| `interface`, `abstract class`, `extends` | A part that records `include`. There is no inheritance |
| `throw`, `try`/`catch`, `throws` | `fail`, `try`, `match`, `fails` |
| `require(x > 0)`, a validating constructor | A `rule` with code in the type |
| `@JvmInline value class Cents(val value: Int)` | `type Cents: Int "Money in cents."` |
| `{ x -> x + 1 }`, `x -> x + 1` | `fn(x) { x + 1 }` |
| `list.map { }.filter { }` | `list.map(f).filter(g)` |
| `fun f(a: Int, b: Int = 0)`, `f(a = 1)` | `fn f(a: Int, b: Int = 0)`, `f(a: 1)`. Names are required, not optional |
| `suspend fun`, `coroutineScope { async { } }` | An ordinary function, `together { ... }` |
| `synchronized`, `AtomicInteger` | `Locked<T>` |
| `@Test fun`, JUnit | `test` under the function |
| `// comment`, KDoc, Javadoc | `goal`, `rule`, `choice` |
| A Maven package | `import ... from java "group:name"`. See [Java and Kotlin](../interop/java.md) |

What will surprise you:

- **There is no `this`.** Functions take the data they work on. Only an `action` reads and assigns the app's state by bare name.
- **One app, not many objects.** Everything a program remembers is the state of its one `app`. Other data is values that are passed around and never change.
- **A failed action changes nothing.** There is no half-updated object to repair after an exception.
- **Every error is checked.** Lidra has no unchecked exceptions. What should never happen is marked as a [bug](../guide/errors.md#bugs-what-should-never-happen), which is reported with its message and which no code handles.
- **No overloading and no default visibility rules to learn.** A name is declared once, and a file shows other files only what it marks `export`.

```lidra
app Account "Keep the balance of one bank account."
  rule never_overdrawn "The balance never goes below zero."
  state owner: Text = "Ann"
  state balance: Decimal = 0

error NotEnough(balance: Decimal) "Only {balance} is there."

action deposit(amount: Decimal) { balance += amount }

action withdraw(amount: Decimal) fails NotEnough
  keeps never_overdrawn
{
  if amount > balance { fail NotEnough(balance) }
  balance -= amount
}

fn summary(account: Account) -> Text {
  "{account.owner}: {account.balance.to_text(places: 2)}"
}

test after [deposit(10), withdraw(4)] balance == 6
test never_overdrawn: typing ["9"] shows ["Only 5.5 is there."]

fn read(line: Text) -> Action fails NotANumber { withdraw(try Decimal(line)) }

fn main(terminal: system.Terminal) {
  terminal.run(read, show: summary, start: Account(balance: 5.50))
}
```

```console
$ printf '2\n9\n' | lidra run account.lid
Ann: 3.50
Only 3.5 is there.
```

Where a class would hide `balance` behind methods, the `app` lists the two actions that can change it, and nothing else can. `withdraw` fails before it assigns, and even an action that failed half way would leave the old state. `test after [...]` runs actions and looks at the state. `test typing [...] shows [...]` runs `main` itself with typed lines.

## Swift

| Swift | Lidra |
| --- | --- |
| `let x = 1`, `var y = 2` | `const x = 1`, `var y = 2` |
| `Int`, `Double`, `Decimal` | `Int`, `Float`, `Decimal` |
| `String`, `"Hi \(name)"` | `Text`, `"Hi {name}"` |
| `String?` | `Option<Text>` |
| `a ?? b` | `a else b` |
| `if let x = a { }` | `if a is Some(x) { }` |
| `guard let x = a else { throw E.missing }` | `const x = a else fail Missing` |
| `struct Book { let title: String }` | `type Book { title: Text }` |
| `enum Round { case won(points: Int), lost }` | `type Round = Won(points: Int) \| Lost` |
| `switch`, exhaustive | `match`, exhaustive |
| `func f(name: String, table: Int)`, `f(name: "Ann", table: 2)` | `fn f(name: Text, table: Int)`, `f(name: "Ann", table: 2)` |
| `func f(_ name: String)` | A single argument needs no name |
| `throws`, `throw`, `try`, `do`/`catch` | `fails E`, `fail`, `try`, `match` |
| `fatalError`, `precondition` | `bug "why"` |
| `inout` and `&x` | `shared` on the parameter and at the call |
| `class`, `actor` | One `app` with `state` and `action`s, or `Locked<T>` |
| `protocol`, `extension` | A part that records `include`, and plain functions |
| `{ x in x + 1 }` | `fn(x) { x + 1 }` |
| `async let`, `await`, `TaskGroup` | `together { ... }`, `map_together` |
| `defer` | `with name = ... { ... }` |
| `struct Front: View { var body: some View }` | `view Front(app: App) { ... }` |
| `@State`, `@Observable` | A view's own `state`, the app's `state` |
| `// comment`, `///` | `goal`, `rule`, `choice` |

What will surprise you:

- **Much is the same.** Value types, optionals that must be unwrapped, argument labels, `try` on calls that can fail, and exhaustive `switch` all carry over.
- **`fails` lists each error.** Swift's `throws` says only that something may be thrown. Lidra names every error, and `match` must have a branch for each.
- **There are no classes at all**, and no reference types of your own. Data that points at other data uses a [`Pool`](../guide/pointers.md).
- **Labels cannot differ from names.** A parameter has one name, used inside the function and at the call.
- **Views are close to SwiftUI**, with one difference: a button does not run code. It holds an action, a value, and the app runs it as one step that either happens fully or not at all.

```lidra
module Seats "Tell a guest where they sit."
  rule only_guests "Somebody who is not on the list gets no seat."

type Seat: Int "The number on a chair."

error NotInvited(name: Text) "{name} is not on the list."

const seats = ["Ann": Seat(4), "Bo": Seat(9)]

fn seat(name: Text) -> Seat fails NotInvited
  keeps only_guests
{
  seats[name] else fail NotInvited(name)
}
test seat("Ann") == Seat(4)
test only_guests: seat("Cy") fails NotInvited("Cy")

fn card(name: Text, table: Int) -> Text fails NotInvited {
  const chair = try seat(name)
  "{name}: table {table}, seat {chair.value}"
}

fn run(terminal: system.Terminal) fails NotInvited {
  if seats["Bo"] is Some(found) { terminal.print("Bo sits on {found.value}") }
  terminal.print(try card(name: "Ann", table: 2))
  terminal.print(try card(name: "Cy", table: 2))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    NotInvited as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run seats.lid
Bo sits on 9
Ann: table 2, seat 4
Cy is not on the list.
```

`seats[name] else fail NotInvited(name)` is Swift's `guard let ... else { throw }` in one line. `Seat` is a named type, so a seat number cannot be passed where a table number belongs. The last line of `run` fails, so `main` prints the error's message and ends the program with exit code 1.

## Left out on purpose

Inheritance, global variables that change, macros, `goto`, pointers that can be kept anywhere, two functions with one name, and conversions that could lose something without being asked for. Each would let code do something that its signature and its intent do not show.

## See also

- Next: [Worked project: split a bill in the terminal](project-bill.md)
- [A tour of Lidra](tour.md)
- [Operators that Lidra does not have](../guide/operators.md#operators-that-lidra-does-not-have)
- [Errors](../guide/errors.md)
- [Using libraries from other languages](../interop/overview.md)
- [Glossary](../reference/glossary.md)
