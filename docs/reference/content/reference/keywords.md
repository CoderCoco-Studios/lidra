---
title: Keywords and operators
summary: Every reserved word, every word with a meaning in one position, and every operator and punctuation mark, with where each is specified.
---

This page is an index. Each row gives one word or sign, what it means, and the section
that specifies it. [Lexical structure](../reference/lexical-structure.md) says how words
and signs are read.

## Reserved words

These 44 words are reserved: none can be the name of anything you declare (`LANG-007`).

```text
x.lid:3:6: in is a Lidra word, so it cannot be a name
```

After a `.`, and before the `:` of a named argument, a reserved word is read as a name,
so a library can have a field or a parameter that is spelled like one.

| Word | Meaning | Specified in |
|---|---|---|
| `action` | Declares an action of an app, a view or a mock. | [Apps, actions and views](../reference/apps-and-views.md#actions) |
| `and` | True when both sides are true. The right side is evaluated only if the left is true. | [Expressions](../reference/expressions.md#logic) |
| `app` | Starts the line that names an app and its goal. | [Apps, actions and views](../reference/apps-and-views.md#the-app-line) |
| `as` | Renames an imported name, names the whole value in a pattern, or names an error of a library. | [Patterns](../reference/patterns.md#naming-the-whole-value) |
| `break` | Leaves the nearest loop. | [Statements](../reference/statements.md#break-and-continue) |
| `bug` | Stops with a message, for a state that the code says cannot happen. | [Expressions](../reference/expressions.md#bug) |
| `choice` | Declares a choice: a decision between ways that would all have worked. | [Intent declarations](../reference/intent.md#rules-and-choices) |
| `const` | Declares a name whose value never changes, in a file or in a block. | [Statements](../reference/statements.md#const-and-var) |
| `continue` | Goes on with the next turn of the nearest loop. | [Statements](../reference/statements.md#break-and-continue) |
| `else` | The other branch of an `if`, or the value to use for `None`. | [Expressions](../reference/expressions.md#else-for-a-missing-value) |
| `ends` | Says why a recursive function or a `while` loop comes to an end. | [Declarations](../reference/declarations.md#recursive-functions-and-the-ends-clause) |
| `error` | Declares an error, or under an import names an error of a library. | [Declarations](../reference/declarations.md#error-declarations) |
| `export` | Makes a declaration usable by other files. | [Source files](../reference/source-files.md#exports) |
| `fail` | Gives back an error from the function around it. | [Expressions](../reference/expressions.md#fail) |
| `fails` | Lists the errors a function can give back. In a test, claims that an expression fails. | [Declarations](../reference/declarations.md#the-fails-clause) |
| `false` | The `Bool` value that is not true. | [Expressions](../reference/expressions.md#literals) |
| `fn` | Declares a function, writes a function value, or writes a function type. | [Declarations](../reference/declarations.md#function-declarations) |
| `for` | Loops over a collection. Also joins a tests file, typings file or mock to what it is for, and starts `for any` in a test. | [Statements](../reference/statements.md#for) |
| `goal` | Declares a goal, or gives a function or type a goal of its own. | [Intent declarations](../reference/intent.md#goals) |
| `if` | Chooses between blocks by a condition, or guards a branch of a `match`. | [Expressions](../reference/expressions.md#if) |
| `import` | Makes names of another file or a library usable. `import view` declares a view drawn by JavaScript. | [Source files](../reference/source-files.md#imports) |
| `in` | Separates the name from the collection in a `for`, the name from its values in `for any`, and a module or app from the larger one it is in. | [Statements](../reference/statements.md#for) |
| `is` | Tests whether a value fits a pattern. | [Expressions](../reference/expressions.md#fitting-a-pattern-with-is) |
| `keeps` | Says which rules and choices a declaration keeps. | [Intent declarations](../reference/intent.md#keeping-a-reason) |
| `keyed` | Gives each child of a view made in a loop a key that stays with it. | [Apps, actions and views](../reference/apps-and-views.md#children-and-keys) |
| `match` | Chooses a branch by the pattern that a value fits. | [Expressions](../reference/expressions.md#match) |
| `module` | Starts the line that names a module and its goal. In an import, names one module of a package. | [Source files](../reference/source-files.md#the-module-line) |
| `not` | Turns `true` into `false` and `false` into `true`. | [Expressions](../reference/expressions.md#logic) |
| `or` | True when either side is true. The right side is evaluated only if the left is false. | [Expressions](../reference/expressions.md#logic) |
| `recursive` | Marks a function, action or view that calls itself. | [Declarations](../reference/declarations.md#recursive-functions-and-the-ends-clause) |
| `return` | Leaves the function with a value, or with nothing. | [Statements](../reference/statements.md#return) |
| `rule` | Declares a rule of a goal, a function or a type, or under an import says what a library must do. | [Intent declarations](../reference/intent.md#rules-and-choices) |
| `state` | Declares a value that an app, a view or a mock holds between actions. | [Apps, actions and views](../reference/apps-and-views.md#state) |
| `test` | Declares a test. `test fn` declares a function for tests, and `test real` under an import names a test of the real library. | [Test declarations](../reference/tests.md#test-declarations) |
| `to` | A range that includes its end, as a value or as a pattern. | [Expressions](../reference/expressions.md#ranges) |
| `together` | Runs each statement of a block as a task. Under an import, says that a library may be called by several tasks at once. | [Expressions](../reference/expressions.md#together) |
| `true` | The `Bool` value that is true. | [Expressions](../reference/expressions.md#literals) |
| `try` | Passes on the error of the expression after it, or gives its value. | [Expressions](../reference/expressions.md#try) |
| `type` | Declares a record, a choice type or a named type. | [Declarations](../reference/declarations.md#type-declarations) |
| `until` | A range that stops before its end, as a value or as a pattern. | [Expressions](../reference/expressions.md#ranges) |
| `var` | Declares a name in a block whose value can change. | [Statements](../reference/statements.md#const-and-var) |
| `view` | Declares a view. | [Apps, actions and views](../reference/apps-and-views.md#views) |
| `while` | Loops while a condition holds. | [Statements](../reference/statements.md#while) |
| `with` | Opens something for one block and closes it at the block's end. Also the second word of a `swap`. | [Expressions](../reference/expressions.md#with) |

Several reserved words are used in more than one place. The table gives the main one,
and these are the others.

| Word | Other places |
|---|---|
| `as` | [Imports](../reference/source-files.md#imports), [Lines under an import](../reference/source-files.md#lines-under-an-import) |
| `else` | [If](../reference/expressions.md#if) |
| `error`, `rule`, `test`, `together` | [Lines under an import](../reference/source-files.md#lines-under-an-import) |
| `fails` | [Function types](../reference/types.md#function-types), [Fails](../reference/tests.md#fails) |
| `fn` | [Function values](../reference/expressions.md#function-values), [Function types](../reference/types.md#function-types), [Test functions](../reference/tests.md#test-functions) |
| `for` | [The module line](../reference/source-files.md#the-module-line), [For any](../reference/tests.md#for-any), [Mocks](../reference/tests.md#mocks) |
| `goal`, `rule`, `choice` | [Reasons on a function or a type](../reference/intent.md#reasons-on-a-function-or-a-type) |
| `if` | [Match](../reference/expressions.md#match) |
| `import` | [Views drawn by JavaScript](../reference/apps-and-views.md#views-drawn-by-javascript) |
| `in` | [Modules in a larger one](../reference/intent.md#modules-in-a-larger-one), [For any](../reference/tests.md#for-any) |
| `to`, `until` | [Numbers and ranges](../reference/patterns.md#numbers-and-ranges) |
| `with` | [Steps and swaps](../reference/tests.md#steps-and-swaps) |

### Words that start a value

Ten of the reserved words start an expression that stands only at the start of a value
or inside parentheses: `try`, `fail`, `bug`, `if`, `match`, `with`, `together`, `return`,
`break` and `continue`. As the right side of an operator, each is refused.

```text
x.lid:3:27: try goes at the start of a value, or in parentheses
```

[Expressions](../reference/expressions.md#overview) gives the rule.

### The word native

`native` is a reserved word only in the files of Lidra's own standard library, where it
marks a function that the compiler supplies. In your files it is a name like any other,
and it has a meaning in one position: before `window` on the app line.

## Words with a meaning in one position

The words below are not reserved. Each means something at one position in the grammar
and is a name everywhere else, so `fn step(file: Text, on: Bool)` is a legal function.

| Word | Position and meaning | Specified in |
|---|---|---|
| `from` | In an import, before the source of the names. | [Source files](../reference/source-files.md#imports) |
| `file` | After `from`, before the text that names a packed file or a JavaScript file. | [Source files](../reference/source-files.md#importing-a-packed-file) |
| `tests` | Starts a tests file (`tests for`), and after `from` names another tests file. | [Test declarations](../reference/tests.md#tests-files) |
| `js` `python` `java` `rust` `go` `c` `lidra` | After `from`, the language of a library or package. | [Source files](../reference/source-files.md#importing-from-a-library-or-a-package) |
| `on` | On the app line, before the places where the app opens. | [Apps, actions and views](../reference/apps-and-views.md#the-app-line) |
| `page` `window` `terminal` `phone` `native` | After `on`, a place where the app opens. `native` stands only before `window`. | [Apps, actions and views](../reference/apps-and-views.md#the-app-line) |
| `access` `none` `everything` | Under an import, what the library may reach. | [Source files](../reference/source-files.md#lines-under-an-import) |
| `unsafe` | Under an import, says why a library runs inside the program's own memory. | [Source files](../reference/source-files.md#lines-under-an-import) |
| `real` | After `test` under an import, names a test that calls the real library. | [Source files](../reference/source-files.md#lines-under-an-import) |
| `device` | Under an import or an `import view`, names something of the device that the code needs. | [Apps, actions and views](../reference/apps-and-views.md#views-drawn-by-javascript) |
| `shared` | Before a parameter's name or an argument, lends a place that the function may change. | [Declarations](../reference/declarations.md#shared-parameters) |
| `include` | In a record, puts the fields of another record at that place. | [Declarations](../reference/declarations.md#including-a-record) |
| `exits` | Among a function's clauses, lists the exit codes it can end the program with. In a test, claims that an expression exits. | [Declarations](../reference/declarations.md#the-exits-clause) |
| `untested` | Among a function's clauses, says why no test runs the function. | [Declarations](../reference/declarations.md#the-untested-clause) |
| `value` | In a rule of a named type, the value that the rule judges. | [Declarations](../reference/declarations.md#named-types) |
| `after` | In a test, claims what the state holds after a list of actions. | [Test declarations](../reference/tests.md#after) |
| `typing` | In a test, claims what a terminal program shows for typed lines. | [Test declarations](../reference/tests.md#typing) |
| `asking` | In a test, claims what an app answers to a list of requests. | [Test declarations](../reference/tests.md#asking) |
| `doing` | In a test, claims what a screen shows after steps. | [Test declarations](../reference/tests.md#doing) |
| `shows` | Joins `typing`, `asking` or `doing` to what is expected. | [Test declarations](../reference/tests.md#typing) |
| `any` | After `for` in a test, starts a claim about made-up values. | [Test declarations](../reference/tests.md#for-any) |
| `skipped` | After `test`, with a reason, keeps a test from running. | [Test declarations](../reference/tests.md#skipped-tests) |
| `speed` | Declares a block of code to be timed. | [Test declarations](../reference/tests.md#speed-declarations) |
| `mock` | In a tests file, declares a stand-in for a service or a library. | [Test declarations](../reference/tests.md#mocks) |
| `at` `like` | In a mock, the address the mock answers at, and the recording it answers like. | [Test declarations](../reference/tests.md#mocks) |
| `step` | In a test of a tests file, names a part of the test. | [Test declarations](../reference/tests.md#steps-and-swaps) |
| `swap` | In a test of a tests file, puts a mock or a function in the place of the real thing. | [Test declarations](../reference/tests.md#steps-and-swaps) |

A typings file has more words of this kind, such as `typings`, `options`, `own` and
`out`. [Typings files](../interop/typings.md) lists them.

Three names are ordinary names that the language treats specially in one way:

| Name | What is special | Specified in |
|---|---|---|
| `_` | Stands where a name is required and no value is wanted. It cannot be read. | [Names and scopes](../reference/names-and-scopes.md) |
| `main` | The function that `lidra run` starts. | [The main function](../reference/declarations.md#the-main-function) |
| `Some`, `None` | The two cases of `Option`, which `else` and patterns know. | [Else for a missing value](../reference/expressions.md#else-for-a-missing-value) |

## Operators and punctuation

Lidra has 30 signs. Where two could be read, the longer is taken.

| Sign | Meaning | Specified in |
|---|---|---|
| `+` | Adds two numbers. Between the bounds of a type parameter, means "and". | [Expressions](../reference/expressions.md#arithmetic) |
| `-` | Subtracts, or before one value gives its negative. | [Expressions](../reference/expressions.md#arithmetic) |
| `*` | Multiplies. | [Expressions](../reference/expressions.md#arithmetic) |
| `/` | Divides. The result is a `Decimal` unless a side is a `Float`. | [Expressions](../reference/expressions.md#arithmetic) |
| `=` | Gives a name, a state, a field or a place its value. Also stands before a default value and before the cases of a choice type. | [Statements](../reference/statements.md#assignment) |
| `+=` `-=` `*=` `/=` | Changes a place by the value on the right. | [Statements](../reference/statements.md#assignment) |
| `==` `!=` | Whether two values are equal, or are not. | [Expressions](../reference/expressions.md#comparison) |
| `<` `<=` `>` `>=` | Compares two values of an ordered type. `<` and `>` also enclose type arguments and type parameters. | [Expressions](../reference/expressions.md#comparison) |
| `->` | Before the result type of a function. | [Declarations](../reference/declarations.md#the-result) |
| `=>` | In a `match`, between a pattern and what its branch does. | [Expressions](../reference/expressions.md#match) |
| `..` | In a list pattern, before the name that takes the rest of the list. | [Patterns](../reference/patterns.md#lists) |
| `(` `)` | Group an expression or a pattern, and enclose parameters, arguments and the fields of a case. | [Expressions](../reference/expressions.md#parentheses) |
| `[` `]` | Enclose a list, a map or a list pattern, and after a value look up a position or a key. | [Expressions](../reference/expressions.md#lists-and-maps) |
| `{` `}` | Enclose a block, the body of a record, view, match or mock, and inside a text an expression whose value is put there. | [Statements](../reference/statements.md#blocks-and-lines) |
| `,` | Separates the items of a list of parameters, arguments, names, types, errors or patterns. | [Expressions](../reference/expressions.md#calls) |
| `:` | Between a name and its type, a parameter's name and its argument, a key and its value, a rule's name and its test, and a named type and what it is made of. | [Expressions](../reference/expressions.md#calls) |
| `.` | Before a field, a property, a function of a value, a case of a type or a rule of a module. | [Expressions](../reference/expressions.md#fields-and-properties) |
| `\|` | Between the cases of a choice type, and between alternatives in a pattern. | [Patterns](../reference/patterns.md#alternatives) |
| `"` | Starts and ends a short text. | [Lexical structure](../reference/lexical-structure.md#short-texts) |
| `"""` | Starts and ends a long text. | [Lexical structure](../reference/lexical-structure.md#long-texts) |

The operators that are words (`and`, `or`, `not`, `is`, `to`, `until`, `else`) are in
the table of reserved words. [Operator precedence](../reference/expressions.md#operator-precedence)
gives the order in which operators group.

A line break is also a mark: it ends a statement and a declaration. Lidra has no `;`.
[Lines](../reference/lexical-structure.md#lines) says where a line break is not an end.

## Signs that Lidra does not have

Each of these is refused wherever it stands outside a text. The message is the whole
rule.

| Sign | Message |
|---|---|
| `&&` | `Lidra writes && as and` |
| `\|\|` | `Lidra writes \|\| as or` |
| `!` | `Lidra writes ! as not` |
| `? :` | `Lidra writes a ? b : c as if a { b } else { c }` |
| `??` | `Lidra writes a ?? b as a else b` |
| `++` | `Lidra writes n++ as n += 1` |
| `--` | `Lidra writes n-- as n -= 1` |
| `%` | `Lidra writes a % b as a.remainder(b)` |
| `**` | `Lidra writes a ** b as a.power(b)` |
| `<<` | `Lidra writes a << b as a.shift_left(b)` |
| `>>` | `Lidra writes a >> b as a.shift_right(b)` |
| `&` | `Lidra writes a & b as a.bit_and(b)` |
| `^` | `Lidra writes a ^ b as a.bit_xor(b)` |
| `~` | `Lidra writes ~a as a.bit_not()` |
| `;` | `Lidra does not use ;` |
| `'` | `Lidra does not use '` |
| `@` | `Lidra does not use @` |
| `$` | `Lidra does not use $` |
| `\\` | `Lidra does not use \\` |
| `//` `#` | `Lidra has no comments. Put the reason in a goal, rule or choice, where it is checked` |

A backquote is refused with the same words as `@`. Every function named in these
messages is in [Numbers](../library/numbers.md).

## See also

- [Lexical structure](../reference/lexical-structure.md)
- [Expressions](../reference/expressions.md)
- [Summary of the grammar](../reference/grammar.md)
- [Glossary](../reference/glossary.md)
- [Operators](../guide/operators.md)
