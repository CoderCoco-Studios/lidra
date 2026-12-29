---
prefix: TYPE
---
# Types

Status: approved by the owner.

## Context and Design Philosophy

This component defines the kinds of value Lidra has and how each crosses into
another language. From the
[high-level design](../../high-level-design.md) it takes two principles: there is
a plain first choice for each job, and values are exact, so nothing is
rounded, cut or wrapped unless the code asks.

## Basic types

| Type | Holds | Written |
|---|---|---|
| `Bool` | Yes or no | `true`, `false` |
| `Int` | Whole numbers, 64-bit signed | `42` |
| `Decimal` | Exact decimal numbers, up to 34 digits | `0.1` |
| `Float` | Fast approximate numbers, 64-bit IEEE 754 | `Float(0.1)` |
| `Text` | Unicode text, always valid | `"hello"` |
| `Bytes` | Raw data | from a file, network or `Text` |

## Smaller numbers

| Type | Holds | Space |
|---|---|---|
| `Int8`, `Int16`, `Int32` | Whole numbers | 1, 2, 4 bytes |
| `UInt8`, `UInt16`, `UInt32`, `UInt64` | Whole numbers from zero up | 1, 2, 4, 8 bytes |
| `Float32` | Approximate numbers, about 7 digits | 4 bytes |

These save space where there are many: a list or a record keeps them at their
real size, side by side. A 4K picture has about 25 million color values: 25 MB
as `UInt8`, 199 MB as `Int`. For a single value, `Int` and
`Float` stay the first choice.

Whole-number arithmetic on the small types gives an `Int`, so two `UInt8` values
of 200 add to 400. Storing the result back is written out, as
`UInt8(n)`, which can fail; `.clamp()` keeps it at the nearest end instead.
`UInt64` and `Float32` calculate in their own type.

## Working with numbers

**Choosing a number.** `Int` for counting, `Decimal` for amounts people read,
`Float` for science, graphics and speed. A literal takes the type its place
expects, so `total * 2` works for a `Decimal` total. On its own, `2` is an `Int`
and `0.1` a `Decimal`. A number widens by itself only when
nothing can be lost: a small whole number to `Int`, any whole number to
`Decimal`, and `Float32` to `Float`. So a `Decimal` price times an `Int` quantity
just works. Everything else needs a conversion in the code.

**When a number does not fit.** It never wraps round or carries on wrong. The
[errors design](../errors/errors-design.md) says what happens, and covers division
by zero. Dividing `Int` by `Int` gives a
`Decimal`; `quotient` gives the whole part. A `Decimal` that needs more than 34
digits, such as 1 / 3, rounds to the nearest, ties to even. `Float` follows IEEE
754.

**Length of text.** `Text` has no plain `length`, because languages disagree: 👍🏽
is one character to a reader, 2 in Python, 4 in Java and JavaScript, and 8 in
Rust and Go. Lidra has `characters`, what a reader would count, and `bytes`.

## Built from them

| Type | Holds |
|---|---|
| `Option<T>` | `Some(value)` or `None`. Lidra has no null |
| `List<T>`, `Map<K, V>`, `Set<T>` | Collections. `Map` and `Set` keep the order things were added |
| Record | Named fields: `type Order { id: OrderId, total: Decimal }` |
| One of | A fixed set: `type Status = Open \| Paid \| Refunded` |

**Named types carry intent.** `type OrderId: Text "Identifies one order."` makes
a type of its own. The words are optional. Three things keep it apart:

1. **The checker compares names, not contents.** Every parameter, field and
   result states its type. An `OrderId` where an `Email` or plain `Text` is wanted
   is an error, found before the program runs, and the message quotes what each
   type is for.
2. **Making one is always written out.** Plain text becomes an `Email` only through
   `Email(text)`, and turns back only through `.value`. Neither happens by itself,
   not even for text in quotes.
3. **A rule can guard the making.** A `rule` with a body runs each time one is made:

```
type Email: Text "Where we send the receipt."
  rule has_at "An email address has an @." { value.contains("@") }
```

`Email(text)` then `fails` when the rule does not hold, so the caller must handle
it. When the text is known while building, breaking the rule is a checker error.

What is not caught: code that wraps the wrong text by hand, such as
`Email(customer_name)`, when the type has no rule or the text happens to satisfy
it. Names cost nothing when the program runs; only rules do.

## Crossing into other languages

| Lidra | C | JavaScript | Java | Rust | Go | WebAssembly |
|---|---|---|---|---|---|---|
| `Bool` | `bool` | `boolean` | `boolean` | `bool` | `bool` | `i32` |
| `Int` | `int64_t` | `number` or `bigint` | `long` | `i64` | `int64` | `i64` |
| `Int8` to `Int32` | `int8_t` to `int32_t` | `number` | `byte`, `short`, `int` | `i8` to `i32` | `int8` to `int32` | `i32` |
| `UInt8` to `UInt32` | `uint8_t` to `uint32_t` | `number` | next larger type | `u8` to `u32` | `uint8` to `uint32` | `i32` |
| `UInt64` | `uint64_t` | `bigint` | `long` | `u64` | `uint64` | `i64` |
| `Float32` | `float` | `number` | `float` | `f32` | `float32` | `f32` |
| `Decimal` | text | text | `BigDecimal` | text | text | text |
| `Float` | `double` | `number` | `double` | `f64` | `float64` | `f64` |
| `Text` | UTF-8 and a length | `string` | `String` | `&str` | `string` | UTF-8 and a length |
| `Bytes` | pointer and length | `Uint8Array` | `byte[]` | `&[u8]` | `[]byte` | pointer and length |
| No result | `void` | `undefined` | `void` | `()` | no result | no result |
| `None` | null pointer | `null` or `undefined` | `null` | `None` | `nil` | tag |

**Exactly, or not at all.** Each crossing is checked where it could go wrong:

| Where | What would be lost | What Lidra does |
|---|---|---|
| `Int` to a JavaScript `number` | Digits past 9,007,199,254,740,991 | The call fails if JavaScript would round it |
| `Float` to Python or Go, where the type is open | That `2.0` is no `Int` | Written with its point |
| `Int` to a smaller type, such as C `int` | The top of the number | Checker error: the code must make an `Int32` |
| `UInt64` to a Java `long` | Its top half does not fit | The call fails |
| `Decimal` to a floating-point parameter | Exactness | Checker error: the code must convert |
| `Float` to a 32-bit float | About half the digits | Checker error: the code must convert |
| `NaN` and infinity to Node | JSON has no form for them | Sent under a tag |
| Text from Java, JavaScript or Python holding half a character, or from C or Go holding any bytes | It is not valid text | The call fails |
| Text to a C function that ends text at a zero | Everything after a zero | The call fails |
| Text to Java | JNI's shorter call uses its own encoding and damages emoji | Uses the UTF-16 call |

A library's sized types arrive as the Lidra type of the same size. Lists of small
numbers are laid out as in C, Rust and Go, so they cross without copying.

A JavaScript `number` arrives as a `Float`, since it may hold either kind. A
shape can declare it an `Int`, and then a fraction makes the call fail.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| What `0.1` means | `Decimal` | `Float` | Surprise-free sums. `Float` is there for speed |
| Size of `Int` | 64-bit, never wraps | Unlimited; wraps round | Unlimited is slower and fits no other language's type; wrapping gives wrong answers quietly |
| Small number arithmetic | Gives an `Int`; checked when stored | Stay in the small type | Adding two bytes is a common way to overflow by accident. |
| `Decimal` limit | 34 digits, as in IEEE decimal128 | Unlimited | A fixed size keeps it quick; 34 digits is far beyond money. Clang has no such type, so Lidra supplies it |
| Named types | Compared by name | Compared by contents | Two types with the same contents can mean different things, which is the reason to name them |
| Text length | Two named counts | One `length` | Each language would give a different answer |

## Open Questions & Future Decisions

### Deferred
1. Dates, times and durations: a standard library, not basic types.
