---
title: Release notes
summary: What Lidra 0.1.0 and 0.2.0 hold, how version numbers are chosen, how a release is made and tried, and how to download or upgrade.
---

This page lists what each release of Lidra holds, and then says how a release is made and how you get one. The releases are on GitHub, at `https://github.com/CoderCoco-Studios/lidra/releases`.

## Lidra 0.2.0

A release of repairs for apps drawn with the system's own controls (`native window`) on Windows. Nothing in it breaks a program written for 0.1.0.

| Kind | Change | Commit |
|---|---|---|
| Bug fix | An app in a native window needs no Clang on Windows (#4) | `3296ad9` |
| Bug fix | Native windows on Windows survive a quick choice and have the system's background (#5) | `4aef6f7` |

What the two changes hold, from their commits:

- **No Clang for a native window.** The list by which Windows finds Microsoft's controls was made with a tool that comes with Clang. Lidra writes it itself.
- **A program asked for a place it does not list** says what to write in its `app` line.
- **Keys of one letter stand in columns** in a native window: a button there is at least as wide as on the page.
- **Choosing quickly from a list no longer ends an app** on Windows.
- **A native window on Windows has the background of the system's apps.** It was pure black in dark mode, where other apps are dark grey.
- **Keys reach a native window on Windows while nothing has the focus.**
- **Enter in a field on Windows comes after the letters before it**, so a program no longer gets Enter without the last letters of a password.
- **The text of a release lists every change**, whatever its title.

The version commit is `chore(release): v0.2.0` (`a6bff6d`, 2026-12-29). The second change came into `main` right after it.

What 0.2.0 does and does not do is on the page [What works today](stability.md).

## Lidra 0.1.0

The first release, published on 2026-12-29 for Linux and Windows on x64.

| Kind | Change | Commit |
|---|---|---|
| Feature | Lidra 0.1: the language, its standard library, the `lidra` tool and the agent kit | `8b56f93` |
| Feature | The installer tells Linux shells where `lidra` is (#1), so that a new terminal finds it | `cdcf723` |
| Feature | A release starts with a button and says what is new (#3) | `1a726d8` |
| Documentation | Credit Linked-Intent Development as Lidra's inspiration (#2) | `5ed9a47` |

What the first version can do, in the words of its README:

- Programs for the command line, and apps with a screen: in the browser, in a terminal, in a window of their own, and on Android phones.
- Libraries of JavaScript, Python, Java, Rust, Go and C, called from Lidra.
- Native programs, web pages and WebAssembly files to hand to somebody.
- Tests that belong to the rules they prove, with mocks and coverage.

## Version numbers

A version has three numbers, such as 0.2.0. The next one is worked out from the commits since the last release, which follow Conventional Commits (`feat:`, `fix:`, `docs:` and so on).

| Commits since the last release | Version |
|---|---|
| Only fixes and the like | 0.1.0 to 0.1.1 |
| A new feature, or a change that breaks programs | 0.1.0 to 0.2.0 |
| Any, where the owner picks `major` | 0.1.0 to 1.0.0 |

Before version 1.0, a change that breaks programs raises the middle number and not the first. The owner can also pick which number to raise, in place of leaving it to the commits. The first release has the version that the tool had already.

`lidra version` prints the version of the tool you have:

```console
$ lidra version
lidra 0.2.0
```

## What a release holds

A release is a set of files on GitHub. The install scripts are among them, so no other address is needed.

| File | What it holds |
|---|---|
| `lidra-linux-x64.tar.gz`, `lidra-linux-arm64.tar.gz` | The tool for Linux on each chip, with `LICENSE`, `LICENSE-EXCEPTION.md` and `NOTICES.md` |
| `lidra-windows-x64.zip` | The tool for Windows, `lidra.exe`, with the same three files |
| `newest.txt` | The version, and a fingerprint (SHA-256) for each of the files above |
| `install.sh`, `install.ps1` | The scripts behind the install lines |

The tool for Linux is static, so that it starts on every distribution of its chip, whatever C library is there: a release is refused if the tool asks for any library of the system. Release 0.1.0 came before this. It has the x64 download only, and that tool needs glibc 2.34 or newer.

The text of a release starts with a summary of what is new for people who write Lidra. Under it, folded away, is every change: the changelog, made from the commits by `git-cliff` with the repository's `cliff.toml`. The changes stand in groups, in this order: Features, Bug Fixes, Refactoring, Performance, Documentation, Tests, Build System, Continuous Integration, Style, Chores, Other. Each line has the change's title and the first seven characters of its commit, and a change that breaks programs is marked `[**breaking**]`. If a change breaks programs, the summary says first which and what to do.

## How a release is made

The owner starts a release by hand on GitHub, from `main`. Nothing is released by a push.

```text
Run workflow
    |
    v
Version and changelog, from the commits
    |                         |
    v                         v
Summary, written by Claude    Build on Linux and Windows, pack the files,
    |                         then try the install line on machines without Clang
    |                         |
    +------------+------------+
                 v
        The version goes into main as a commit
                 |
                 v
              Draft
                 |  the owner publishes
                 v
        Release and its tag
```

1. **The version and the changelog** come from the commits since the last tag. Only what is in `main` becomes a release.
2. **The summary** is written by Claude from the changelog, in a job of its own, kept apart from any token that can write to the repository. Without it, or if it fails, the release says only what changed, change by change.
3. **The tool is built** for Linux and for Windows, with its version written into it, and packed with the license files. The packing stops if the tool does not say the version that the release would have.
4. **The files are tried.** On a Linux machine and a Windows machine that have no C compiler, the install line is run, and the installed tool runs, tests and builds samples, among them a `.wasm` file and a page. Before a release, all tests also run on Linux and Windows.
5. **The new version goes into `main`** as a commit, `chore(release): v0.2.0`, once the trials pass.
6. **A draft** is made with the files and the text. The owner reads it and publishes it, which makes the release and its tag `v0.2.0`.

A pull request that changes the release scripts runs the same way up to the trials, with the version that the tool has, and makes no draft.

## Get a release

### Install

On Linux:

```sh
curl -fsSL https://github.com/CoderCoco-Studios/lidra/releases/latest/download/install.sh | sh
```

On Windows, in PowerShell:

```text
irm https://github.com/CoderCoco-Studios/lidra/releases/latest/download/install.ps1 | iex
```

The installer puts one file in your own folder and needs no administrator: `~/.local/bin` on Linux, `%LOCALAPPDATA%\Programs\lidra` on Windows. It tells your shell where that is, so open a new terminal afterwards. The details are on [Install Lidra](../start/install.md).

### Upgrade

```console
$ lidra upgrade
```

`lidra upgrade` puts the newest version in the place of the one you have.

The install scripts and `lidra upgrade` go the same way: they read `newest.txt`, fetch that version's file, compare its fingerprint, unpack it beside the old tool, start it once, and only then put it in the old one's place. If a step fails, the old tool stays as it was.

:::note
The fingerprint shows a damaged file, or one that was changed on the way. It does not help against somebody who can change the release itself.
:::

### Download the files alone

With GitHub's command-line tool:

```console
$ gh release download --repo CoderCoco-Studios/lidra
```

### Another address

The environment variable `LIDRA_FROM` names another address to fetch from, such as a company's own copy of the releases. The install script for Linux also reads `LIDRA_TO`, the folder to put the tool in.

### macOS

There is no download for macOS. A Mac has to build the tool from source, and is not tested. See [Contributing and the design tree](contributing.md#building-the-tool).

## Repairs and security

Only the newest version gets repairs. A security hole is reported in private, not as a public issue. See [Contributing and the design tree](contributing.md#reporting-a-security-hole).

## See also

- [What works today](stability.md)
- [Install Lidra](../start/install.md)
- [Other commands](../tool/other-commands.md): `lidra version` and `lidra upgrade`
- [Environment variables and files](../tool/environment.md)
- [License](license.md)
