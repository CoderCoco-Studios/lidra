---
title: Text
summary: The Text type, how values are put into a text, how text is counted and ordered, and every function of Text with its exact signature.
---

`Text` holds Unicode text. A `Text` is always valid: no value of the type holds half a character or bytes that are not text. Like every Lidra value, a text never changes. Each function on this page gives a new text and leaves the one it was called on as it was.

`Text` is a basic type, so its name cannot be reused by a program, and nothing on this page needs an import.

The examples on this page come in two forms. A whole program is shown with the command that ran it and what it printed. A line that starts with `test` states a fact that `lidra test` proved: the expression on that line is true. [Standard library overview](index.md#how-to-read-these-pages) explains both.

## Summary

| Name | Kind | Gives |
| --- | --- | --- |
| [`characters`](#characters) | Read | `List<Text>`: the characters a reader would count |
| [`bytes`](#bytes) | Read | `Bytes`: the text as UTF-8 |
| [`lowercase`](#lowercase), [`uppercase`](#uppercase) | Function | `Text` in the other size of letters |
| [`words`](#words) | Function | `List<Text>`: the words, without punctuation |
| [`lines`](#lines) | Function | `List<Text>`: the lines, without their line ends |
| [`split`](#split) | Function | `List<Text>`: the parts between a separator |
| [`contains`](#contains), [`starts_with`](#starts_with), [`ends_with`](#ends_with) | Function | `Bool` |
| [`is_digit`](#is_digit), [`is_letter`](#is_letter), [`is_space`](#is_space) | Function | `Bool`: whether every character is one |
| [`is_empty`](#is_empty) | Function | `Bool` |
| [`trimmed`](#trimmed) | Function | `Text` without spaces at its ends |
| [`replace`](#replace) | Function | `Text` with every place changed |
| [`after`](#after), [`before`](#before) | Function | `Option<Text>`: what follows or comes before a part |
| [`padded`](#padded), [`padded_end`](#padded_end) | Function | `Text` of at least a given number of characters |

"Read" means the name is written without parentheses: `name.characters`, not `name.characters()`.

## Writing a text

A text is written between double quotes on one line. These marks stand for characters that cannot be typed there:

| Written | Stands for |
| --- | --- |
| `\"` | A double quote |
| `\\` | A backslash |
| `\n`, `\t`, `\r` | A new line, a tab, a carriage return |
| `\{`, `\}` | A plain brace |
| `\u{1F375}` | The Unicode character with that hexadecimal number |

Any other character after a backslash is refused:

```console
$ lidra check wrong_escape.lid
wrong_escape.lid:6:21: a text cannot hold \d. It can hold \", \\, \n, \t, \r, \{, \} and \u{...}
    terminal.print("C:\dir")
                      ^
  goal WrongEscape: Show a mistake that the checker refuses.
```

A text of several lines is written between `"""` marks. It holds the lines between the line of the opening marks and the closing marks, without the spaces that all of those lines share at their start. [Lexical structure](../reference/lexical-structure.md) gives the exact rules.

## Putting values into a text

Braces in a text hold an expression, and the text holds its value in their place. This is the only way to join texts: Lidra has no `+` for text.

```lidra
goal Inserting "Show what a text holds after values are put into it."

module Inserting for Inserting

fn main(terminal: Terminal) {
  const name = "Mira"
  const count = 3
  const price = 2.50
  const ratio = Float(1) / Float(3)
  terminal.print("{name} bought {count} cups for {price * count}.")
  terminal.print("Each costs {price.to_text(places: 2)}, a share of {ratio}.")
  terminal.print(
    "A tab:\t| a quote: \" | a backslash: \\ | braces: \{ \} | \u{1F375}",
  )
  const letter = """
  Dear {name},
    your {count} cups are ready.
  """
  terminal.print(letter)
}
```

```console
$ lidra run inserting.lid
Mira bought 3 cups for 7.5.
Each costs 2.50, a share of 0.3333333333333333.
A tab:	| a quote: " | a backslash: \ | braces: { } | 🍵
Dear Mira,
  your 3 cups are ready.
```

The rules for what braces may hold:

| Rule | Reason |
| --- | --- |
| The value is a `Text` or a number | Every other type has more than one sensible form, so the code says which: `to_text`, `join`, or a `match` |
| The expression cannot fail | Nothing around the braces could handle the error |
| The expression holds no quote and no brace | A text stays readable at a glance, and ends at its first quote |

A number in braces is written in its shortest exact form: an `Int` as its digits, a `Decimal` without zeros at its end (`2.50` is written `2.5`), a `Float` as the shortest digits that read back as the same value. For a fixed number of places, a comma between thousands, or another base, call the number's `to_text`. [Numbers](numbers.md#writing-a-number-as-text) lists every form.

Each rule has its own message. A value that is not a text or a number:

```console
$ lidra check wrong_bool.lid
wrong_bool.lid:7:27: only a Text or a number can go in braces, and ready is a Bool
    terminal.print("Ready: {ready}")
                            ^
  goal WrongBool: Show a mistake that the checker refuses.
```

An expression that can fail:

```console
$ lidra check wrong_fails.lid
wrong_fails.lid:7:20: Int(typed) can fail with NotANumber, and braces cannot. Work it out on a line before
    terminal.print("{Int(typed)}")
                     ^
  goal WrongFails: Show a mistake that the checker refuses.
```

An expression that holds a quote. The fix is a `const` on the line before:

```console
$ lidra check wrong_quote.lid
wrong_quote.lid:7:19: braces in a text hold a value, without quotes. For a plain brace, write \{ or \}
    terminal.print("{names.join(", ")}")
                    ^
  goal WrongQuote: Show a mistake that the checker refuses.
```

And `+` between texts:

```console
$ lidra check wrong_plus.lid
wrong_plus.lid:7:18: + adds numbers, but got a Text. To join texts, put them in braces
    terminal.print("Hello, " + name)
                   ^
  try: "Hello, {name}"
  goal WrongPlus: Show a mistake that the checker refuses.
```

:::why
One way to build a text means one thing to read. A text with braces shows its final shape, where a chain of `+` hides it between quotes and operators.
:::

## Counting a text

`Text` has no `length`. Languages disagree about what the length of a text is: the thumbs-up sign with a skin tone is one character to a reader, 2 in Python, 4 in Java and JavaScript, and 8 in Rust and Go. Lidra has two named counts instead, and the code says which one it means.

```lidra
goal Counting "Show the two ways to count a text."

module Counting for Counting

fn main(terminal: Terminal) {
  for word in ["tea", "naïve", "👍🏽", "🇫🇷"] {
    const shown = word.padded_end(to: 6, with: " ")
    terminal.print(
      "{shown} characters: {word.characters.count}  bytes: {word.bytes.count}",
    )
  }
}
```

```console
$ lidra run counting.lid
tea    characters: 3  bytes: 3
naïve  characters: 5  bytes: 6
👍🏽      characters: 1  bytes: 8
🇫🇷      characters: 1  bytes: 8
```

A character here is a Unicode grapheme cluster: a letter with its accents, an emoji with its skin tone, a flag, a Korean syllable. Every function on this page that counts or pads works in these characters (`TYPE-020`).

Asking for `length` gives the two names:

```console
$ lidra check wrong_length.lid
wrong_length.lid:7:25: a Text has no length, because languages count it differently. Use characters.count for what a reader sees, or bytes.count
    terminal.print("{name.length}")
                          ^
  goal WrongLength: Show a mistake that the checker refuses.
```

A text has no positions either: `name[0]` is refused with `[ ] looks something up in a list or a map, and this is a Text`, and `for` does not go through a text. Both work on `name.characters`, which is a list.

## Comparing and ordering

`==` and `!=` compare two texts code point by code point. Lidra does not normalize text, so a letter written as one code point is not equal to the same letter written as a base letter and a combining accent.

`<`, `<=`, `>` and `>=` order two texts by their Unicode code points. The first difference decides, and a shorter text comes before a longer one that starts with it (`EXPR-053`). This is the order `sorted` uses. It is the same on every system, and it is not the order of a dictionary: every capital letter comes before every small one, and digits compare as characters.

```lidra
test "apple" < "apples"
test "Zebra" < "apple"
test "10" < "9"
test "e" < "é"
test "é" != "e\u{301}"
test "tea" == "tea"
test least(a: "pear", b: "apple") == "apple"
```

To order without regard to capitals, sort by a key: `names.sorted_by(fn(name) { name.lowercase() })`. See [Sorting](sorting.md).

## Taking a text apart with a pattern

A `match` on a text can use a text with braces as a pattern. Each name in braces takes the part of the text that stands there. This does most of what other languages use regular expressions for, which Lidra does not have.

```lidra
goal Matching "Take a command apart with a text pattern."

module Matching for Matching

fn answer(command: Text) -> Text {
  match command {
    "add {title}" => "Adding {title}."
    "remove {title}" => "Removing {title}."
    "list" => "Listing."
    _ => "I do not know that."
  }
}
test answer("add milk") == "Adding milk."
test answer("dance") == "I do not know that."

fn main(terminal: Terminal) {
  terminal.print(answer("add green tea"))
  terminal.print(answer("list"))
}
```

```console
$ lidra run matching.lid
Adding green tea.
Listing.
```

[Patterns](../reference/patterns.md) defines text patterns in full.

## Functions

### characters

```lidra
fn Text.characters -> List<Text>
```

Gives the characters of the text in order, each as a `Text` of one character.

A character is a grapheme cluster, so a letter and its combining accent are one item, and so is a flag made of two code points. An empty text gives an empty list. `text.characters.count` is the number of characters a reader sees.

```lidra
test "naïve".characters == ["n", "a", "ï", "v", "e"]
test "👍🏽".characters.count == 1
test "e\u{301}".characters.count == 1
test "🇫🇷🇯🇵".characters == ["🇫🇷", "🇯🇵"]
test "".characters.is_empty()
```

### bytes

```lidra
fn Text.bytes -> Bytes
```

Gives the text as its UTF-8 bytes.

`text.bytes.count` is the size of the text in a file or on a network. [Bytes](bytes.md) has the functions of the result, and `Bytes.to_text` for the way back.

```lidra
test "👍🏽".bytes.count == 8
test "tea".bytes.count == 3
test "tea".bytes.to_hex() == "746561"
```

### lowercase

```lidra
fn Text.lowercase() -> Text
```

Gives the text with every capital letter as its small letter.

The change follows Unicode's tables for every script, not only for `A` to `Z`, and is the same for every reader's language and on every system. Each code point becomes one code point. Characters that have no small form stay as they are.

```lidra
test "Straße ÉCOLE".lowercase() == "straße école"
test "tea 42".lowercase() == "tea 42"
```

### uppercase

```lidra
fn Text.uppercase() -> Text
```

Gives the text with every small letter as its capital letter.

The change follows Unicode's tables and is the same on every system. A letter whose capital form is several letters becomes all of them, so the result can have more characters than the text had.

```lidra
test "straße école".uppercase() == "STRASSE ÉCOLE"
test "ﬁ".uppercase() == "FI"
```

### words

```lidra
fn Text.words() -> List<Text>
```

Gives the words of the text in order.

A word is a run of letters and digits, with the accents on them. An apostrophe between two such characters stays in the word, so `fox's` is one word. Everything else separates words and is dropped: spaces, punctuation, hyphens and signs. So `-5` gives the word `5`. To keep punctuation, use [`split`](#split) with a space.

```lidra
test "The quick-brown fox's 42 hats, -5 naïve.".words() == [
  "The",
  "quick",
  "brown",
  "fox's",
  "42",
  "hats",
  "5",
  "naïve",
]
test "'quoted'".words() == ["quoted"]
test "   ".words().is_empty()
```

### lines

```lidra
fn Text.lines() -> List<Text>
```

Gives the lines of the text in order, without their line ends.

A line ends at `\n`, and a `\r` right before it is dropped too, so files written on Windows and on Linux give the same lines. A line end at the very end of the text does not start one more, empty line. An empty text gives no lines.

```lidra
test "one\ntwo\r\nthree\n".lines() == ["one", "two", "three"]
test "one\n\ntwo".lines() == ["one", "", "two"]
test "".lines().is_empty()
test "\n".lines() == [""]
```

### split

```lidra
fn Text.split(by: Text) -> List<Text>
```

Gives the parts of the text that lie between each place that holds `by`.

The result always has one more item than the text has separators, so two separators side by side give an empty text between them, and a text without the separator gives a list of itself. An empty text gives a list of one empty text. When `by` is empty, the result is the text's [`characters`](#characters).

```lidra
test "a,b,,c".split(",") == ["a", "b", "", "c"]
test "a, b".split(", ") == ["a", "b"]
test "".split(",") == [""]
test "abc".split("") == ["a", "b", "c"]
test "abc".split("x") == ["abc"]
```

The way back is `join` on a [list of texts](lists.md#join).

### contains

```lidra
fn Text.contains(part: Text) -> Bool
```

Gives `true` when the text holds `part` somewhere.

Capital and small letters differ. Every text contains the empty text.

```lidra
test "tea".contains("ea")
test not "Tea".contains("tea")
test "tea".contains("")
```

### starts_with

```lidra
fn Text.starts_with(part: Text) -> Bool
```

Gives `true` when the text begins with `part`.

```lidra
test "tea".starts_with("te")
test not "tea".starts_with("ea")
test "tea".starts_with("")
```

### ends_with

```lidra
fn Text.ends_with(part: Text) -> Bool
```

Gives `true` when the text ends with `part`.

```lidra
test "tea".ends_with("ea")
test not "tea".ends_with("te")
```

### is_digit

```lidra
fn Text.is_digit() -> Bool
```

Gives `true` when the text has at least one character and every character is one of `0` to `9`.

A sign, a point or a digit of another script makes it `false`. A text for which `is_digit` is true may still be too long for an `Int`: `Int(text)` is the test of whether a text is a number.

```lidra
test "0427".is_digit()
test not "-5".is_digit()
test not "4.2".is_digit()
test not "٣".is_digit()
test not "".is_digit()
```

### is_letter

```lidra
fn Text.is_letter() -> Bool
```

Gives `true` when the text has at least one character and every character is a letter.

Letters of every script count, with their accents. Digits, spaces and punctuation do not. An empty text gives `false` (`VAL-010`).

```lidra
test "Éa".is_letter()
test "naïve".is_letter()
test not "a1".is_letter()
test not "a b".is_letter()
test not "".is_letter()
```

### is_space

```lidra
fn Text.is_space() -> Bool
```

Gives `true` when the text has at least one character and every character is white space.

White space is the space, the tab, the line ends, and Unicode's other spaces such as the no-break space. An empty text gives `false`.

```lidra
test " \t\n".is_space()
test "\u{a0}".is_space()
test not " a ".is_space()
test not "".is_space()
```

### is_empty

```lidra
fn Text.is_empty() -> Bool
```

Gives `true` when the text has no characters.

A text of spaces is not empty. Use `text.trimmed().is_empty()` to ask whether a text holds nothing a reader would see.

```lidra
test "".is_empty()
test not " ".is_empty()
```

### trimmed

```lidra
fn Text.trimmed() -> Text
```

Gives the text without the spaces, tabs and line ends at its start and its end.

Spaces inside the text stay. Only the space, `\t`, `\r` and `\n` are removed: other Unicode spaces, such as the no-break space that [`is_space`](#is_space) accepts, stay where they are.

```lidra
test "  tea \n".trimmed() == "tea"
test "a  b".trimmed() == "a  b"
test "\u{a0}tea".trimmed() == "\u{a0}tea"
```

### replace

```lidra
fn Text.replace(each: Text, with: Text) -> Text
```

Gives the text with every place that holds `each` changed to `with`.

The search goes from the start and carries on after each change, so the text that a change put in is not searched again. When `each` is empty or is not in the text, the result is the text unchanged (`VAL-011`). An empty `with` removes every place.

```lidra
test "banana".replace(each: "an", with: "AN") == "bANANa"
test "aaa".replace(each: "aa", with: "a") == "aa"
test "a-b-c".replace(each: "-", with: "") == "abc"
test "abc".replace(each: "", with: "x") == "abc"
test "abc".replace(each: "z", with: "x") == "abc"
```

### after

```lidra
fn Text.after(part: Text) -> Option<Text>
```

Gives the text that follows the first place that holds `part`, or `None` when the text does not hold it.

The result is `Some("")` when the part stands at the very end. An empty `part` is found at the start, so the result is the whole text.

```lidra
test "key=value=more".after("=") == Some("value=more")
test "key=".after("=") == Some("")
test "key".after("=") == None
test "key".after("") == Some("key")
```

### before

```lidra
fn Text.before(part: Text) -> Option<Text>
```

Gives the text that comes before the first place that holds `part`, or `None` when the text does not hold it.

```lidra
test "key=value=more".before("=") == Some("key")
test "=value".before("=") == Some("")
test "key".before("=") == None
```

`before` and `after` together take a line apart at a sign:

```lidra
goal SettingsLine "Read one line of a settings file into its name and value."

module SettingsLine for SettingsLine

type Setting {
  name: Text
  value: Text
}

fn setting(line: Text) -> Option<Setting> {
  const name = line.before("=") else return None
  const value = line.after("=") else return None
  Some(Setting(name: name.trimmed().lowercase(), value: value.trimmed()))
}
test setting(" Color = dark blue ") == Some(Setting(
  name: "color",
  value: "dark blue",
))
test setting("no sign here") == None

fn main(terminal: Terminal) {
  const file = "Color = dark blue\nsize=12\n\nnot a setting\n"
  for line in file.lines() {
    if setting(line) is Some(found) {
      const name = found.name.padded_end(to: 8, with: ".")
      terminal.print("{name} {found.value}")
    }
  }
}
```

```console
$ lidra run settings_line.lid
color... dark blue
size.... 12
```

### padded

```lidra
fn Text.padded(to: Int, with: Text) -> Text
```

Gives the text with characters of `with` added before it until it has at least `to` characters.

A text that already has `to` characters or more is given back unchanged: `padded` never shortens (`VAL-013`). When `with` has several characters they are used in turn, starting again from the first. When `with` is empty, nothing is added. The count is in [characters](#counting-a-text), not bytes.

```lidra
test "7".padded(to: 3, with: "0") == "007"
test "12345".padded(to: 3, with: "0") == "12345"
test "7".padded(to: 4, with: "ab") == "aba7"
test "7".padded(to: 3, with: "") == "7"
test "é".padded(to: 3, with: ".") == "..é"
```

### padded_end

```lidra
fn Text.padded_end(to: Int, with: Text) -> Text
```

Gives the text with characters of `with` added after it until it has at least `to` characters.

It follows the same rules as [`padded`](#padded). Use it to line up a column of names.

```lidra
test "tea".padded_end(to: 6, with: ".") == "tea..."
test "tea".padded_end(to: 6, with: "ab") == "teaaba"
test "tea".padded_end(to: 2, with: ".") == "tea"
```

## Turning other values into text, and back

| From | To a text | From a text |
| --- | --- | --- |
| `Int`, `Decimal` | Braces, or [`to_text`](numbers.md#writing-a-number-as-text) | [`Int(text)`, `Decimal(text)`](numbers.md#reading-a-number-from-text), which fail with `NotANumber` |
| `Float` | Braces, or `to_text(places:)` | `Decimal(text)`, then `Float(...)` |
| `Bool` | An `if` or a `match` | A `match` on the text |
| `List<Text>` | [`join`](lists.md#join) | [`split`](#split), [`lines`](#lines), [`words`](#words) |
| `Bytes` | `bytes.to_text()`, which fails with `NotText` | [`text.bytes`](#bytes) |
| Dates and times | `to_text()`, see [Time and dates](time.md) | `Date.read(text)` and its like |
| Any data | `Json.write(value)`, see [JSON](json.md) | `Json.read(text)` |

## Names from other languages

When code calls a name that `Text` does not have and another language uses that name, the checker's message gives Lidra's name (`VAL-004`).

```console
$ lidra check wrong_trim.lid
wrong_trim.lid:5:46: a Text cannot trim
  fn main(terminal: Terminal) { terminal.print(" tea ".trim()) }
                                               ^
  try: trimmed
  goal WrongTrim: Show a mistake that the checker refuses.
```

| Elsewhere | In Lidra |
| --- | --- |
| `length`, `len`, `size` | `characters.count` or `bytes.count` |
| `toUpperCase`, `upper`, `upcase` | `uppercase` |
| `toLowerCase`, `lower`, `downcase` | `lowercase` |
| `trim`, `strip`, `chomp` | `trimmed` |
| `startsWith`, `hasPrefix` | `starts_with` |
| `endsWith`, `hasSuffix` | `ends_with` |
| `includes`, `has` | `contains` |
| `replaceAll`, `gsub`, `sub` | `replace` |
| `chars`, `toCharArray`, `graphemes` | `characters` |
| `splitlines` | `lines` |
| `padStart`, `ljust`, `padLeft` | `padded` |
| `padEnd`, `rjust`, `padRight` | `padded_end` |
| `isBlank`, `empty` | `is_empty` |
| `isNumeric`, `isDigits` | `is_digit` |
| `isAlpha` | `is_letter` |
| `isWhitespace` | `is_space` |
| `substring`, `slice` | `characters` with `take` and `drop`, or `after` and `before` |
| `+`, `concat` | Braces: `"{first}{second}"` |
| A regular expression | A text pattern in `match`, or `split` |

## See also

- [Standard library overview](index.md)
- [Numbers](numbers.md), for `to_text` and reading numbers
- [List](lists.md), for what `characters`, `words`, `lines` and `split` give
- [Bytes](bytes.md)
- [Lexical structure](../reference/lexical-structure.md), for how a text is written in code
- [Patterns](../reference/patterns.md), for text patterns in `match`
