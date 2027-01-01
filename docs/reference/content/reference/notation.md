---
title: Notation
summary: The grammar notation, token names and conventions used on every page of the Lidra language reference.
---

Every reference page describes a construct in the same order: its grammar, the static rules that the checker enforces, what happens when the program runs, and examples. This page defines the notation those descriptions use.

## Grammar

The syntax is given in a variant of extended Backus-Naur form. A grammar block holds productions:

```grammar
FunctionDecl = [ "recursive" ] "fn" lower_name [ Generics ] "(" [ Params ] ")" [ Result ] Clauses Block .
Params       = Param { "," Param } [ "," ] .
```

| Notation | Meaning |
| --- | --- |
| `Name = ... .` | Defines the production `Name`. Every production ends with a period |
| `"fn"` | Literal text: write exactly these characters |
| `A B` | `A` followed by `B` |
| `A \| B` | `A` or `B` |
| `[ A ]` | `A` or nothing |
| `{ A }` | `A` zero or more times |
| `( A B )` | Grouping |
| `CamelCase` | A production, defined on one of the reference pages |
| `lower_case` | A token, defined in [Lexical structure](lexical-structure.md) |

[Summary of the grammar](grammar.md) lists every production with the page that defines it.

### Tokens

The grammar uses these tokens.

| Token | Is |
| --- | --- |
| `name` | A name that is not a keyword: `total`, `Order` |
| `upper_name` | A `name` that starts with a capital: `Order` |
| `lower_name` | A `name` that starts with a small letter: `total` |
| `word` | A name or a keyword. Used in the few places where the reader accepts either |
| `number` | A number literal: `42`, `0.25`, `0xFF` |
| `text` | A text literal: `"Hello, {name}"` or a text between `"""` marks |
| `plain_text` | A `text` with no value in braces. Used where the words are read while building |
| `newline` | A line break. Written in a production only where the grammar depends on it |

Whether a name starts with a capital is a static rule, not a lexical one: the reader produces one kind of name token and the checker then requires the right case for what the name declares. The grammar writes `upper_name` and `lower_name` so that a production shows which is required. [Names and scopes](names-and-scopes.md#the-case-of-a-name) has the rule.

### Line breaks

Lidra has no statement terminator. A line break ends a declaration, a statement and each line of a declaration's head, so the position of line breaks is part of the syntax. To keep productions readable, the grammar writes `newline` only where a construct continues over several lines in a fixed way. Every other rule is given once, in [Lines](lexical-structure.md#lines).

Indentation is significant in one place only: a line under an import starts with a space or a tab, which is what tells it from a declaration. See [Lines under an import](source-files.md#lines-under-an-import). Everywhere else, where this reference says that a line stands "under" another, it means on a following line, and the standard layout indents such lines by two spaces.

## Static rules and run-time behavior

Under each grammar block, **static rules** are what `lidra check` requires before a program may run. A program that breaks one is refused: the tool prints a message for each problem and exits with a nonzero status.

**Run-time behavior** is what the compiled program does. Lidra has two ways for a computation to end without its value, and the reference never uses one word for the other:

- An **error** is a value that a function gives back in place of its result. It is declared with `error`, listed after `fails`, and handled with `try` or `match`.
- A **bug** is a state that should be impossible: a `bug` expression that was reached, an index used as if it must exist, a whole number too large for its type. A bug stops the program, or in an app the action that was running.

## Examples

A block tagged `lidra` is a whole file, or a fragment of a file, that passed `lidra check`. A fragment is shown without the `module` line that its file starts with.

A block tagged `console` shows a command after `$ ` and what the tool printed:

```console
$ lidra check word_name.lid
word_name.lid:3:11: in is a Lidra word, so it cannot be a name
  fn double(in: Int) -> Int { in * 2 }
            ^
  module WordName: Show that a keyword is not a name.
```

## The form of a message

The example above shows every part that a checker message can have.

```text
file:line:column: what is wrong
  the line of the file
  a caret under the place
  try: a correction, where the checker knows one
  rule name: the words of each rule or choice that the code keeps
  goal name: the goal of the function or type
  module Name: the goal of the file
```

The lines after the caret are the intent of the code that holds the problem: the goal written on the function or type if it has one, the rules and choices it keeps, and the goal of the file. A message about a call to an imported function shows that function's reasons. An agent that reads the message therefore also reads what the code is for (`STR-023`, `STR-087`).

The reader stops at the first thing it cannot read, so a file with a syntax problem produces one message. The checker reports every static problem it finds in files that could be read. [Messages from the checker](../tool/messages.md) lists the messages.

## Requirement identifiers

An identifier in parentheses at the end of a paragraph, such as (`LANG-006`), names the requirement in Lidra's design that the paragraph states. The letters name the part of the design (`LANG` language, `STR` structure, `DATA` data, `TYPE` types, `REUSE` reusing types, `EXPR` expressions, `FLOW` control flow, `ERR` errors, `PTR` pointers, `IMP` imports), and the number is the requirement in that part. [Contributing and the design tree](../project/contributing.md) explains where they live.

## See also

- [Lexical structure](lexical-structure.md)
- [Summary of the grammar](grammar.md)
- [Messages from the checker](../tool/messages.md)
- [About the language reference](introduction.md)
