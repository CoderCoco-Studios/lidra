# Trials: every Linux

One Linux machine, x64, four cores, Ubuntu 24.04, LLVM 23.1.8, 2026-12-30. For [every Linux](../../intent/linux/linux-design.md).

## The tool, static

`RUSTFLAGS="-C target-feature=+crt-static" cargo build --release --target x86_64-unknown-linux-gnu`, with LLVM and the runtimes inside. It ended at once with a
crash, on every machine: LLD leaves names that nobody has as something to look up when the program starts, and a static program then calls its own first byte. With `-Wl,-z,nodynamic-undefined-weak` it works.

With the runtimes for static programs it is 136 MB, 43 MB as gzip. In containers without a network, with nothing installed:

| Container | The tool starts | The programs it built, linked for glibc 2.34 |
|---|---|---|
| Debian 12 | Yes | Work |
| Ubuntu 20.04, Debian 10, CentOS 7 | Yes | "version `GLIBC_2.34' not found" |
| Alpine | Yes | "No such file or directory", since the program's loader is missing |

## Programs, static

The runtime was built with musl 1.2.5 and Clang 23, and programs were linked with musl's `libc.a`. Programs built on Ubuntu ran on Alpine, Ubuntu 20.04, Debian 10 and 12 and CentOS 7, and those built on Alpine on the others.

Seconds, the middle of three runs. The first three rows are [bench.lid](../llvm/bench.lid), the last is [tasks.lid](tasks.lid):

| | glibc 2.39 | musl | musl with mimalloc 2.2.4 | The same, with large blocks from the system |
|---|---|---|---|---|
| Numbers in one long list | 0.16 | 0.16 | 0.28 | 0.17 |
| Texts in a map | 0.36 | 1.02 | 0.36 | 0.38 |
| `Decimal` sums | 0.21 | 0.18 | 0.23 | 0.20 |
| Texts in a map, in four tasks at once | 0.19 | 2.39 | 0.11 | 0.18 |

mimalloc makes a program 120 KB larger. It copies a long list each time it grows, where the other two have the system move the pages.

## Programs of the system

In the same containers `links.lid`, which uses `Network`, was built by the static tool and started. Without libcurl, or with the one of CentOS 7, it said so.

## Tests in Alpine

The test programs, static too, ran in a container of Alpine with nothing installed but time zones: `examples`, `tool`, `linux`, `running`, `outside`, `saving`, `jobs`, `together`, `time`, `values`, `numbers`, `same` and `json`.
All passed, once `lidra draw` no longer asked for Clang.
