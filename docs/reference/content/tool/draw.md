---
title: lidra draw
summary: Reference for lidra draw, which prints the first screen of an app as rows of characters, at a size you choose.
---

## Synopsis

```console
$ lidra draw <file>.lid [--columns <n>] [--rows <n>]
```

## Description

`lidra draw` checks the program and prints the app's first screen: what its view shows for the starting state, drawn as the terminal would draw it in a window of the size given. It prints the rows and ends. Nothing opens, nothing waits for a key, and no action runs.

The command is for seeing a screen without a screen. An agent has no browser to look at, a review has no window, and documentation needs a picture that is plain text. The screens in this documentation are made with it.

The output is plain characters without colors. Each row is as wide as the screen's content needs, so rows are not padded to the full width.

`lidra draw` works for every app with a `system.Screen`, whether or not the app lists `terminal` among its places. What it prints is the terminal's drawing, which can differ from the page: the terminal drops looks it cannot show, as [Terminal views](../screens/terminal-views.md) describes.

Unlike most commands, `lidra draw` runs no tests. A program with a failing test is drawn all the same. A program with a problem that the checker finds is not.

In a test, `view.drawn(columns:, rows:)` and a mock screen give the same rows as a value. See [Testing a screen](../screens/testing.md).

## Arguments

| Argument | Meaning |
| --- | --- |
| `<file>.lid` | The file that holds `main`, or a file that imports it. Required, and it comes straight after `draw`. Its `main` must take a `system.Screen` |

## Options

| Option | Value | Default | Effect |
| --- | --- | --- | --- |
| `--columns` | A number from 1 to 1000 | 80 | How many characters wide the screen is |
| `--rows` | A number from 1 to 1000 | 24 | How many rows high the screen is |

The output always has that many rows: a short screen ends in empty rows. A screen that is taller than `--rows` is cut off, and a bar at the right edge shows how much of it is in view, as in the terminal.

A value outside the range, a missing value or any other option prints the list of commands and ends with exit status 2.

## Files it reads and writes

| File | Read | Written |
| --- | --- | --- |
| The program's files, tests files, typings files and the project file | Yes | Never |
| A folder in the system's temporary folder | Yes | The program that draws. Removed when the command ends |

`lidra draw` does not write to `.lidra`.

## Exit status

| Status | Meaning |
| --- | --- |
| 0 | The screen was printed |
| 1 | A problem in the program, or no `main` |
| 2 | The program has no `system.Screen`, an option is wrong, or the tool could not build the program |

## Examples

The examples use `counter.lid` from [Screens overview](../screens/overview.md#a-whole-app).

### A small screen

```console
$ lidra draw counter.lid --columns 40 --rows 7
  Counter


    Count: 0

    [ Less ] [ More ]

```

### Too few rows

With five rows the buttons do not fit. The bar at the right shows that the screen goes on below:

```console
$ lidra draw counter.lid --rows 5
  Counter                                                                      ┃
                                                                               ┃
                                                                               ┃
    Count: 0                                                                   │
                                                                               │
```

### A program without a screen

```console
$ lidra draw greet.lid
This program has no Screen, so there is nothing to draw.
```

## See also

- [Terminal views](../screens/terminal-views.md)
- [Testing a screen](../screens/testing.md)
- [Screens overview](../screens/overview.md)
- [lidra run](run.md)
