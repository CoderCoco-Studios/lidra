---
title: Lexical structure
summary: How a Lidra source file is split into tokens: characters, lines, names, keywords, numbers, texts and signs.
---

This page defines the tokens of Lidra and the role of line breaks. The productions here describe characters. The productions on every other page describe tokens.

## Characters

A source file is a sequence of Unicode characters encoded as UTF-8. A byte order mark at the start of a file is skipped.

Outside text literals, a file may hold only:

- the letters `a` to `z` and `A` to `Z`, the digits `0` to `9` and `_`
- the characters of the [signs](#signs)
- space, tab, carriage return and line feed

Any other character outside a text is refused. Inside a text literal, every character is allowed.

```console
$ lidra check semicolon.lid
semicolon.lid:3:20: Lidra does not use ;
  fn one() -> Int { 1; }
                     ^
  module Semicolon: Show a character Lidra does not use.
```

## No comments

Lidra has no comments. The character `#`, and the characters `//`, are refused anywhere outside a text (`LANG-006`).

```console
$ lidra check comment.lid
comment.lid:3:1: Lidra has no comments. Put the reason in a goal, rule or choice, where it is checked
  // The price of one tea.
  ^
  module Comment: Show that a comment is refused.
```

:::why
A comment is a claim about the code that nothing checks, so it drifts from the code it describes. Lidra gives each thing a comment is used for a checked form: what code is for is a `goal`, what must hold is a `rule` with a test, why one way was picked over another is a `choice`. See [Intent declarations](intent.md).
:::

## White space

Spaces, tabs and carriage returns separate tokens and have no other meaning, with one exception: a line under an import starts with a space or a tab. See [Lines under an import](source-files.md#lines-under-an-import). Indentation is not significant anywhere else.

A line feed separates tokens too, and is also recorded: the reader knows for every token whether a line break stands before it, and whether more than one does. A line break ends a line, as [Lines](#lines) describes. A blank line between two statements or declarations is kept by the standard layout, which never keeps more than one.

## Lines

Lidra has no statement terminator. A line break ends:

- a goal, rule or choice
- the `module` or `app` line, a `state` line, and an import or a line under an import
- a declaration
- a statement in a block
- each clause of a function that is written on a line of its own

Inside a block, two statements on one line are refused, and a line break is required between them.

### Where an expression continues on the next line

A line break ends an expression, with these exceptions:

| Place | Rule |
| --- | --- |
| Inside `( )` or `[ ]` | A line break is white space only. A call's arguments, a list, a map and a parenthesized expression can take as many lines as they need |
| After a binary operator | The operand may stand on the next line. The operator stays at the end of the first line |
| Before `.` | A line that starts with `.` continues the expression on the line before it |
| After `=`, `=>`, `:` and `,` | What follows may stand on the next line |

A block's opening `{` stands on the line of what it belongs to. Inside `{ }` each line is a statement again, even where the braces stand inside parentheses.

```lidra
fn main(terminal: system.Terminal) {
  const sum = 1 +
    2
  const words = [
    "one",
    "two",
  ]
  const count = words
    .map(fn(word) { word.uppercase() })
    .count
  const fits = (sum > 2
    and count == 2)
  terminal.print("{sum} {count}")
  if fits { terminal.print("fits") }
}
```

```console
$ lidra run breaks.lid
3 2
fits
```

A line in a block may not start with `+`, `*`, `/`, `==`, `!=`, `<`, `>`, `<=` or `>=`. A line that starts with `-` is a new statement that begins with a negative value.

```console
$ lidra check sign_first.lid
sign_first.lid:5:3: a line does not start with +. Put it at the end of the line before, inside parentheses
    + 2
    ^
  module SignFirst: Show a line that starts with a sign.
```

### The opening brace

The `{` that opens a block stands at the end of the line that it belongs to, never at the start of the next one (`EXPR-092`). There is one exception: when a function, action, view or type has clauses or reasons on lines of their own, the `{` stands alone on the line after the last of them. [Declarations](declarations.md#clauses) shows that form.

```console
$ lidra check brace_line.lid
brace_line.lid:3:15: { goes at the end of this line
  fn one() -> Int
                ^
  module BraceLine: Show a brace on a line of its own.
```

### The standard layout

`lidra check` rewrites each file of the program in Lidra's layout before it checks it. The layout changes only spaces, line breaks and commas at the end of a line: it puts one statement on a line, indents by two spaces, and splits a call, list or parameter list that would pass 80 characters. A file that is already in the layout is not written (`LANG-060`, `LANG-064`). The example above is shown as it was typed. After `lidra check`, each of its values that fits on one line stands on one line.

Because of the layout, the rules of this section decide what the reader accepts, and not what a checked file looks like. [Layout and naming conventions](../guide/style.md) describes the layout.

## Tokens

There are five kinds of token: names, keywords, numbers, texts and signs. The reader takes the longest sequence of characters that forms a token.

## Names

```grammar
name       = ( letter | "_" ) { letter | digit | "_" } .
letter     = "a" ... "z" | "A" ... "Z" .
digit      = "0" ... "9" .
upper_name = name .
lower_name = name .
word       = name | keyword .
```

A name is a sequence of ASCII letters, digits and `_` that does not start with a digit and is not a [keyword](#keywords). An `upper_name` is a name whose first character is a capital letter. A `lower_name` is a name whose first character is a small letter. A name that starts with `_` is neither, and no declaration accepts one, apart from the name `_` alone. Names are case-sensitive. There is no limit on length.

A name may not hold a letter outside `a` to `z`, in either case (`LANG-007`). Letters of any language are allowed inside texts.

```console
$ lidra check letter.lid
letter.lid:4:12: names use only the letters a to z, digits and _, not é
    const café = 1
             ^
  module Letter: Show a letter outside a to z.
```

The name `_` alone is special: it stands for a value that is not needed, it declares nothing, and it cannot be read. See [Names and scopes](names-and-scopes.md#the-name-_).

Whether a declaration needs an `upper_name` or a `lower_name` is fixed by what it declares. See [The case of a name](names-and-scopes.md#the-case-of-a-name).

## Keywords

These 44 words are reserved. None can be used as a name (`LANG-007`).

```text
action    and       app       as        break     bug       choice
const     continue  else      ends      error     export    fail
fails     false     fn        for       goal      if        import
in        is        keeps     keyed     match     module    not
or        recursive return    rule      state     test      to
together  true      try       type      until     var       view
while     with
```

```console
$ lidra check word_name.lid
word_name.lid:3:11: in is a Lidra word, so it cannot be a name
  fn double(in: Int) -> Int { in * 2 }
            ^
  module WordName: Show that a keyword is not a name.
```

After `.`, any word is read as the name of a field or function, so a library can offer a function named like a keyword. [Keywords and operators](keywords.md) says where each keyword is used.

### Words with a meaning in one place

The following words are ordinary names. Each has a special meaning only at one position in the grammar, and can be used as a name everywhere else.

| Position | Words |
| --- | --- |
| In an import, or after an app's name | `from` `file` `js` `python` `java` `rust` `go` `c` `lidra` `module` `on` |
| Under an import | `access` `none` `everything` `unsafe` `real` `device` |
| In a function or a type | `shared` `include` `untested` `value` |
| In a test | `after` `typing` `asking` `doing` `shows` `any` `skipped` `speed` |
| In a tests file | `tests` `mock` `at` `like` `step` `swap` |

For example, `shared` marks a parameter only where it stands directly before a parameter's name. Anywhere else it is a name like any other.

## Numbers

```grammar
number        = decimal_lit | hex_lit | binary_lit .
decimal_lit   = digits [ "." digits ] [ "e" [ "-" ] digits ] .
hex_lit       = "0x" hex_digit { [ "_" ] hex_digit } .
binary_lit    = "0b" binary_digit { [ "_" ] binary_digit } .
digits        = digit { [ "_" ] digit } .
hex_digit     = digit | "a" ... "f" | "A" ... "F" .
binary_digit  = "0" | "1" .
```

| Form | Example | Value |
| --- | --- | --- |
| Whole number | `42`, `1_000_000` | Forty-two, one million |
| With a fraction | `0.25` | One quarter |
| With an exponent | `1.5e9`, `2e-3` | 1500000000, 0.002 |
| Hexadecimal | `0xFF` | 255 |
| Binary | `0b1010` | 10 |

Static rules:

- An `_` stands between two digits. It cannot start or end a run of digits or follow another `_`.
- A fraction needs a digit on both sides of the point. In `7.quotient(2)` the point is followed by a letter, so `7` is a whole number and `.quotient` is a call on it. `.5` is not a number.
- The exponent mark is a small `e`. It may be followed by `-`, but not by `+`.
- The marks `0x` and `0b` are written in small letters. Hexadecimal digits may be in either case.
- A number may not run into a letter: `12abc` is refused.
- A number literal has no sign. `-5` is the unary operator `-` applied to `5`. See [Expressions](expressions.md).

A literal without a fraction or exponent is a whole number, and a literal with either is a `Decimal`, unless the place it stands in expects another number type. A literal that its type cannot hold is refused. [Number literals](types.md#number-literals) has the rules.

```console
$ lidra check too_big.lid
too_big.lid:3:20: 9223372036854775808 is too big for an Int
  fn size() -> Int { 9_223_372_036_854_775_808 }
                     ^
  module TooBig: Show a number no Int holds.
```

```console
$ lidra check exponent.lid
exponent.lid:3:24: a name cannot start with a digit: 1E3
  fn size() -> Decimal { 1E3 }
                         ^
  module Exponent: Show a capital E.
```

## Texts

```grammar
text       = short_text | long_text .
short_text = "\"" { text_char | escape | insert } "\"" .
long_text  = "\"\"\"" newline { text_char | escape | insert | newline } newline "\"\"\"" .
escape     = "\\" ( "n" | "t" | "r" | "\"" | "\\" | "{" | "}" | "u" "{" hex_digit { hex_digit } "}" ) .
insert     = "{" Expression "}" .
plain_text = text .
```

A `text_char` is any character except `"`, `\`, `{`, `}` and a line break in a short text, and any character except `\`, `{` and `}` in a long text.

A text literal has the type `Text`. A `plain_text` is a text with no insert. The grammar asks for one wherever the words are read while building: the reason of a goal, rule or choice, the name of a library, the name of a file.

### Short texts

A short text starts and ends with `"` on one line (`LANG-033`).

```console
$ lidra check open_text.lid
open_text.lid:3:25: this text has no closing quote on its line
  fn greeting() -> Text { "Hello
                          ^
  module OpenText: Show a text that never closes.
```

### Escapes

| Escape | Character |
| --- | --- |
| `\n` | Line feed |
| `\t` | Tab |
| `\r` | Carriage return |
| `\"` | Quote |
| `\\` | Backslash |
| `\{` `\}` | Braces |
| `\u{1F600}` | The Unicode character with that hexadecimal number |

Any other character after a backslash is refused, and so is a `\u{...}` whose number is not a Unicode character (`LANG-032`, `EXPR-002`).

```console
$ lidra check escape.lid
escape.lid:3:24: a text cannot hold \d. It can hold \", \\, \n, \t, \r, \{, \} and \u{...}
  fn path() -> Text { "C:\dir" }
                         ^
  module Escape: Show an unknown escape.
```

### Inserts

Braces in a text hold an [expression](expressions.md). When the text is evaluated, the value of the expression is written in its place (`LANG-030`).

Static rules:

- The expression has the type `Text` or a number type. Any other type is refused (`LANG-031`).
- The expression is written on one line and holds no `"`, `{` or `}`. A value that needs a text or a block of its own is given a name on the line before.
- A brace that is not part of an insert is written `\{` or `\}`.
- The reason of a goal, rule or choice, and every other `plain_text`, has no insert.

```console
$ lidra check insert.lid
insert.lid:3:46: only a Text or a number can go in braces, and items is a List<Int>
  fn show(items: List<Int>) -> Text { "Items: {items}" }
                                               ^
  try: a const on a line before, with items.join(", ")
  module Insert: Show a value that cannot be inserted.
```

```console
$ lidra check brace.lid
brace.lid:3:23: braces in a text hold a value, without quotes. For a plain brace, write \{ or \}
  fn set() -> Text { "a } b" }
                        ^
  module Brace: Show a brace that holds no value.
```

### Long texts

A long text stands between two `"""` marks and may hold line breaks (`EXPR-003`).

Static rules:

- Nothing but white space follows the opening `"""` on its line. The text starts on the next line.
- The closing `"""` stands on a line of its own.

The value is worked out as follows:

1. The lines between the two marks are taken. The line break before the closing mark is not part of the text.
2. The smallest number of leading spaces on any line that is not blank is found, and that many spaces are removed from the start of every line.
3. Escapes and inserts are read as in a short text. A `"` needs no backslash.

Each line break in the value is one line feed, whatever the file uses.

```lidra
fn main(terminal: system.Terminal) {
  const million = 1_000_000
  const quarter = 0.25
  const big = 1.5e9
  const small = 2e-3
  const mask = 0xFF
  const bits = 0b1010
  const who = "Ann"
  terminal.print("{million} {quarter} {big} {small} {mask} {bits}")
  terminal.print(
    "Hello, {who}. Braces: \{ and \}. A quote: \". Tab:\tend. \u{1F600}",
  )
  terminal.print("{million + 1} and {who.uppercase()}")
  const note = """
  Dear {who},
    this text keeps its line breaks.
  """
  terminal.print(note)
}
```

```console
$ lidra run tokens.lid
1000000 0.25 1500000000 0.002 255 10
Hello, Ann. Braces: { and }. A quote: ". Tab:	end. 😀
1000001 and ANN
Dear Ann,
  this text keeps its line breaks.
```

## Signs

These are the operators and punctuation of Lidra.

```text
+    -    *    /    =    +=   -=   *=   /=
==   !=   <    <=   >    >=   ->   =>   ..
(    )    [    ]    {    }    ,    :    .    |
```

Where two signs could be read, the longer one is taken: `<=` is one sign, not `<` followed by `=`. [Keywords and operators](keywords.md) says what each sign does.

### Signs of other languages

The reader knows the signs below from other languages. Each is refused with a message that gives Lidra's form.

| Sign | Lidra's form |
| --- | --- |
| `&&` | `and` |
| `\|\|` | `or` |
| `!` | `not` |
| `a ? b : c` | `if a { b } else { c }` |
| `a ?? b` | `a else b` |
| `n++` | `n += 1` |
| `n--` | `n -= 1` |
| `a % b` | `a.remainder(b)` |
| `a ** b` | `a.power(b)` |
| `a << b` | `a.shift_left(b)` |
| `a & b` | `a.bit_and(b)` |
| `a ^ b` | `a.bit_xor(b)` |
| `~a` | `a.bit_not()` |

```console
$ lidra check percent.lid
percent.lid:3:28: Lidra writes a % b as a.remainder(b)
  fn left(n: Int) -> Int { n % 2 }
                             ^
  module Percent: Show a sign of another language.
```

:::why
Words are used where other languages use signs that models and people confuse: `and`, `or` and `not` cannot be mistaken for the bit operators, and a function such as `remainder` can be looked up by name. One spelling for each operation also means that two programs never differ only in style.
:::

## See also

- [Notation](notation.md)
- [Keywords and operators](keywords.md)
- [Expressions](expressions.md)
- [Types](types.md)
- [Layout and naming conventions](../guide/style.md)
- [Messages from the checker](../tool/messages.md)
