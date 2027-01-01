---
title: Java and Kotlin
summary: Add, import and call Java and Kotlin libraries from Maven Central: how types, exceptions, null and classes map, and where the JVM runs.
---

A Lidra program can call any library on Maven Central as it is published, Java's own classes, and a `.java` file of your own. Libraries written in Kotlin work too, as far as Java can call them. You import classes by name, make objects by calling the class, and call methods with a dot.

This page covers what is particular to Java. The model that every language shares (the import, the typings file, `access` lines, `try` on every call) is in [Using libraries from other languages](overview.md). Read that page first.

## A first library

The program below uses [jsoup](https://jsoup.org) to read the title of a web page.

```lidra
module Titles "Say what a web page is called."
  rule titled "The title of a page is the text of its title element."

import Jsoup from java "org.jsoup:jsoup"

fn title(page: Text) -> Text fails JavaError {
  const document = try Jsoup.parse(html: page)
  try document.title()
}

fn run(terminal: system.Terminal) fails JavaError {
  terminal.print(try title("<html><head><title>Tea</title></head></html>"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JavaError as problem => system.exit(1, saying: problem.message)
  }
}

test titled: title("<title>Tea</title>") == "Tea"
```

Add the package by the name it has on Maven Central, `group:artifact`:

```console
$ lidra add java org.jsoup:jsoup
Fetching org.jsoup:jsoup 1.24.1
Added org.jsoup:jsoup 1.24.1.
```

`lidra add` writes two lines into [the project file](../packages/project-file.md): the package with its exact version, and the Java version the program needs.

```lidra
project Titles
  needs java 21
  java "org.jsoup:jsoup" 1.24.1
```

Then check and run:

```console
$ lidra check titles.lid
Wrote typings/org.jsoup-jsoup.java.types.lid
OK: 1 module, 2 functions, 1 test (1 run)
Needs Java 21, for org.jsoup:jsoup
Java can no longer refuse a library anything, so nothing holds org.jsoup:jsoup to what its import says of access
native: yes. page: no, it has no Screen and 1 more. wasm: no, org.jsoup:jsoup needs Java (titles.lid:4).
$ lidra run titles.lid
Tea
```

`lidra check` wrote the [typings file](typings.md) for the two functions the program calls:

```lidra
typings for java "org.jsoup:jsoup"

type Jsoup
type Document

fn Jsoup..parse(html: Text) -> Document
fn Document.title() -> Text
```

Two dots mark a function that belongs to the class itself, a `static` method in Java. One dot marks a method of an object. You call both with one dot: `Jsoup.parse(...)` and `document.title()`.

## Adding a package

| Command | Effect |
| --- | --- |
| `lidra add java org.jsoup:jsoup` | Adds the newest version |
| `lidra add java org.jsoup:jsoup 1.18.3` | Adds that version |
| `lidra remove java org.jsoup:jsoup` | Takes it out |
| `lidra guide java org.jsoup:jsoup` | Lists the classes of the package |
| `lidra guide java org.jsoup:jsoup Jsoup` | Lists every constructor, method and constant of one class |

Maven fetches the package and everything it needs. `packages.lock` holds each one with its fingerprint, so a later build uses the same files. The commands are described in full in [lidra add, remove, update and find](../tool/packages.md).

Three things need no package line:

- **Java's own classes.** Import them by their Java package: `from java "java.util"`. The project file still needs the `needs java` line.
- **A `.java` file beside the program.** Import it by its file name: `from java "Tea.java"`.
- **A package that other Java code finds by itself**, such as a JDBC driver that `java.sql` loads. It needs its line in the project file, and no import.

When a program imports Java and the project file has no `needs java` line, the check says which line to add:

```text
kitchen.lid:3:1: Tea.java needs Java, and project.lid has no line for it
  import Tea, Leaf, Strength, Pot from java "Tea.java"
  ^
  try: needs java 21
```

## What you import

An import names classes, not functions. A class inside another class goes by its own name, or by both names where its own is taken: `RequestBuilder` for `okhttp3.Request.Builder`.

| In Java | In Lidra |
| --- | --- |
| `new Pot("Brown Betty")` | `Pot("Brown Betty")` |
| `pot.fill(3)` | `pot.fill(cups: 3)` |
| A static method, `Jsoup.parse(page)` | `Jsoup.parse(html: page)` |
| A constant, `Tea.CUPS` | A function that takes nothing: `Tea.cups()` |
| A public field, `pot.name` | A function that takes nothing: `pot.name()` |
| `getCups()` | `get_cups()` |
| `toString()` | `to_text()` |
| What a Java `for` goes through (`Iterable`) | `items()` |
| A class whose name Lidra already uses, such as `Element` | `Java` goes in front: `JavaElement` |
| A method whose name is a word of Lidra, such as `match` | `java_` goes in front: `java_match` |

Names are written Lidra's way: `camelCase` becomes `snake_case`, and `UPPER_CASE` constants become lower case. The typings line keeps the Java name in quotes where the two differ, as in `fn Tea..cups "CUPS"() -> Int32`.

Where two packages of a library have a class of the same name, the check lists them and asks for the whole name in the typings file: `type Element "org.jsoup.nodes.Element"`.

## How types map

Lidra reads the library's class files itself. It does not start Java to check a program, and loading a class never runs the library's code.

| Java | Lidra |
| --- | --- |
| `String`, `char` | `Text` |
| `boolean` | `Bool` |
| `byte`, `short`, `int`, `long` and their boxed forms | `Int8`, `Int16`, `Int32`, `Int` |
| `float`, `double` | `Float32`, `Float` |
| `BigDecimal`, `BigInteger` | `Decimal`, `Int` |
| `T[]`, `List`, `Collection`, `Iterable`, `Stream` | `List<T>` |
| `byte[]` | `Bytes` |
| `Map`, `Set` | `Map`, `Set` |
| `Optional<T>`, or a result marked `@Nullable` | `Option<T>` |
| `Instant`, `LocalDate`, `Duration`, `Path` | `Time`, `Date`, `Duration`, `Text` |
| A `record` | A record |
| An `enum` | A choice type with the same cases |
| An interface with one method | A function, `fn(A) -> B` |
| `CompletableFuture<T>` | `T`: the call waits |
| `Object`, and a type parameter of a class | `Any` |
| Any other class | A held `type`: the object stays in Java |

A value arrives exactly or the call fails. A `BigInteger` too large for `Int` fails the call and names the number. The general rules are in [How types cross over](types.md).

The following file, `Tea.java`, stands beside the program and uses most rows of the table.

```java
import java.util.*;
import java.util.function.*;

public class Tea {
    public static final int CUPS = 4;

    public record Leaf(String name, int grams) {}
    public enum Strength { MILD, VERY_STRONG }

    public static Leaf more(Leaf leaf) { return new Leaf(leaf.name(), leaf.grams() + 5); }
    public static Strength of(Leaf leaf) { return leaf.grams() > 10 ? Strength.VERY_STRONG : Strength.MILD; }
    public static Optional<String> origin(String name) {
        return name.equals("Assam") ? Optional.of("India") : Optional.empty();
    }
    public static String grower(String name) { return name.equals("Assam") ? "Ann" : null; }
    public static List<String> each(List<String> names, Function<String, String> change) {
        return names.stream().map(change).toList();
    }

    public static class Empty extends RuntimeException {
        public Empty(String what) { super("the " + what + " is empty"); }
    }
    public static String pour(String pot) { throw new Empty(pot); }

    public static class Pot implements AutoCloseable {
        private int cups;
        public final String name;
        public Pot(String name) { this.name = name; }
        public Pot fill(int cups) { this.cups += cups; return this; }
        public int getCups() { return cups; }
        @Override public String toString() { return name + " with " + cups + " cups"; }
        @Override public void close() { System.err.println("emptied " + name); }
    }
}
```

```lidra
module Kitchen "Make tea with a Java class of our own."

import Tea, Leaf, Strength, Pot from java "Tea.java"

fn run(terminal: system.Terminal) fails JavaError {
  terminal.print("{try Tea.cups()} cups")

  const leaf = try Tea.more(Leaf(name: "Assam", grams: 8))
  terminal.print("{leaf.name} {leaf.grams}")
  match try Tea.of(leaf) {
    Mild => terminal.print("mild")
    VeryStrong => terminal.print("very strong")
  }

  terminal.print((try Tea.origin("Assam")) else "unknown")
  terminal.print((try Tea.origin("Sencha")) else "unknown")

  const loud = try Tea.each(
    names: ["assam", "sencha"],
    change: fn(name) { name.uppercase() },
  )
  terminal.print(loud.join(", "))

  const pot = try Pot("Brown Betty")
  const same = try pot.fill(cups: 3)
  terminal.print(
    "{try same.get_cups()} in {try pot.name()}: {try pot.to_text()}",
  )
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JavaError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run kitchen.lid
4 cups
Assam 13
very strong
India
unknown
ASSAM, SENCHA
3 in Brown Betty: Brown Betty with 3 cups
emptied Brown Betty
```

`lidra check` wrote these typings for it:

```lidra
typings for java "Tea.java"

type Tea
type Pot freed by close

type Leaf {
  name: Text
  grams: Int32
}

type Strength = Mild | VeryStrong

fn Pot(name: Text) -> Pot
fn Pot.fill(cups: Int32) -> Pot
fn Pot.get_cups() -> Int32
fn Pot.name() -> Text
fn Pot.to_text "toString"() -> Text
fn Tea..cups "CUPS"() -> Int32
fn Tea..each(names: List<Text>, change: fn(Text) -> Text) -> List<Text>
fn Tea..more(leaf: Leaf) -> Leaf
fn Tea..of(leaf: Leaf) -> Strength
fn Tea..origin(name: Text) -> Option<Text>
```

### Names of inputs

Input names come from the class file where it has them, then from the source that Maven keeps beside most libraries. Where neither has them, the inputs are called `first`, `second` and so on.

### Generic types

Java forgets a generic type once the code is compiled. For a generic method, such as `static <T> T last(List<T> all)`, the call says what `T` is, as it does for a generic function in Lidra. A type parameter of a class is `Any`, which you read with `Any.read`:

```lidra
import ArrayDeque from java "java.util"

fn turned(line: Text) -> Text fails JavaError, WrongKind {
  const stack = try ArrayDeque()
  for word in line.split(" ") { try stack.push(word) }
  var words: List<Text> = []
  while not (try stack.is_empty()) {
    const word: Text = try Any.read(stack.pop())
    words = words.add(word)
  }
  words.join(" ")
}
```

With `main` printing `try turned("one two three")`, the program gives:

```console
$ lidra run words.lid
three two one
```

### Classes and interfaces

An object of a held class stays in the JVM. Your program holds on to it and calls it. An input whose type is a held class also takes an object of any class that extends it, including a class of another library, so a method that asks for an `OutputStream` takes a `ByteArrayOutputStream`.

An interface with one method, such as `Function<String, String>` above, takes a Lidra function. If your function fails, the Java call ends and your program gets that same Lidra error. See [Classes and callbacks](classes-and-callbacks.md).

You cannot write a class in Lidra that extends a library's class or fills an interface with several methods. Write that class in a `.java` file beside the program and import it.

### Overloaded methods

Java allows several methods of one name. The typings file holds the form your call uses. When a second call uses another form, the check shows a line that gives it a name of its own:

```text
links.lid:7:45: Jsoup.parse has no value called base_uri
    const based = try Jsoup.parse(html: page, base_uri: base)
                                              ^
  its shape: fn Jsoup..parse(html: Text) -> Document
  another form: fn Jsoup..parse_with_base_uri "parse"(html: Text, base_uri: Text) -> Document
  try: write that line in typings/org.jsoup-jsoup.java.types.lid and call it here
```

Add the line to the typings file with an `own` line under it that says why, then call `Jsoup.parse_with_base_uri(...)`:

```lidra
fn Jsoup..parse_with_base_uri "parse"(html: Text, base_uri: Text) -> Document
  own "The form of parse that takes a base address."
```

## Null

A Java type does not say whether a value can be `null`. Lidra maps a result to `Option` only where the library says so, with `Optional<T>` or an annotation named `@Nullable` from any package. Everywhere else the typings say a plain value, and a `null` that comes back fails the call:

```text
Tea.java [NullPointerException]: Tea.grower gave null, where its line in the typings says Text. If it may, write Option<Text> there
```

When a method can give `null`, write `Option` in its line in the typings file. Java's own types allow that reading, so the line needs no `own`:

```lidra
fn Tea..grower(name: Text) -> Option<Text>
```

```lidra
fn run(terminal: system.Terminal) fails JavaError {
  terminal.print((try Tea.grower("Assam")) else "nobody")
  terminal.print((try Tea.grower("Sencha")) else "nobody")
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JavaError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run grower.lid
Ann
nobody
```

:::why
Marking every Java result as `Option` would make nearly every call need unwrapping, for a `null` that seldom comes. Kotlin made the same choice for Java types. Checking at the call keeps the rule that a value arrives exactly or the call fails.
:::

## Exceptions

Every call into Java can fail with `JavaError`, whether or not Java declares the exception as checked. A thrown exception ends the call and gives:

| Field | Holds |
| --- | --- |
| `library` | The package or file, such as `Tea.java` |
| `name` | The exception's class, such as `Empty` |
| `said` | The exception's message |
| `trace` | The exception and the lines where it was thrown |

```console
$ lidra run thrown.lid
library: Tea.java
name: Empty
code: 
said: the pot is empty
trace: Empty: the pot is empty
  at libraries//Tea.pour(Tea.java:23)
```

To handle one kind of exception by a name of your own, add an `error` line under the import. It takes the class it names and every class that extends it, so `error IOException as Unreadable` also takes `FileNotFoundException`.

```lidra
import Tea from java "Tea.java"
  error Empty as NothingLeft

error NothingLeft "nothing is left"

fn main(terminal: system.Terminal) {
  match Tea.pour("pot") {
    NothingLeft => terminal.print("nothing is left")
    JavaError(said) => terminal.print(said)
    text => terminal.print(text)
  }
}
```

```console
$ lidra run errors.lid
nothing is left
```

## Closing

A class that implements `AutoCloseable` has `freed by close` on its `type` line. Lidra calls `close` when your program lets go of the last value that holds the object, and nobody calls it by hand. The line `emptied Brown Betty` in the output above is that call.

An object that came from another is closed first: a query before its database.

## Async

A method that gives a `CompletableFuture<T>` has the result type `T`. The call waits for the future and gives its value, or fails with what the future failed with.

Calls to one library run one at a time. With `together` under the import, each call has a thread of its own in the JVM, so calls that your program makes [at once](../guide/at-once.md) also run at once in Java:

```lidra
import Tea from java "Tea.java"
  together

fn run(terminal: system.Terminal) fails JavaError {
  const all = try ["Assam", "Sencha"].map_together(fn(name) {
    try Tea.origin(name) else "unknown"
  })
  terminal.print(all.join(", "))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JavaError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run together.lid
India, unknown
```

Add `together` only for a library whose documentation says that it is safe to call from several threads.

## Kotlin

A Kotlin library on Maven Central is a Java library to Lidra: you add it and import its classes the same way. Three things differ.

### The `-jvm` package

A Kotlin library that also runs outside Java keeps its Java classes in a second package. `lidra add` says which:

```console
$ lidra add java com.github.ajalt.clikt:clikt-core
Fetching com.github.ajalt.clikt:clikt-core 5.2.1
com.github.ajalt.clikt:clikt-core has no classes for Java. Kotlin keeps these in a package of their own.
  try: lidra add java com.github.ajalt.clikt:clikt-core-jvm
$ lidra add java com.github.ajalt.clikt:clikt-core-jvm
Fetching com.github.ajalt.clikt:clikt-core-jvm 5.2.1
Added com.github.ajalt.clikt:clikt-core-jvm 5.2.1, and 2 packages that it needs.
```

### Default inputs

A Kotlin function can say what an input is when nobody gives it. In Lidra you leave such an input out, or give it by name, in any combination. Kotlin works out the defaults itself, also where one depends on another input.

Clikt's `UsageError` is declared in Kotlin with three inputs, of which `paramName` and `statusCode` have defaults:

```lidra
module Tool "Say why a command was refused."

import UsageError from java "com.github.ajalt.clikt:clikt-core-jvm"

fn run(terminal: system.Terminal) fails JavaError {
  const refused = try UsageError(message: "no such file", status_code: 2)
  terminal.print(
    "{try refused.get_message()} ({try refused.get_status_code()})",
  )
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JavaError as problem => system.exit(1, saying: problem.message)
  }
}
```

```console
$ lidra run tool.lid
no such file (2)
```

The typings line lists the defaults that the program gives under `options`, and leaves out the others:

```lidra
fn UsageError(message: Text, options { status_code: Int32 }) -> UsageError
```

`lidra guide` shows all of them:

```console
$ lidra guide java com.github.ajalt.clikt:clikt-core-jvm UsageError
...
fn UsageError(message: Text, options { param_name: Text, status_code: Int32 }) -> UsageError
...
```

Lidra reads which inputs have defaults, and what every input is called, from the notes that Kotlin's compiler leaves in the class file (`kotlin.Metadata`).

- An input that is needed but comes after one with a default is given by its name.
- Where two functions of one name have notes that do not tell them apart, every input has to be given.
- Where the notes are of a version that Lidra does not know, every input has to be given, and `lidra check` says so.

### Properties and file-level functions

A Kotlin property is a pair of Java methods, so `val message` is read with `get_message()`. Functions that a Kotlin file declares outside any class belong to a class named after the file: those of `Shop.kt` are imported as `ShopKt` and called as `ShopKt.greet(...)`.

:::planned
Kotlin's functions that suspend (`suspend fun`) cannot be called in Lidra 0.2.0. Call them from a small Kotlin or Java class of your own that waits for the result, and import that.
:::

## What must be installed

| To | You need |
| --- | --- |
| Check and build | A JDK (not only a runtime) and Maven |
| Run the built program | Java, in the version of the `needs java` line or newer |

`needs java 21` means the lowest version, and `needs java 21 exactly` allows only that one. A program that finds an older Java warns and starts anyway:

```text
warning: Grower needs Java 22 or newer, and found 21.0.13.1. It starts anyway.
```

When a tool is missing, the check says how to get it:

```text
Lidra needs Java for Java libraries, and it is not installed.
  try: install a JDK from adoptium.net
```

```text
Lidra needs Maven to fetch Java libraries, and it is not installed.
  try: install Maven from maven.apache.org
```

## How it is built and where it runs

All Java imports of a program share one JVM, which runs in a helper process beside the program. The JVM starts in the background when `main` begins, and only in a program that can reach a call to Java. See [Where a library runs](where-libraries-run.md).

`lidra build` writes the program and a folder beside it that holds the packages and Lidra's helper:

```console
$ lidra build kitchen.lid
Built kitchen
Another machine needs Java 21 or newer, and the folder kitchen.java beside the program.
```

Copy both to the other machine.

- **A crash is an error.** If the JVM ends during a call, the call fails with a `JavaError` such as `Java stopped with exit code 3 while Tea.java ran Tea.end`, and the next call gets a fresh JVM. Objects held from before the crash are gone.
- **What a library prints** with `System.out` or `System.err` goes to standard error, so it never mixes with what your program prints.
- **Access is not enforced.** Java removed the ability to hold a library back, so the `access` lines under a Java import only inform the reader. `lidra check` says so on every run, and `lidra intent` lists Java as able to reach anything. See [Access, crashes and unsafe](access-and-safety.md).

## What cannot be done

| You write | Lidra says |
| --- | --- |
| `unsafe "reason"` under a Java import | `Java runs beside the program, so its import cannot be unsafe. Inside, it would take over the program's signals and part of its memory for good` |
| `lidra build file.lid --wasm` | `java.util needs Java, which a .wasm file for the command line does not have` |
| `lidra build file.lid --android` | `org.jsoup:jsoup needs Java, which an app on a phone does not have` |

A program that imports Java builds only as a native program. `lidra check` shows this in its last line: `wasm: no, org.jsoup:jsoup needs Java (titles.lid:4)`.

In a trial with eight libraries, 17,550 of 23,086 public functions used only types that Lidra has a match for. For the rest, write a few lines of Java in a file beside the program that give the function a simpler form, and import that file.

## See also

- [Using libraries from other languages](overview.md)
- [Typings files](typings.md)
- [Classes and callbacks](classes-and-callbacks.md)
- [Where a library runs](where-libraries-run.md)
- [The project file](../packages/project-file.md)
- [Calling Lidra from other languages](export.md)
