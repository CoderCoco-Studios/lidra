# Trials: every Linux

One Linux machine, x64, four cores, Ubuntu 24.04, LLVM 23.1.8, 2026-12-30. For [every Linux](../../intent/linux/linux-design.md).

## The tool, static

`RUSTFLAGS="-C target-feature=+crt-static" cargo build --release --target x86_64-unknown-linux-gnu`, with LLVM and the runtimes inside. It ended at once with a
crash, on every machine: LLD leaves names that nobody has as something to look up when the program starts, and a static program then calls its own first byte. With `-Wl,-z,nodynamic-undefined-weak` it works.

It is 118 MB, 40 MB as gzip, as the other is. In containers without a network, with nothing installed:

| Container | The tool starts | The programs it built, linked for glibc 2.34 |
|---|---|---|
| Debian 12 | Yes | Work |
| Ubuntu 20.04, Debian 10, CentOS 7 | Yes | "version `GLIBC_2.34' not found" |
| Alpine | Yes | "No such file or directory", since the program's loader is missing |

## Programs, static

The runtime was built with musl 1.2.4 and Clang 23, and programs were linked with musl's `libc.a`. The runtime uses 211 names of the C library, of which musl lacks one, `pthread_cond_clockwait`. The program, 73 KB, ran on Ubuntu, Alpine and CentOS 7.

Seconds, the middle of three runs. The first three rows are [bench.lid](../llvm/bench.lid), the last is [tasks.lid](tasks.lid):

| | glibc 2.39 | musl | musl with mimalloc 2.2.4 |
|---|---|---|---|
| Numbers in one long list | 0.15 | 0.16 | 0.28 |
| Texts in a map | 0.36 | 1.02 | 0.36 |
| `Decimal` sums | 0.21 | 0.18 | 0.23 |
| Texts in a map, in four tasks at once | 0.19 | 2.39 | 0.11 |

mimalloc makes a program 120 KB larger. It copies a long list each time it grows, where the other two have the system move the pages.

Nothing was tried on ARM64.
