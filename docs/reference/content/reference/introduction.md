---
title: About the language reference
summary: What the Lidra language reference covers, how it is organized, and how to read its rules, grammar and examples.
---

This is the reference for the Lidra programming language, version 0.2.0. It says exactly what a Lidra program may contain, what the checker requires of it, and what it does when it runs. It is written for people who implement tools for Lidra, for AI agents that write Lidra, and for programmers who want the precise rule and not the introduction.

The reference is not a tutorial. To learn the language, start with [A tour of Lidra](../start/tour.md) and the language guide, beginning at [Intent: goals, rules and choices](../guide/intent.md). Each reference page links to the guide page that teaches the same subject.

## What the reference describes

A Lidra program is a set of source files that the `lidra` tool reads, checks and compiles. The reference describes the language those files are written in:

- how a file is split into tokens, and which files make up a program
- intent declarations: the goals, rules and choices that say why code exists
- names, scopes and types
- every declaration, expression, statement and pattern
- tests, which are part of the language and not of a library
- how a program is evaluated: order, errors, bugs and tasks

The reference does not describe the standard library, the screens library, the tool's commands or how libraries of other languages are used. Those have their own sections: see the [Standard library overview](../library/index.md), [Screens overview](../screens/overview.md), [The lidra command](../tool/overview.md) and [Using libraries from other languages](../interop/overview.md).

## Pages

The pages are ordered so that each one uses only terms defined before it.

| Page | Covers |
| --- | --- |
| [Notation](notation.md) | The grammar notation, the words of the rules, the form of a checker message |
| [Lexical structure](lexical-structure.md) | Characters, lines, names, keywords, numbers, texts, signs |
| [Source files](source-files.md) | The kinds of file, the `module` or `app` line, imports and exports |
| [Intent declarations](intent.md) | `goal`, `rule`, `choice`, `keeps`, and where each may stand |
| [Names and scopes](names-and-scopes.md) | What a name can mean, where it is visible, which names are taken |
| [Types](types.md) | The types of the language and how two types agree |
| [Declarations](declarations.md) | `fn`, `type`, `error` and `const` |
| [Apps, actions and views](apps-and-views.md) | `app`, `state`, `action`, `view` |
| [Expressions](expressions.md) | Values, calls, operators, `if`, `match`, `with`, `together` |
| [Statements](statements.md) | `const`, `var`, assignment, `for`, `while` |
| [Patterns](patterns.md) | What stands before `=>` and after `is` |
| [Test declarations](tests.md) | `test`, `speed`, tests files, `mock` |
| [Evaluation, errors and bugs](evaluation.md) | Order of evaluation, `fails`, `bug`, limits |
| [Tasks and shared values](concurrency.md) | `together`, `Queue`, `Locked` |
| [Summary of the grammar](grammar.md) | Every production on one page |
| [Keywords and operators](keywords.md) | Every reserved word and sign, with a link to its rule |
| [Glossary](glossary.md) | Lidra's own vocabulary |

## The implementation is the measure

Lidra has one implementation: the `lidra` tool. Every grammar production in this reference is derived from that tool's reader, and every static rule from its checker. Every example has been run through `lidra check`, and every message shown was printed by the tool for the program shown beside it.

Lidra's design is kept as numbered requirements beside the source of the tool. Where a rule in this reference states one of them, the paragraph ends with its identifier in parentheses, such as (`LANG-006`). The identifier lets an agent find the requirement, its tests and the code that implements it.

## What the language holds to

Four decisions shape most rules in this reference. Knowing them makes the rest predictable.

1. **The reason is part of the code.** A file begins with a goal. A rule is a promise that a test must prove. A choice records what was picked and what lost. Code names the rules it keeps. The checker reads all of it. See [Intent declarations](intent.md).
2. **There is one way to write a thing.** The language has no comments, no second spelling of an operator and no optional punctuation, and `lidra check` writes every file in one layout. A reader, human or model, never has to learn a project's dialect.
3. **Nothing is hidden in a call.** A function lists the errors it can give back after `fails`. A function that may change an argument says `shared`, and so does the call. A program reaches files, the network or the clock only through values that `main` is handed.
4. **A name means one thing.** A name cannot be declared again where it is already visible, a name that is never used is refused, and two functions never share a name.

:::why
Lidra is written and read mainly by AI agents. A model that opens one file has no memory of the conversation that produced it, so everything it needs to change the file correctly has to be in the file and has to be checked. That is the purpose of the rules above.
:::

## Words used in the rules

| Word | Meaning |
| --- | --- |
| The checker refuses | `lidra check` reports a problem and the program is not run or built |
| The checker warns | `lidra check` prints a line that starts with `warning:` and carries on |
| Fails | A call gives back one of the errors that its function lists after `fails`. See [Evaluation, errors and bugs](evaluation.md) |
| A bug | The program reached a state its author said could not happen, or broke a limit of the language. The program, or in an app the running action, stops |
| While building | Worked out by the tool before the program starts, and never again |
| Data | A value made only of numbers, texts, booleans, bytes and records, choices and collections of data. See [Types](types.md#data-equal-and-ordered) |

## See also

- [Notation](notation.md)
- [Summary of the grammar](grammar.md)
- [Glossary](glossary.md)
- [A tour of Lidra](../start/tour.md)
- [Messages from the checker](../tool/messages.md)
