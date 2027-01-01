---
prefix: LINUX
---
# Every Linux

Status: approved by the owner on 2026-12-30.

## Context and Design Philosophy

Linux distributions differ in their C library, the part of the system through which a program opens files and starts tasks. Most have glibc, in versions
from many years. Alpine has musl. A program that takes its C library from the system runs only where the same kind is, in a version as new.

One rule: **a program brings its C library along, unless it uses a library that only the system has.** This design says how, for the tool and for the programs it builds.
What else differs between systems is in [systems](../systems/systems-design.md). Figures come from [trials](../../trials/linux/README.md).

## Where Lidra runs

| | From |
|---|---|
| Chips | x64, and ARM64 with a 64-bit system: Raspberry Pi 3 and later, and ARM servers |
| Distribution | Any, also one with musl such as Alpine, one from 2014 such as CentOS 7, or an empty container |

There is one download for each chip. The C libraries inside need Linux 3.2 [R2]. The tests run on the kernels that GitHub's machines have, which are newer.

## The tool

The tool is static: it holds glibc's own static library, as it holds LLVM. LLVM's releases are made for glibc, so nothing has to be built anew. It is
136 MB, and 43 MB as a download. It never loads a library of the system, and fetches through `curl`, as before.

## The programs it builds

```mermaid
flowchart LR
  P["Program"] --> Q{"Uses a library<br/>of the system?"}
  Q -->|no| S["Static, with musl inside"]
  Q -->|yes| D["Takes the C library<br/>of this machine"]
  S --> A["Runs on every Linux<br/>of the same chip"]
  D --> G["Runs where the same<br/>kind of C library is"]
```

| Uses | Program |
|---|---|
| Nothing below: files, tasks, the terminal, a page, serving, other programs | Static |
| Libraries of JavaScript, Python and Java, which run in a helper | Static, and needs Node, Python or Java there |
| `system.Network`, which loads the system's libcurl | Of the system |
| A window, or a native window, which load WebKitGTK and GTK | Of the system |
| Libraries of C, Rust and Go | Of the system, and built with its Clang |

A web app has a window by default, so it is of the system. With `on page` it is static.

`lidra run`, `lidra test` and `lidra build` go by the same rule, so what is tested is what is handed on. For a program of the system, `lidra build` says where it runs:

```
Built weather
It uses Network, so it runs on Linux with glibc 2.17 or newer.
```

One that the system's Clang links, with a library of C, Rust or Go, needs the C library of the machine that built it, or a newer one.

**A program of the system** is linked with a list of the names in the C library, for the kind that the machine has. That kind is the one that `/bin/sh` asks for.
With glibc it needs 2.17 or newer, with musl 1.2. A program that uses `system.Network` starts there, and says so where libcurl is older than 7.66, as on CentOS 7 and Debian 10.

**Memory in a static program** comes from mimalloc, not from musl, whose own way lets one task wait for another:

| Trial | Of the system (glibc) | Static, musl alone | Static, with mimalloc |
|---|---|---|---|
| Texts and maps | 0.36 s | 1.02 s | 0.36 s |
| The same in four tasks | 0.19 s | 2.4 s | 0.18 s |
| A list of 30 million numbers | 0.16 s | 0.16 s | 0.17 s |

A block of 1 MB or more comes from the system itself, which moves its pages when it grows. mimalloc alone copies it, and takes 0.28 s for the last row. mimalloc asks for 4 MB at a time, not the 32 MB that it would, so that a program also runs where it may use little. A static program is about 120 KB larger.

## What the tool holds for it

For its own chip, beside [what it held before](../llvm/llvm-design.md): the runtime for programs and for tests, each built once for glibc and once for musl, with what shares big lists with Python, which a program switches on; musl's static library; and mimalloc.
Both are under the MIT license, whose notice a program's author passes on. `NOTICES.md` says so.

On ARM64 the runtime takes a `char` as signed, as on x64. It is built for ARMv8.0, with nothing that only newer chips have, and for pages of up to 64 KB. A Raspberry Pi 5 has pages of 16 KB.

## Getting it

`install.sh` and `lidra upgrade` take `lidra-linux-x64.tar.gz` or `lidra-linux-arm64.tar.gz`, by the machine's chip. The install script needs only what BusyBox has, and `curl` or `wget`.
`wget` serves where it is GNU's or Alpine's, since the one that BusyBox itself brings checks no certificate. It cannot be told to refuse an answer that sends it on to plain `http`, so its record of the way is read before anything uses what came.
On a chip without a download, 32-bit ARM included, it says so and stops.

## How it is tested

| When | Where | What |
|---|---|---|
| Each day that something changed, and before a release | ARM64 Ubuntu | The quick set each day, all tests before a release |
| The same | Alpine, on both chips | The quick set |
| Before a release | Alpine, Ubuntu 20.04, Debian 10 and CentOS 7, and newer ones, on each chip that they have | The install line, the samples, and a program built on another distribution |

GitHub's ARM machines are free for a public repository [R1]. What samples print is compared with x64 [letter by letter](../systems/systems-design.md).

## Limits

- `lidra export` works where glibc is. On Alpine it says that it does not work there yet.
- An app on a window needs WebKitGTK 6.0, which older distributions do not have. It opens in the browser there, as it does anywhere without it.
- Clang of an old distribution may be too old for libraries of C, Rust and Go.

## Decisions & Alternatives

| Decision | Chosen | Alternatives Considered | Rationale |
|---|---|---|---|
| The tool's C library | glibc, static | musl, static | LLVM would have to be built for musl, for hours at each new version. Nobody hands on the tool under another license, so glibc's asks for nothing that Lidra does not give already |
| Programs | Static where they can be | Always of the system | A program built on Ubuntu would not start on Alpine or in an empty container, and tests could pass on one machine and fail on another |
| | | Static only when asked for | Whoever does not know the word finds out from somebody for whom the program does not start |
| A program's C library | musl | glibc, static | glibc's license, the LGPL, asks the author of a closed program to let others put in another glibc |
| Memory | mimalloc | musl's own | Three times slower with texts, twelve times with four tasks |
| | | One written for Lidra | mimalloc is small, and proven |
| `system.Network` | The system's libcurl | A secure connection brought along | The system's updates fix it, which matters most for what faces the internet |
| Oldest glibc for programs of the system | 2.17 | 2.31 | A page opens in the browser on such systems, and what lacks libcurl says so in words, not with a loader's message about versions |

## Open Questions & Future Decisions

### Deferred
1. 32-bit ARM, RISC-V and others. LLVM can write for them, but the runtime expects 64 bits, and GitHub has no such machines.
2. Building for the other chip: `lidra build --for`.

## References

- R1: https://docs.github.com/en/actions/reference/runners/github-hosted-runners
- R2: https://sourceware.org/glibc/wiki/Release/2.26
