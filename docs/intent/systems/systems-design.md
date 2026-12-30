---
prefix: SYS
---
# Linux, macOS and Windows

Status: approved by the owner. That Lidra runs on macOS and on Windows is the owner's decision. Windows comes first. Macs are not rented for tests for now, also
the owner's decision, so macOS is not promised yet.

## Context and Design Philosophy

Goal G5: one program, the same results everywhere. This design says which systems Lidra promises, what it does differently on each, how people get
it, and how the promise is tested. How a native library is found is in [libraries](../libraries/libraries-design.md).

One rule: **a system is promised only once its tests run there.** Elsewhere the tool says once on each machine that Lidra is not tested there yet, and goes on.

## Which systems

| System | From | Not promised |
|---|---|---|
| Linux | x64 and ARM64, [every distribution](../linux/linux-design.md) | Other chips |
| macOS, built but not promised until tests run there again | 15, on Apple silicon | Macs with Intel, which macOS 27 dropped too [R1] |
| Windows | 11, x64. Windows on ARM can run such programs | Windows 10, ARM's own programs |

## Windows

A Lidra program on Windows is an ordinary `.exe`. It needs no Visual Studio, no WSL and nothing installed.

| Part | On Linux and macOS | On Windows |
|---|---|---|
| Tasks | The system's threads | The same calls, from a small library that is built in |
| Page, and serving | Sockets | Winsock |
| `Network` | libcurl | WinHTTP, whose updates come with Windows |
| Other programs and helpers | Started and ended as a group | The same with a job object, so that no helper is left behind |
| What a program is started with | Words | One line of text, which Lidra quotes so that each word arrives as given. Words that a `.bat` or `.cmd` could not get safely are refused |
| Ctrl-C, closing the window | Signals | Console events, with the same result |
| Terminal views | The terminal's own codes | The same codes, once Lidra has turned them on |
| `files.of_app("Todo")` | `~/.local/share`, `~/Library/Application Support` | `%APPDATA%` |

**Files.** Names are written with `/` everywhere. Long paths and every letter work. A name that Windows cannot hold, such as `a:b` or `con`, gives a `FileError` there.
`lidra check` cannot see such names.

**An `inside` folder holds.** Links that lead out are refused on Windows as well, of every kind that Windows has.

**Libraries of other languages** work as elsewhere, with these differences:

| Language | On Windows |
|---|---|
| C, sealed | The system does not catch a reach outside the library's memory there, so the code checks each one itself |
| C, taken `from system` | Windows has no place for shared headers and libraries, so a program that needs one is told by `lidra check`. A library that comes as source works |
| Rust | Built for `x86_64-pc-windows-gnullvm`, whatever Rust itself is built for. No linker there joins parts, so two libraries share what both hold |
| Go, `unsafe` | Go refuses stacks over 64 MB, so such a program has 60 MB for its deepest calls, not 512 |
| Java | Java opens no file by its number there, so its helper reads and prints on the usual ways, and what a library prints goes to standard error |

WABT's `wasm2c` asks for a stack of 1 MB on Windows, too little for a big library. Lidra runs a copy that asks for more.

## The same answers

Three things could make one program answer differently, and Lidra settles each itself:

- **Math.** `sin`, `cos` and the like differ between systems in their last digit. Lidra brings its own.
- **Lines.** Lidra writes `\n` everywhere. It reads a `.lid` file with Windows line ends, and tidies them away.
- **Order.** Files in a folder are listed by name, not as the system happens to give them.

Tests can still ask what differs on purpose: `settings.system`.

## What a program can run on

`lidra check` names a system only when something is in the way:

```
native: linux, mac. not windows: c "readline" is not there (shell.lid:4)
```

It knows this from the package, not by trying: a C library `from system` is not there on Windows, and npm's packages name their systems. As with `builds page`, a program that must run somewhere says so in `packages.lid`, and then `lidra check` refuses:

```
packages for Shell
  builds linux, mac, windows
```

## Getting Lidra

```
macOS, Linux    curl -fsSL https://<address>/install.sh | sh
Windows         irm https://<address>/install.ps1 | iex
```

It puts one file in the person's own folder and needs no administrator: `~/.local/bin` on Linux, `%LOCALAPPDATA%\Programs\lidra` on Windows. The system is
told to look there, and a new terminal finds `lidra`. On Windows that is the person's own Path. On Linux it is one line at the end of the file that the person's shell reads:

| Shell | File |
|---|---|
| Bash | `~/.bashrc` |
| Zsh | `~/.zshrc`, in `ZDOTDIR` where that is set |
| Fish | `~/.config/fish/conf.d/lidra.fish`, a file of Lidra's own |
| Another | `~/.profile` |

The file is left alone where the shell looks there already, and holds the line only once. If it cannot be written, the installer prints the line instead. `lidra version` prints the version, and `lidra upgrade` takes a newer one.

A release is a set of files on GitHub, where the install scripts are too, so no other address is needed:

| File | What it holds |
|---|---|
| `lidra-linux-x64.tar.gz`, `lidra-linux-arm64.tar.gz`, `lidra-windows-x64.zip` | The tool, its license with the exception, and the notices of what it holds |
| `newest.txt` | The version, and a fingerprint (SHA-256) for each file above |
| `install.sh`, `install.ps1` | The install line's scripts |

Both scripts and `lidra upgrade` go the same way: read `newest.txt`, fetch that version's file, compare its fingerprint, unpack it beside the old tool, start it once, and only then put it
in the old one's place. If a step fails, the old one stays as it was. The fingerprint shows a damaged file, or one that was changed on the way. It does not help against somebody
who can change the release itself. `LIDRA_FROM` names another address to fetch from, such as a company's own copy.

[Lidra's license](../../../LICENSE-EXCEPTION.md) asks whoever hands out a changed Lidra, or offers it over a network, to give its source under the same license. Its exception leaves
programs written in Lidra to their authors, though parts of Lidra are inside them.

The owner starts a release by hand on GitHub, from `main`. They can say which number of the version to raise, or leave it to the changes:

```mermaid
flowchart LR
  B["Run workflow"] --> V["Version and changelog,<br/>from the commits"]
  V --> S["Summary,<br/>by Claude"]
  V --> T["Build, then try the install line<br/>on machines without Clang"]
  S --> D["Draft"]
  T --> D
  D -->|the owner publishes| P["Release and its tag"]
```

| Commits since the last release | Version |
|---|---|
| Only fixes and the like | 0.1.0 to 0.1.1 |
| A new feature, or a change that breaks programs | 0.1.0 to 0.2.0 |
| Any, where the owner picks `major` | 0.1.0 to 1.0.0 |

The first release has the version that the tool has already. The text of a release is the summary, with every change folded away under it. Claude writes the summary from the changelog, with the owner's
Claude subscription, whose token GitHub keeps as the secret `CLAUDE_CODE_OAUTH_TOKEN`. Without it, or if Claude fails, the release says only what changed, change by change. The new version goes into `main` as a commit once the trials pass.

A published release can also be fetched with `gh release download --repo CoderCoco-Studios/lidra`.

The tool holds [what it builds programs with](../llvm/llvm-design.md). Only programs that import C, Rust or Go libraries need more:

| | Clang | To seal libraries |
|---|---|---|
| macOS | `xcode-select --install` | WABT and the WASI SDK |
| Windows | `winget install MartinStorsjo.LLVM-MinGW.UCRT` | The same, and OpenSSL 3, which WABT needs |

Other languages need their usual tools. On Windows, Rust also needs `rustup target add x86_64-pc-windows-gnullvm`.

## Handing a program to someone

macOS and Windows warn about programs whose maker they do not know:

| Got by | macOS | Windows |
|---|---|---|
| Built on this machine | Runs | Runs |
| The install line, or `curl` | Runs: such files are not marked as downloaded [R2] | Runs, as a rule |
| A browser | Blocked until the person allows it in Settings | A warning to click through |

Only a paid certificate changes the last row: Apple's costs 99 USD a year [R3], Microsoft's about 10 USD a month, for persons only in the USA and Canada, and new files can still
get a warning at first [R4]. So Lidra itself starts unsigned, with the install line, and signing is
bought when many people download it.

`lidra build shop.lid --sign` signs with the author's own certificate, through the system's tools: `codesign` and Apple's check on macOS, `signtool` on Windows. The certificate stays in
the system's own store, and the Apple account in the keychain under the name `lidra`. A certificate or password in `packages.lid` is an error.

## How it is tested

```mermaid
flowchart LR
  C["Every change"] -->|all tests| L["Linux"]
  D["Once a day, if something changed"] -->|quick set| M["Windows"]
  R["Before a release"] -->|all tests| E["Linux and Windows"]
  E --> P["A person: ten minutes on a real PC"]
```

- **The quick set** builds and runs every sample, and runs each test of files, programs, tasks, the terminal and the page. It takes about twenty minutes on Windows.
- **The same answers.** What each sample and each `lidra test` prints on Linux is kept, and compared letter by letter with the others.
- **Screens** are tested in Chrome. Terminal tests use `tmux`, and on Windows its own pseudo console.
- **ARM64 and Alpine** are tested as [every Linux](../linux/linux-design.md) says.
- **macOS** has the same sets, which run only when a person starts them.
- **Race tests of C libraries** stay on Linux.
- **The person's list** has what no rented machine shows: the install line, the system's warnings, Safari, Windows Terminal, and a screen that sleeps.

**What it costs.** The repository is private, so minutes are paid: 0.062 USD for macOS, 0.010 for Windows and 0.006 for Linux [R5]. GitHub's free plan includes 12 USD a
month [R6]. A quick set on Windows is about 0.20 USD, so a month in which `main` changes every day comes to about 6. In a public repository all of it is free.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| Windows | Its own programs | Only inside WSL, the Linux within Windows | A program could not be handed to somebody with an ordinary PC |
| Kind of Windows program | MinGW, with Microsoft's UCRT | Visual Studio's | That needs gigabytes from Microsoft, which Lidra may not pass on |
| Macs with Intel | Not promised | Tested too | Apple has stopped. The code has nothing against them |
| Math | Lidra's own | Each system's | A saved result would fail on another machine for its last digit |
| Windows tests | Daily and before a release | At every change | Most changes touch no system |
| | | Emulators on Linux | Wine helps while building, but is not Windows. macOS has none |
| `wasm2c` on Windows | A copy with a larger stack | Building WABT anew | People would need a build of Lidra's own |
| Fingerprints | In one file beside the downloads | A signature with a key of Lidra's own | A key has to be kept safe for years, and it would guard only against somebody who took over the repository |
| Telling a Linux shell | One line in the file of the person's own shell | Printing the line to add | Many would stop there, and an agent that installs Lidra would not find it |
| | | The files of every shell | It changes files that nobody reads |
| License | AGPL 3 or later, with an exception for programs, as GCC has | Apache 2.0, as LLVM has | Somebody could sell a changed Lidra and keep the changes secret |
| | | AGPL alone | Every program holds parts of Lidra, so its author would have to give out its source |
| | | One that forbids selling | Companies could not use it, and it would not be open source |
| Starting a release | A button on GitHub, which leaves a draft | Pushing a tag | The version would have to be put into the code by hand first, and a tag stays behind when a trial fails |
| | | Publishing at once | Nobody would have seen the summary or the files before everybody can fetch them |
| Text of a release | A summary by Claude over the list of changes | The list alone | It is made of commit subjects, which say little to those who only write Lidra |
| Signing | Later, and by the author's own certificate | From the start | It costs money every month before anybody downloads anything |

## Open Questions & Future Decisions

### Deferred
1. Building for another system than one's own: `lidra build shop.lid --for windows`. Until then, a program is built once on each.
2. ARM Windows.
3. When the repository becomes public. The owner's, before the first public version.
4. `winget install` on Windows. Microsoft's list takes only downloads that everybody can reach, so it follows the first public version.

## References

- R1: https://www.macrumors.com/2026/06/10/macos-golden-gate-last-to-support-intel-apps/
- R2: https://developer.apple.com/forums/thread/706442
- R3: https://developer.apple.com/support/enrollment/
- R4: https://learn.microsoft.com/windows/apps/package-and-deploy/code-signing-options
- R5: https://docs.github.com/en/billing/reference/actions-runner-pricing
- R6: https://docs.github.com/en/billing/concepts/product-billing/github-actions
