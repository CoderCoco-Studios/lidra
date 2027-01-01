---
title: Exported packages, language by language
summary: What lidra export writes for C, JavaScript, Python, Java, Rust and Go, how each Lidra type appears there, and how to call it.
---

`lidra export file.lid c`, and the same with `js`, `python`, `java`, `rust` or `go`, writes a folder beside the file that the other language uses as one of its own packages. [Calling Lidra from other languages](export.md) teaches the whole of it with one example. This page is the reference: for each language, what the folder holds, what the language needs, how you add the package, and how each Lidra type and each call looks.

The examples use two libraries. `prices.lid` is the one from [Calling Lidra from other languages](export.md#a-library-to-export). `shapes.lid` holds one of every type, and its parts are shown where they are needed:

```lidra
module Shapes "Show how each kind of value looks in another language."

export type Email: Text "An address, so that no other text is taken for one."
  rule has_at "An address has an @ in it." { value.contains("@") }

export type Color = Red | Green | Blue

export type Point {
  x: Float
  y: Float
}

export type Shape =
  | Nowhere
  | Circle(at: Point, size: Float)
  | Path(points: List<Point>, kind: Color)

export type Span {
  first: Int
  last: Int
  rule in_order "A span ends after it starts." { first <= last }
}

export error TooFar(point: Point, by: Float) "The point is {by} too far out."

export const origin: Point = Point(x: 0, y: 0)

export const most: Int = 100

export fn mail(address: Email) -> Text { address.value }

export fn farthest(points: List<Point>, from: Point = origin) -> Option<Point>
  fails TooFar
{
  var best: Option<Point> = None
  var most_far: Float = 0
  for point in points {
    const far = (point.x - from.x).size() + (point.y - from.y).size()
    if far > 1000.0 { fail TooFar(point, by: far - 1000.0) }
    if far >= most_far {
      best = Some(point)
      most_far = far
    }
  }
  best
}
```

## The six packages at a glance

| Language | Folder | What you add to your project | Needs | How the call gets in |
|---|---|---|---|---|
| C | `prices_c` | `prices.h` and `linux-x64/libprices.a` or `libprices.so` | a C compiler, C99 or newer | linked machine code |
| JavaScript | `prices_js` | the folder, as an npm package | Node 20 or newer, or a browser | WebAssembly, or a Node add-on when the library is given access |
| Python | `prices_python` | the wheel in it, with `pip` | Python 3.10 or newer | `ctypes` |
| Java | `prices_java` | `prices-0.1.0.jar` on the class path | Java 17 or newer | JNI |
| Rust | `prices_rust` | the folder, as a path dependency | Rust 1.80 or newer | a static library that `build.rs` links |
| Go | `prices_go` | the folder, with a `replace` line | Go 1.21 or newer, with cgo | cgo |

The folder's name is the module's name in small letters, `_`, and the language. `lidra export` checks the file as `lidra build` does, writes the folder, and then tries the package in the other language with values of every exported type:

```console
$ lidra export prices.lid python
Wrote prices_python
Tried it in Python with 25 values of its types.
```

When the other language is not installed, the folder is written all the same and the last line reads `It was not tried, because Python is not installed here.`

:::note
Every package except the WebAssembly form of the JavaScript one holds machine code for one system. That system is the one `lidra export` ran on: Linux on x64 in the examples here, where the part of each folder named `linux-x64` says so. `lidra export` needs a Linux with glibc. See [Systems](export.md#systems).
:::

## How each type appears

| Lidra | C | JavaScript | Python | Java | Rust | Go |
|---|---|---|---|---|---|---|
| `Bool` | `bool` | `boolean` | `bool` | `boolean` | `bool` | `bool` |
| `Int` | `int64_t` | `number` | `int` | `long` | `i64` | `int` |
| `Int32` | `int32_t` | `number` | `int` | `int` | `i32` | `int32` |
| `UInt8` | `uint8_t` | `number` | `int` | `int` | `u8` | `uint8` |
| `UInt64` | `uint64_t` | `bigint` | `int` | `long` | `u64` | `uint64` |
| `Float` | `double` | `number` | `float` | `double` | `f64` | `float64` |
| `Float32` | `float` | `number` | `float` | `float` | `f32` | `float32` |
| `Decimal` | text | `string` | `decimal.Decimal` | `BigDecimal` | `String` | `string` |
| `Text` | `prices_text` | `string` | `str` | `String` | `String` | `string` |
| `Bytes` | `prices_bytes` | `Uint8Array` | `bytes` | `byte[]` | `Vec<u8>` | `[]byte` |
| `Option<T>` | a pointer, `NULL` for none | `T \| null`, an optional field | `T \| None` | the value or `null` | `Option<T>` | a pointer, `nil` for none |
| `List<T>` | `<t>_list` with `at` and `count` | an array | `list` | `List<T>` | `Vec<T>` | a slice |
| `Map<K, V>` | a list of entries with `key` and `value` | `Map` | `dict` | `Map<K, V>` | `Vec<(K, V)>` | `[]Pair[K, V]` |
| `Set<T>` | `<t>_set` with `at` and `count` | `Set` | `set` | `Set<T>` | `Vec<T>` | a slice |
| `Date` | text | `string` | `datetime.date` | `LocalDate` | `String` | `string` |
| `Time` | text | `string` | `str` | `Instant` | `String` | `string` |
| `TimeOfDay` | text | `string` | `str` | `LocalTime` | `String` | `string` |
| `Duration` | text | `string` | `str` | `Duration` | `String` | `string` |
| `Json` | a tagged struct | a JSON value | `object` | sealed `Json` | an enum | an interface |
| a type with fields | a struct | an interface | a frozen dataclass | a record | a struct | a struct |
| a type of names only | an enum | a union of strings | an `Enum` | an enum | an enum | an `int` type with constants |
| a type with cases | a struct with `kind` and a union | objects with `kind` | a dataclass for each case | a sealed interface of records | an enum | an interface |
| a type over one value | a `typedef` | a branded type | a dataclass with `value` | a record with `of` | a tuple struct with `new` | a struct with `New...` |
| an error | a kind of `prices_error` | a class that extends `Error` | an exception | a checked exception | a struct | a struct pointer |
| a function type | a function pointer and `void *with` | a function | a callable | a functional interface | `impl FnMut` | a `func` |

Where a language has no type of its own for a value, the value is text in a fixed form, and the documentation of the field says which:

| Lidra | Text form | Example |
|---|---|---|
| `Decimal` | digits with a point | `2.50` |
| `Date` | year, month, day | `2027-01-05` |
| `Time` | date, `T`, time, `Z` | `2027-01-05T09:30:00Z` |
| `TimeOfDay` | hours, minutes, seconds | `09:30:00` |
| `Duration` | seconds | `90` or `0.5` |

A `Decimal` comes back in its shortest form: `2.50` goes in and `2.5` comes out. A `Map` in Rust and Go is a list of pairs, and a `Set` there is a list with each value once, because a Lidra key can be a value that those languages cannot hash.

**Every value is checked on the way in** (`CALLED-030`). A number that does not fit its type, text where a `Decimal` has to stand, or a missing field is refused with a message that names the place, such as `order.lines[0].price has to be text with a Decimal such as 2.50, and is 2.5`. In languages whose own types already rule the mistake out, the compiler refuses it first.

**Rules are kept at the boundary.** A type with a rule cannot come in broken. Where the language lets you make the value yourself, the package gives you a maker that checks the rule: `Email(value)` in JavaScript and Python, `Email.of(value)` in Java, `Email::new(value)` in Rust, `NewEmail(value)` in Go. Every call that is given such a value checks the rule again, and a broken one is the error named after the type and its rule: `EmailHasAt`, `SpanInOrder`.

### Names

| Lidra | C | JavaScript | Python | Java | Rust | Go |
|---|---|---|---|---|---|---|
| `fn keep_those` | `prices_keep_those` | `keepThose` | `keep_those` | `Prices.keepThose` | `keep_those` | `KeepThose` |
| `type Line` | `prices_line` | `Line` | `Line` | `Line` | `Line` | `Line` |
| field `count` | `count` | `count` | `count` | `count()` | `count` | `Count` |
| `Red` of `Color` | `SHAPES_COLOR_RED` | `"Red"` | `Color.RED` | `Color.RED` | `Color::Red` | `ColorRed` |
| `Circle` of `Shape` | `SHAPES_SHAPE_CIRCLE` | `kind: "Circle"` | `Circle` | `Shape.Circle` | `Shape::Circle` | `ShapeCircle` |
| `error NoSuchCode` | `PRICES_NO_SUCH_CODE` | `NoSuchCode` | `NoSuchCode` | `NoSuchCode` | `NoSuchCode` | `*NoSuchCode` |
| `const origin` | `shapes_origin` | `origin` | `ORIGIN` | `Shapes.ORIGIN` | `ORIGIN` | `Origin` |
| a bug | `PRICES_BUG` | `LidraBug` | `LidraBug` | `LidraBug` | a panic | a panic |

A name that the other language keeps for itself gets an underscore after it: the input `from` of `farthest` is `from_` in Python and Rust, a field `byte` is `byte_` in Java, and a field `long` is `long_` in C and Java. In JavaScript a field `kind` of a case is `kind_`, since `kind` says which case it is, and a field `name` of an error is `name_`.

### Calls

| | C | JavaScript | Python | Java | Rust | Go |
|---|---|---|---|---|---|---|
| Two or more inputs | in order | one object | keywords only | in order | in order | in order |
| An input with a default | always given | left out | left out | a second method without it | `None` | `nil` |
| The result | through the last parameter | returned | returned | returned | returned, in a `Result` when the function can fail | returned, with an `error` when the function can fail |
| An error | the returned `prices_error *` | thrown | raised | thrown, and declared with `throws` | `Err` | the second result |
| A bug | an error of kind `PRICES_BUG` | `LidraBug` thrown | `LidraBug` raised | `LidraBug` thrown, unchecked | a panic | a panic |

A function with one input takes it plainly in every language: `total(order)`.

## C

```console
$ lidra export prices.lid c
Wrote prices_c
Tried it in C with 25 values of its types.
```

| File | What it is |
|---|---|
| `prices.h` | every exported type and function, with the goal, the rules and the errors in comments |
| `linux-x64/libprices.a` | the library to link into your program |
| `linux-x64/libprices.so` | the same as a shared library |
| `linux-x64/made.txt` | which version of Lidra made it, and for which system |

The header needs C99 and works in C++. Link the static library and nothing else has to travel with your program:

```console
$ clang -I prices_c shop.c prices_c/linux-x64/libprices.a -o shop
$ ./shop
6.75
HALF | No offer has the code HALF.
prices.lid:34:59: amount * rate is too big for an Int
  module Prices: Work out what an order costs.
1 kept, the first is Tea
```

With the shared library, link with `-L prices_c/linux-x64 -lprices` and have `libprices.so` where the system looks for libraries when the program starts.

**Text and bytes.** `prices_text` is `{ const char *at; int64_t size; }`, and `prices_text_of("Tea")` makes one from a C string. Text that comes back ends with a zero byte, so `printf("%s", sum->at)` works. `prices_bytes` is `{ const uint8_t *at; int64_t count; }`.

**Types.** These are the declarations for `Color`, `Point` and `Shape`:

```c
typedef enum { SHAPES_COLOR_RED, SHAPES_COLOR_GREEN, SHAPES_COLOR_BLUE } shapes_color;
struct shapes_point {
  double x;
  double y;
};
struct shapes_point_list { const shapes_point *at; int64_t count; };
struct shapes_shape {
  enum { SHAPES_SHAPE_NOWHERE, SHAPES_SHAPE_CIRCLE, SHAPES_SHAPE_PATH } kind;
  union {
    struct {
      shapes_point at;
      double size;
    } circle;
    struct {
      shapes_point_list points;
      shapes_color kind;
    } path;
  };
};
```

An `Option` is a pointer that is `NULL` for none. `Email` is `typedef shapes_text shapes_email`: C cannot keep you from making one, so the rule is checked at each call, and a broken one comes back as an error of kind `SHAPES_EMAIL_HAS_AT`.

**Calls.** Every function returns a `prices_error *`, which is `NULL` when the call worked, and gives its result through the last parameter:

```c
SHAPES_API shapes_error *shapes_farthest(shapes_point_list points, shapes_point from__, shapes_point **result);
extern SHAPES_API const shapes_point shapes_origin;
extern SHAPES_API const int64_t shapes_most;
```

C has no defaults, so you give every input: `shapes_farthest(points, shapes_origin, &best)`.

**Errors.** `prices_error` has a `kind`, a `message`, and a union with the fields of each error, named in small letters:

```c
error = prices_total(order, &sum);
if (error && error->kind == PRICES_NO_SUCH_CODE) {
  printf("%s | %s\n", error->no_such_code.code.at, error->message);
}
prices_free(error);
```

A bug is the kind `PRICES_BUG`, with the place and the goal in its message. Your program goes on after it.

**Memory.** What you give a call is copied, so it can change or go when the call is over. A result that is a pointer, and every error, lasts until you give it to `prices_free`, which takes `NULL` too. One `prices_free` frees a whole result with everything in it.

**A function for Lidra** is a function pointer and a `void *with` that Lidra hands back at every call:

```c
static bool more_than_one(void *with, prices_line line) {
  (void)with;
  return line.count > 1;
}

error = prices_keep_those((prices_line_list){lines, 2}, more_than_one, NULL, &kept);
```

**Access** is a value that you make and give: `orders_files_all()`, `orders_files_inside("shop")`, `orders_files_of_app(name)`.

## JavaScript

```console
$ lidra export prices.lid js
Wrote prices_js
Tried it in JavaScript with 25 values of its types.
```

The package comes in one of two forms, and `lidra check` says which when the [project file](../packages/project-file.md#exports) has an `exports js` line.

| | WebAssembly form | Node form |
|---|---|---|
| When | the library is given no access and brings no library of another language | a function is given access, or a library comes along |
| Runs in | Node 20 or newer, and browsers | Node 20 or newer, on Linux x64 |
| Code | `library.wasm` | `linux-x64/library.node` |

| File | What it is |
|---|---|
| `package.json` | the name, the version, `"type": "module"`, and where Node and a bundler enter |
| `index.js`, `node.js` | what you import, for a browser and for Node |
| `index.d.ts` | the TypeScript types, with the goal, the rules and the errors in doc comments |
| `library.js`, `lidra.js` | the functions and the checks on values |
| `library.wasm`, `wasm.js` | the compiled library and its loader, in the WebAssembly form |
| `native.js`, `linux-x64/library.node`, `linux-x64/made.txt` | the same, in the Node form |
| `README.md` | how to add and call it |

Add the folder as you add any local package, and import from it:

```console
$ npm install ../prices_js
$ node shop.js
6.75
7.5
HALF | No offer has the code HALF.
900 9000
prices.lid:34:59: amount * rate is too big for an Int
  module Prices: Work out what an order costs.
[ { name: 'Tea', price: '2.5', count: 3 } ]
TypeError | order.lines[0].price has to be text with a Decimal such as 2.50, and is 2.5
```

**Types.** A type with fields is an interface, and you pass plain objects. A type of names is a union of strings, `"Red" | "Green" | "Blue"`. A type with cases is an object whose `kind` names the case: `{ kind: "Circle", at: { x: 0, y: 0 }, size: 2 }`. An `Option` field can be left out, be `undefined` or be `null`, and comes back as `null` when a function returns none.

`Int` is a `number`, so the package refuses one that is not whole or lies outside what a `number` holds exactly. `UInt64` is a `bigint`. A `Decimal` is a string, since JavaScript has no exact decimal number.

**Rules.** A type over one value is a branded string that only its maker gives you:

```js
import { Email, EmailHasAt, mail, farthest, origin, most } from "shapes";

console.log(mail(Email("ann@example.com")));

try {
  Email("nobody");
} catch (error) {
  console.log(error instanceof EmailHasAt, "|", error.message);
}

console.log(farthest({ points: [{ x: 1, y: 2 }, { x: 3, y: 4 }] }));
console.log(farthest({ points: [] }));
console.log(origin, most);
```

```text
ann@example.com
true | An address has an @ in it.
{ x: 3, y: 4 }
null
{ x: 0, y: 0 } 100
```

In plain JavaScript nothing stops `mail("nobody")`. The call checks the rule and throws `EmailHasAt` as well.

**Calls.** A function with one input takes it directly. A function with two or more takes one object with a field for each, and an input with a default can be left out: `inCents({ amount: 9 })`.

**Errors** are classes that extend `Error`, with the error's fields on them and the filled-in sentence as `message`. A bug is a `LidraBug`. A value of the wrong shape is a `TypeError`.

**Access** is an object from the package: `Files.all`, `Files.inside("shop")`, `Files.ofApp(name)`, `Network.only(address)`, `Programs.only(name)`.

## Python

```console
$ lidra export prices.lid python
Wrote prices_python
Tried it in Python with 25 values of its types.
```

| File | What it is |
|---|---|
| `prices-0.1.0-py3-none-manylinux_2_34_x86_64.whl` | the wheel to install |
| `README.md` | how to add and call it |

The wheel holds the package `prices`: `__init__.py` with the types and functions, `_lidra.py`, `py.typed` so that type checkers read the annotations, `library.so` with the compiled library, and `made.txt`. It asks for Python 3.10 or newer and no other package. The number after `manylinux` is the oldest C library of the system that the wheel runs on, worked out from what the compiled library uses, so it can differ from one library to the next.

```console
$ pip install prices_python/prices-0.1.0-py3-none-manylinux_2_34_x86_64.whl
$ python3 shop.py
6.75
7.5
HALF | No offer has the code HALF.
900 9000
prices.lid:34:59: amount * rate is too big for an Int
  module Prices: Work out what an order costs.
[Line(name='Tea', price=Decimal('2.5'), count=3)]
TypeError | order.lines[0].price has to be a Decimal, and is 2.5
```

**Types.** A type with fields is a frozen dataclass with slots, made with keywords: `Line(name="Tea", price=Decimal("2.50"), count=3)`. An `Option` field has the default `None`. A type of names is an `Enum` whose members are in capitals, `Color.RED`. A type with cases is one dataclass for each case and a name for their union, so you write `Circle(at=ORIGIN, size=2.0)` and match on the class. A `Decimal` is a `decimal.Decimal`, and a `float` in its place is refused. A `Date` is a `datetime.date`. The other times are `str`.

**Rules.** A type over one value is a dataclass with `value`, and making one checks the rule:

```python
from shapes import MOST, ORIGIN, Circle, Color, Email, EmailHasAt, Point, farthest, mail

print(mail(Email("ann@example.com")))

try:
    Email("nobody")
except EmailHasAt as error:
    print("EmailHasAt |", error)

print(farthest(points=[Point(x=1, y=2), Point(x=3, y=4)]))
print(farthest(points=[]))
print(ORIGIN, MOST, Color.RED, Circle(at=ORIGIN, size=2.0))
```

```text
ann@example.com
EmailHasAt | An address has an @ in it.
Point(x=3.0, y=4.0)
None
Point(x=0.0, y=0.0) 100 Color.RED Circle(at=Point(x=0.0, y=0.0), size=2.0)
```

**Calls.** A function with one input takes it by position. A function with two or more takes keywords only, so `in_cents(amount=9, rate=1000)`, and an input with a default can be left out. Constants are in capitals: `ORIGIN`, `MOST`.

**Errors** are exceptions with the error's fields as attributes, and `str(error)` is the filled-in sentence. A bug is a `LidraBug`. A value of the wrong type is a `TypeError`.

**Access:** `Files.all`, `Files.inside("shop")`, and the like for `system.Network` and `system.Programs`.

## Java

```console
$ lidra export prices.lid java
Wrote prices_java
Tried it in Java with 25 values of its types.
```

| File | What it is |
|---|---|
| `prices-0.1.0.jar` | the classes, with the compiled library inside at `prices/linux-x64/library` |
| `prices-0.1.0-sources.jar` | the sources, with the goal, the rules and the errors as Javadoc |
| `linux-x64/library`, `linux-x64/made.txt` | the compiled library on its own, and what made it |
| `README.md` | how to add and call it |

The jar is compiled for Java 17 and needs nothing but itself: the first call takes the library out of the jar and loads it. Kotlin, Scala and every other language of the JVM use the same jar. When the `exports java` line gives a name with a group, such as `com.example:shop-orders`, the jar also holds a `pom.xml`, so a build tool can take it into a repository.

```console
$ javac -cp prices_java/prices-0.1.0.jar Shop.java
$ java -cp prices_java/prices-0.1.0.jar:. Shop
6.75
7.5
HALF | No offer has the code HALF.
900 9000
prices.lid:34:59: amount * rate is too big for an Int
  module Prices: Work out what an order costs.
[Line[name=Tea, price=2.5, count=3]]
```

:::note
Java 24 and newer print a warning when a library of machine code is loaded. Start the program with `--enable-native-access=ALL-UNNAMED` to say that you mean it.
:::

**Functions and constants** are static members of a class named after the module, in the package named after it: `prices.Prices.total(order)`, `shapes.Shapes.ORIGIN`. An input with a default gives two methods, one with it and one without: `Prices.inCents(9)` and `Prices.inCents(9, 1000)`.

**Types.** A type with fields is a record, `new Line("Tea", new BigDecimal("2.50"), 3)`. A type of names is an `enum` with members in capitals. A type with cases is a sealed interface with a record for each case inside it, so a `switch` over a `Shape`, in Java 21 or newer, is checked for missing cases:

```java
double size = switch (shape) {
    case Shape.Nowhere nowhere -> 0;
    case Shape.Circle circle -> circle.size();
    case Shape.Path path -> path.points().size();
};
```

An `Option` is the value or `null`. `Int` is `long`, and inside a `List` or `Map` it is `Long`. `UInt8` is `int`, and `UInt64` is `long` with its bits read as unsigned. The times are `LocalDate`, `Instant`, `LocalTime` and `Duration`. `Json` is a sealed interface with `Null`, `Flag`, `Number`, `Words`, `Items` and `Fields`.

**Rules.** A type over one value is a record with a static `of` that checks: `Email.of("ann@example.com")` throws `EmailHasAt`.

**Errors** are checked exceptions that extend `LidraError`, so the compiler makes the caller handle each error that a function can give. The fields are methods, `error.code()`, and `getMessage()` is the filled-in sentence. A bug is a `LidraBug`, which is unchecked.

**A function for Lidra** is a lambda: `Prices.keepThose(lines, line -> line.count() > 1)`.

**Access:** `Files.ALL`, `Files.ALL.inside("shop")`, `Network.ALL.only(address)`.

## Rust

```console
$ lidra export prices.lid rust
Wrote prices_rust
Tried it in Rust with 25 values of its types.
```

| File | What it is |
|---|---|
| `Cargo.toml` | a crate named after the module, edition 2021, Rust 1.80 or newer, with no dependencies |
| `src/lib.rs` | the types and functions, with the goal, the rules and the errors as doc comments |
| `src/kinds.rs`, `src/lidra.rs` | how values cross, and the calls into the library |
| `build.rs` | links the compiled library |
| `linux-x64/liblidra_<hash>.a`, `linux-x64/made.txt` | the compiled library, and what made it |
| `README.md` | how to add and call it |

Add the folder as a path dependency:

```console
$ cargo add prices --path ../prices_rust
$ cargo run -q
6.75
HALF | No offer has the code HALF.
900 9000
prices.lid:34:59: amount * rate is too big for an Int
  module Prices: Work out what an order costs.
[Line { name: "Tea", price: "2.5", count: 3 }]
```

**Functions** borrow what they are given and return values that you own:

```rust
pub fn total(order: &Order) -> Result<String, NoSuchCode>
pub fn in_cents(amount: i64, rate: Option<i64>) -> i64
pub fn keep_those(lines: &[Line], pick: impl FnMut(Line) -> bool) -> Vec<Line>
pub fn farthest(points: &[Point], from_: Option<&Point>) -> Result<Option<Point>, TooFar>
```

A function that cannot fail returns its value plainly. An input with a default is an `Option`, and `None` takes the default.

**Types.** A type with fields is a struct with public fields. A type of names is an enum. A type with cases is an enum whose cases have named fields, `Shape::Circle { at, size }`. All of them derive `Clone`, `Debug` and `PartialEq`. A `Decimal` and the times are `String`, so the crate depends on nothing.

**Rules.** A type over one value is a tuple struct with a `new` that checks:

```rust
pub struct Email(pub String);

impl Email {
    pub fn new(value: String) -> Result<Email, EmailHasAt>
}
```

**Errors.** Each error is a struct with its fields that implements `std::error::Error`, and its `Display` is the filled-in sentence. A function that can give one error returns it as the `Err`. A function that can give several returns an enum named after the function with one case for each, such as `SameError::EmailHasAt`.

**A bug is a panic** with the place and the goal as its message. The library itself is unharmed by it, so a caller that catches the panic can go on calling.

**Constants:** `pub const MOST: i64` for a plain value, and a `LazyLock` for one that has to be built, `pub static ORIGIN: LazyLock<Point>`.

**Access:** `&Files::ALL`, `&Files::ALL.inside("shop")`.

## Go

```console
$ lidra export prices.lid go
Wrote prices_go
Tried it in Go with 25 values of its types.
```

| File | What it is |
|---|---|
| `go.mod` | a module named after the Lidra module, for Go 1.21 or newer |
| `prices.go` | the types and functions, with the goal, the rules and the errors as doc comments |
| `lidra.go`, `lidra.c`, `lidra.h` | how values cross |
| `link_linux_amd64.go` | links the compiled library on Linux x64 |
| `link_others.go`, `needs_cgo.go` | a plain message from the compiler on another system, or without cgo |
| `linux-x64/liblidra_<hash>.a`, `linux-x64/library.go`, `linux-x64/made.txt` | the compiled library, and what made it |
| `README.md` | how to add and call it |

The package is called through cgo, so Go needs a C compiler beside it and `CGO_ENABLED` must not be `0`. Point your module at the folder:

```console
$ go mod edit -require prices@v0.0.0 -replace prices=../prices_go
$ go run .
6.75
HALF | No offer has the code HALF.
900 9000
prices.lid:34:59: amount * rate is too big for an Int
  module Prices: Work out what an order costs.
[{Tea 2.5 3}]
```

**Types.** A type with fields is a struct with capital field names. A type of names is an `int` type with a constant for each name and a `String` method:

```go
type Color int

const (
	ColorRed Color = iota
	ColorGreen
	ColorBlue
)
```

A type with cases is an interface, with a struct for each case named after both: `ShapeNowhere`, `ShapeCircle`, `ShapePath`. You tell them apart with a type switch. An `Option` is a pointer, and `prices.Some("TEN")` gives a pointer to a value so that you need no variable for it. A `Map` is `[]Pair[K, V]`.

**Rules.** A type over one value is a struct with a `Value`, and `NewEmail(value)` returns the `Email` and an `error`.

**Calls.** Inputs come in order, and an input with a default is a pointer where `nil` takes the default: `prices.InCents(9, nil)`, `prices.InCents(9, prices.Some(1000))`. A function that can fail returns its value and an `error`. One that cannot returns the value alone.

**Errors** are pointers to structs with the error's fields, and `Error()` is the filled-in sentence. Find out which it is with `errors.As`:

```go
_, err := prices.Total(prices.Order{Lines: []prices.Line{tea}, Code: prices.Some("HALF")})
var unknown *prices.NoSuchCode
if errors.As(err, &unknown) {
	fmt.Println(unknown.Code, "|", err)
}
```

**A bug is a panic** whose value is the message, and `recover` catches it.

**Access:** `orders.AllFiles()`, `orders.AllFiles().Inside("shop")`, `orders.AllNetwork().Only(address)`.

## See also

- [Calling Lidra from other languages](export.md)
- [lidra export](../tool/export.md)
- [The project file](../packages/project-file.md)
- [How types cross over](types.md)
- [Linux, Windows and macOS](../platforms/systems.md)
