---
title: Glossary
summary: Every term of Lidra's vocabulary in one or two sentences, with a link to the page that specifies it.
---

The documentation uses each of these words in one sense only. Words that are also
keywords are in code type where the keyword itself is meant, and
[Keywords and operators](../reference/keywords.md) lists every keyword.

## Terms

| Term | Meaning | Specified in |
|---|---|---|
| Access | A value that lets code reach something outside the program: `system.Terminal`, `system.Files`, `system.Network`, `system.Clock`, `system.Random` and the like. A function reaches the outside only through an access value that it was given as an argument. | [Access: what a program can reach](../guide/access.md) |
| Action | A declaration that changes the state of an app, a view or a mock. Calling an action in a view gives an `Action` value that runs when the reader acts. When an action fails, every change it made is undone. | [Apps, actions and views](../reference/apps-and-views.md#actions) |
| App | A program file that starts with an `app` line and holds state. Only its actions change the state. | [Apps, actions and views](../reference/apps-and-views.md#the-app-line) |
| Argument | A value given in a call. Arguments are written in the declared order. Where a call must be given two or more, each carries its parameter's name unless the value is a name spelled like the parameter. | [Expressions](../reference/expressions.md#calls) |
| Block | Statements between `{` and `}`. The value of a block is the value of its last statement. | [Statements](../reference/statements.md#blocks-and-lines) |
| Branch | One pattern of a `match` with what is done when the value fits it. | [Expressions](../reference/expressions.md#match) |
| Bug | A state that the code says cannot happen, written `bug "..."`, or met by the program itself, such as a whole number too big for its type. A bug is not handled: it ends the program or undoes the action, and names the line and its goal. | [Evaluation, errors and bugs](../reference/evaluation.md#bugs) |
| Case | One of the alternatives of a choice type, with or without fields. | [Declarations](../reference/declarations.md#choice-types) |
| Checker | The part of the `lidra` tool that reads a file and refuses it if any static rule is broken. A file that is refused does not run. | [lidra check](../tool/check.md) |
| Choice | A decision between ways that would all have worked, declared with `choice` under a module line, a function, a type or a value. It records what was chosen and why. | [Intent declarations](../reference/intent.md#rules-and-choices) |
| Choice type | A type whose value is one of several named cases. | [Declarations](../reference/declarations.md#choice-types) |
| Claim | What a test says is true: a condition, a failure, or what is seen after actions, typed lines, requests or steps. | [Test declarations](../reference/tests.md#test-declarations) |
| Clause | A line of a function's header after its result: `fails`, a reason, `keeps`, `ends` or `untested`. | [Declarations](../reference/declarations.md#clauses) |
| Const | A name whose value never changes. A `const` of a file is worked out once, before anything runs. | [Statements](../reference/statements.md#const-and-var) |
| Data | The bound kept by every type whose values are only data: basic types, and records, cases and collections of such types. Functions and access values are not data. | [Types](../reference/types.md#data-equal-and-ordered) |
| Declaration | A line or group of lines that gives a name to a function, type, error, constant, action, view or test. | [Declarations](../reference/declarations.md) |
| Element | A value that a view shows: a text, a button, a row and so on. | [Elements](../screens/elements.md) |
| Error | A declared way for a function to fail. A function lists the errors it can give back after `fails`, and every caller handles or passes on each one. | [Declarations](../reference/declarations.md#error-declarations) |
| Export | A declaration marked `export`, which other files can import. Everything else is private to its file. | [Source files](../reference/source-files.md#exports) |
| Expression | A piece of code that is evaluated. Most give a value, and some give nothing. | [Expressions](../reference/expressions.md) |
| Fail | To give back an error. `fail` does it directly, and a call fails when the function called gives back an error. | [Expressions](../reference/expressions.md#fail) |
| Field | A named part of a record, a case or an error. | [Declarations](../reference/declarations.md#records) |
| Function | A declaration with parameters, a result and a block. A function changes nothing outside itself except through a `shared` parameter or an access value. | [Declarations](../reference/declarations.md#function-declarations) |
| Function value | A function written as an expression, `fn(x) { ... }`. It reads the names around it and does not change them. | [Expressions](../reference/expressions.md#function-values) |
| Give back | What a function does with an error: the function ends, and its caller receives the error in place of a value. | [Evaluation, errors and bugs](../reference/evaluation.md#how-an-error-is-given-back) |
| Goal | The reason a file, or a part of a program, exists. Every file starts with one, on its `module` or `app` line, and every message from the tool names the goal of the line it is about. | [Intent declarations](../reference/intent.md#goals) |
| Helper | A separate process in which a library of another language runs, so that its crash is an error in the program and not the program's end. | [Where a library runs](../interop/where-libraries-run.md) |
| Insert | An expression in braces inside a text, whose value is put at that place. | [Lexical structure](../reference/lexical-structure.md#inserts) |
| Intent | The goals, rules and choices of a program, together with the links from code to them. Intent is part of the code and is checked. | [Intent: goals, rules and choices](../guide/intent.md) |
| Keep | A declaration keeps a rule or choice when its `keeps` clause names it. Every rule and choice is kept by something. | [Intent declarations](../reference/intent.md#keeping-a-reason) |
| Key | The value after `keyed` that tells the children of a view made in a loop apart, so that each keeps its own state. | [Apps, actions and views](../reference/apps-and-views.md#children-and-keys) |
| Layout | The one way a Lidra file is spaced, indented and broken into lines. `lidra check` rewrites a file in it. | [Layout and naming conventions](../guide/style.md) |
| Library | Code of another language that a program imports: JavaScript, Python, Java, Rust, Go or C. | [Using libraries from other languages](../interop/overview.md) |
| Locked | A value that several tasks may change, one change at a time. Each one states why its data must be shared. | [Tasks and shared values](../reference/concurrency.md#locked-values) |
| Message | What the tool prints about a line: its place, what is wrong, often a form to try, and the goal of the line. | [Messages from the checker](../tool/messages.md) |
| Mock | A stand-in, declared in a tests file, for a service at an address or for a library. | [Test declarations](../reference/tests.md#mocks) |
| Module | A program file that starts with a `module` line. It holds declarations and no state. | [Source files](../reference/source-files.md#the-module-line) |
| Name | A word that stands for a declared thing. In one scope a name means one thing. | [Names and scopes](../reference/names-and-scopes.md) |
| Named argument | An argument written with its parameter's name, `count: 2`. | [Expressions](../reference/expressions.md#calls) |
| Named type | A type that is another type under a name of its own, which may add rules, such as `type Percent: Int`. | [Declarations](../reference/declarations.md#named-types) |
| Option | The type of a value that may be missing: `Some(value)` or `None`. | [Bool, Option and comparison](../library/bool-and-option.md) |
| Package | Code from a registry, or a Lidra project, that a program depends on. The project file lists each one with its version. | [Packages](../packages/overview.md) |
| Parameter | A name and type in a function's header that stands for an argument. | [Declarations](../reference/declarations.md#parameters) |
| Pass on | What `try` does with an error: the function around it gives the same error back to its own caller. | [Expressions](../reference/expressions.md#try) |
| Pattern | A shape that a value fits or does not fit, used in `match` and after `is`. It can give names to parts of the value. | [Patterns](../reference/patterns.md) |
| Place | Where an app opens: `page`, `window`, `native window`, `terminal` or `phone`, written after `on`. | [Where a program runs](../platforms/overview.md) |
| Pool | A collection whose items are reached by `Ref` values, for data in which things point at each other. | [Pools and references](../guide/pointers.md) |
| Program | A program file with everything it imports. A module is run through its `main` function, and an app through its views or actions. | [Source files](../reference/source-files.md#programs) |
| Program file | A `.lid` file that starts with goals and a `module` or `app` line. | [Source files](../reference/source-files.md#program-files) |
| Project file | The file that lists the packages a program depends on. | [The project file](../packages/project-file.md) |
| Prove | A test proves a rule when it names the rule, `test adds_up: ...`. Every rule is proved by a test. | [Intent declarations](../reference/intent.md#a-rule-needs-a-test) |
| Queue | A line of items that tasks put into and take from, in order, with a limit on how many wait. | [Tasks and shared values](../reference/concurrency.md#queues) |
| Range | The whole numbers from a start to an end: `1 to 3` includes 3, and `1 until 3` does not. | [Expressions](../reference/expressions.md#ranges) |
| Reason | A rule or a choice: a named sentence of intent that code keeps. | [Intent declarations](../reference/intent.md#rules-and-choices) |
| Record | A type with named fields. | [Declarations](../reference/declarations.md#records) |
| Recording | The saved answers of a real service, which a mock can be held to. | [Recordings and saved results](../testing/recordings.md) |
| Recursive | Said of a function, action or view that calls itself. It is marked `recursive`, and a function says with `ends` why it stops. | [Declarations](../reference/declarations.md#recursive-functions-and-the-ends-clause) |
| Result | The type after `->` in a function's header: what a call gives when it does not fail. | [Declarations](../reference/declarations.md#the-result) |
| Rule | Something that must always hold, declared with `rule`. A rule under a module line or a function is a sentence that a test proves. A rule in a type is a condition that the program checks when a value is made. | [Intent declarations](../reference/intent.md#rules-and-choices) |
| Scope | The part of a file in which a name can be used. | [Names and scopes](../reference/names-and-scopes.md#scopes) |
| Shared parameter | A parameter marked `shared`, through which a function changes a place that belongs to its caller. The caller writes `shared` too. | [Declarations](../reference/declarations.md#shared-parameters) |
| Stand-in | A value made for tests that takes the place of an access value, such as `system.Files.mock(...)` or `system.Clock.mock()`. | [Stand-ins for files, clock and network](../testing/stand-ins.md) |
| State | A value that an app, a view or a mock holds between actions. Only actions change it. | [Apps, actions and views](../reference/apps-and-views.md#state) |
| Statement | One line of a block: a `const` or `var`, an assignment, a loop, or an expression. | [Statements](../reference/statements.md) |
| Static rule | A rule that the checker enforces before the program runs. | [Notation](../reference/notation.md#static-rules-and-run-time-behavior) |
| Step | A named part of a long test. | [Test declarations](../reference/tests.md#steps-and-swaps) |
| Swap | A line of a long test that puts a function, or a mock of a library, in the place of the real one for the rest of the test. | [Test declarations](../reference/tests.md#steps-and-swaps) |
| Task | One statement of a `together` block, or one call made by `map_together` and its kin, running beside the others. A task ends before its block does. | [Tasks and shared values](../reference/concurrency.md#tasks) |
| Test | A declaration that claims something about the code and is run by `lidra test`. A short test stands beside the code, and a long one in a tests file. | [Test declarations](../reference/tests.md) |
| Tests file | The file `name.tests.lid` beside `name.lid`, which holds long tests, mocks and test functions. | [Test declarations](../reference/tests.md#tests-files) |
| Text | A value of type `Text`: a run of Unicode characters, written between double quotes. | [Text](../library/text.md) |
| Token | The smallest piece the reader takes from a file: a name, a keyword, a number, a text, a sign or a line break. | [Lexical structure](../reference/lexical-structure.md#tokens) |
| Tool | The `lidra` command, which checks, tests, runs and builds programs. | [The lidra command](../tool/overview.md) |
| Type | What a value can be and what can be done with it. Every expression has one type, found before the program runs. | [Types](../reference/types.md) |
| Type parameter | A name in angle brackets that stands for a type chosen at each use, with the bounds it must keep. | [Types](../reference/types.md#type-parameters) |
| Typings file | A file that gives the functions of a library of another language in Lidra's types. The tool writes it. | [Typings files](../interop/typings.md) |
| Unsafe | Said of a library that runs inside the program's own memory, not in a helper. The import says why. | [Access, crashes and unsafe](../interop/access-and-safety.md) |
| Untested | A clause that says why no test runs a function. | [Declarations](../reference/declarations.md#the-untested-clause) |
| Value | What an expression gives. A value given to a name or a function is that holder's own: a later change elsewhere does not affect it. | [Evaluation, errors and bugs](../reference/evaluation.md#values-and-copies) |
| Var | A name in a block whose value can change. | [Statements](../reference/statements.md#const-and-var) |
| View | A declaration that gives what a screen shows for the current state. | [Apps, actions and views](../reference/apps-and-views.md#views) |

## Words the documentation avoids

Lidra's own words differ from those of other languages in a few places. The left column
is what you may know, and the right is the word used here.

| Elsewhere | In Lidra |
|---|---|
| Exception, throw, raise | An error is given back with `fail`. |
| Catch, rethrow | A caller handles an error in a `match`, or passes it on with `try`. |
| Panic, assertion failure, crash | A bug. |
| Null, nil, undefined | `None`, a case of `Option`. |
| Enum, union, sum type | A choice type. |
| Struct, class, object | A record. Lidra has no classes. |
| Variable | A `const` or a `var`. |
| Lambda, closure | A function value. |
| Thread, goroutine, promise, future | A task. |
| Mutex | A `Locked`. |
| Channel | A `Queue`. |
| Comment | Lidra has none. A reason goes in a goal, a rule or a choice. |
| Capability, permission | Access. |
| Formatter | The layout, which `lidra check` applies. |

## See also

- [Keywords and operators](../reference/keywords.md)
- [Summary of the grammar](../reference/grammar.md)
- [About the language reference](../reference/introduction.md)
- [Coming from another language](../start/coming-from.md)
