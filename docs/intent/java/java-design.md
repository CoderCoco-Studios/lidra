---
prefix: JAVA
---
# Java libraries

Status: approved by the owner.

## Context and Design Philosophy

Any library on Maven Central works as published, also one written in Kotlin or Scala as far as it can be called from Java, and so do Java's own classes. Calling
Java should feel as it does from Kotlin: the classes are there, with their own names. A Java type never says
whether a value may be `null`, so that is checked while the program runs. The [imports](../imports/imports-design.md) design has what all languages share.
Figures come from [trials](../../trials/libraries/README.md).

## An example

```
import Jsoup from java "org.jsoup:jsoup" for Reader

fn title(page: Text) -> Text fails JavaError {
  const document = try Jsoup.parse(html: page)
  try document.title()
}
```

```
typings for java "org.jsoup:jsoup"

type Jsoup
type Document

fn Jsoup..parse(html: Text) -> Document
fn Document.title() -> Text
```

An import names classes. Two dots mark what belongs to the class itself, and a program calls both with one. A constructor is called like a
record is made, `StringBuilder(...)`, and a constant like a function without inputs. Where two
packages of a library have a class of the same name, the check asks for the whole one: `type Element "org.jsoup.nodes.Element"`.

- **A class inside another** goes by its own name, or by both where that name is taken: `RequestBuilder` for `okhttp3.Request.Builder`.
- **A name that Lidra has already** gets `Java` in front, such as `JavaElement`, and a function whose name is a word of Lidra gets `java_`.
- **`toString`** is `to_text`, and what a `for` of Java goes through is `items`.

## Reading its types

Lidra reads the class files itself. They say every type, and their form has been stable for thirty years. A program is checked without starting Java.

| Java | Shape |
|---|---|
| `String`, `boolean`, `char`, `byte` to `long`, `float`, `double`, and their boxed forms | `Text`, `Bool`, `Text`, and the number type of the same size |
| `T[]`, `List`, `Collection`, `Iterable`, `Stream` | `List<T>` |
| `byte[]` | `Bytes` |
| `Map`, `Set` | `Map`, `Set` |
| `Optional<T>`, or a result marked `@Nullable` | `Option<T>` |
| `BigDecimal`, `BigInteger` | `Decimal`, `Int` |
| `Instant`, `LocalDate`, `Duration`, `Path` | `Time`, `Date`, `Duration`, `Text` |
| A Java `record` | A record |
| An `enum` | A type with the same cases |
| Any other class | A held `type` |
| An interface with one function | `fn(A) -> B` |
| `CompletableFuture<T>` | `T`: the call waits |
| `Object` | `Any` |

- **A `null`** that comes back where the shape says a value makes the call fail, and the message suggests `Option`.
- **Names of inputs** come from the class file where it has them, then from the source that Maven has beside most libraries. Otherwise
  they are `first`, `second` and so on.
- **An input takes narrower classes too.** `write` of a workbook needs an `OutputStream`, so it takes a `ByteArrayOutputStream`, also
  one of another library. The line in `typings/` then names the narrower class.
- **A generic type** is the call's to say, as in Lidra, since Java forgets it once compiled.

In eight libraries, 17,550 of 23,086 functions map.

## Default inputs of Kotlin

```
fn UsageError(message: Text, options { param_name: Text, status_code: Int32 }) -> UsageError
```

```
throw_it(UsageError(message: "no such file", status_code: 2))
```

A Kotlin function may say what an input is when nobody gives it. Such an input is left out of the call or named in it, as in [Python](../python/python-design.md), and any of them can
be given without the others. Lidra reads which inputs these are, and what all inputs are called, from the notes that Kotlin's compiler leaves in the class file, `kotlin.Metadata`.
It calls the second form that Kotlin compiles for this, `name$default`, and Kotlin works the defaults out itself.

- **A function that stands in for another** has the defaults of that one, as in Kotlin.
- **An input that is needed but comes after a default** is given by its name.
- **Shorter forms that Kotlin wrote for Java** are left out where the whole one covers them.
- **Two functions of one name** can have notes that do not tell them apart. Then every input has to be given.
- **Notes of a version that Lidra does not know** also make every input needed, and `lidra check` says so.

In six libraries, 433 public functions and constructors have default inputs, and Lidra reads those of 411.

## Errors

`JavaError` has the exception's words, its class as `name`, and the line where it was thrown. `error IOException as Unreadable` takes
the classes that come from `IOException` too. Whether Java makes its caller handle an exception makes no difference: every call can fail.

## Running

- **One JVM serves all Java imports**, started in the background as `main` begins. It needs a `needs java` line, which `lidra add` writes.
- **A call costs about 50 µs** in a built program. The first took 62 ms, most of it Java's own start.
- **A class that can be closed is closed** when the program lets go of it, and after everything that came from it: a database after its
  queries. The lines in `typings/` say `freed by close`.
- **One call to a library runs at a time**, unless its import says `together`. Each call then has a thread of its own.
- **What a library prints** goes to standard error.
- **Nothing holds a Java library to its `access` lines.** Java took that ability out in version 24. The lines are written anyway, for the reader, and `lidra check` says that nothing enforces them.
- **`unsafe` is refused.** A JVM inside the program takes over its signals and part of its memory for good.

## Packages

Packages are fetched with Maven, by their names there: `java "org.jsoup:jsoup" 1.18.3`.

- **Some packages are only found by others**, such as a database driver, which `java.sql` finds by itself. These need a line in `packages.lid` but no import.
- **Kotlin keeps its classes for Java elsewhere** for a library that also runs outside Java. `lidra add` then names the package that has them, `okhttp-jvm` for `okhttp`.

Building needs Maven and a JDK, since Lidra's helper is compiled with
the program. Running needs Java alone.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Where Java runs | A helper | Sealed | Java compiles to WebAssembly only inside JavaScript so far |
| | | Inside the program, as Kotlin does | Calls would be 60 times quicker, but a JVM that ends takes the program with it |
| Reading types | Class files, read by Lidra | A Java program with reflection | Loading a class can run its code, and Java forgets marks such as `@Nullable` there |
| `null` | Checked at the call | `Option` for every result | Nearly every result would need opening. Kotlin came to the same answer |
| Kotlin's defaults | Kotlin works them out | Lidra writes them in the shape | A default may be a calculation, and the class file does not hold its value in a readable form |
| Fetching | Maven | Lidra works versions out itself | Its rules are many, and a mistake gives a different program |

## Open Questions & Future Decisions

### Deferred
1. Kotlin's functions that suspend.
2. Writing a class that a library extends.
