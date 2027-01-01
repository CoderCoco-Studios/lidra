---
prefix: LINUX
---
# Every Linux: specs

Design: [linux-design.md](linux-design.md). `[x]` implemented, `[ ]` to do, `[D]` deferred.

## The tool

- [x] **LINUX-001**: The released tool for Linux shall start on every distribution of its chip, x64 or ARM64, whatever C library is there.
- [x] **LINUX-002**: On ARM64 Linux, the tool shall do all that it does on x64 Linux, with the same results.

## Static programs

- [x] **LINUX-010**: A native program built on Linux that uses no `system.Network`, no window, no native window and no library of C, Rust or Go shall be static, with its C library inside.
- [x] **LINUX-011**: A static program shall run on every distribution of its chip, also in a container that holds nothing but what its libraries of JavaScript, Python or Java run in.
- [x] **LINUX-012**: `lidra run`, `lidra test` and `lidra build` shall decide by the same rule whether a program is static.
- [x] **LINUX-013**: No program of the speed trial shall run more than 10% slower as a static program than with glibc 2.39.
- [x] **LINUX-014**: On ARM64, a program shall use no instruction that ARMv8.0 lacks, and run with memory pages of 4, 16 and 64 KB.

## Programs of the system

- [x] **LINUX-020**: Where a native program on Linux uses `system.Network`, a window or a native window, the tool shall build it for the kind of C library, glibc or musl, that the machine's `/bin/sh` asks for.
- [x] **LINUX-021**: Such a program shall start with glibc 2.17 or later where it was built for glibc, and with musl 1.2 or later where it was built for musl.
- [x] **LINUX-022**: When `lidra build` makes a program of the system on Linux, it shall say which use makes it one, and which C library the program needs.

## Getting it

- [x] **LINUX-030**: The install line and `lidra upgrade` shall take the download for the machine's chip. If there is none, then they shall name the chip and change nothing.
- [x] **LINUX-031**: The install line shall work on Alpine with no package added.
- [x] **LINUX-032**: If the tool that was built for a release asks for any library of the system, then no release shall be made.
- [x] **LINUX-033**: Where a machine has `wget` and no `curl`, the install line and `lidra upgrade` shall use it only if it checks certificates, and shall use nothing that came by way of an address that SYS-047 forbids.

## Limits

- [x] **LINUX-040**: If `lidra export` is used on a machine with musl, then the tool shall say that it does not work there yet, and write nothing.

## Testing

- [x] **LINUX-050**: The quick set shall run on ARM64 Ubuntu, and on Alpine on both chips, each day that `main` has changed, and all tests on ARM64 Ubuntu before a release.
- [x] **LINUX-051**: Before a release, the install line, the samples and a program built on another distribution shall be tried on Alpine, Ubuntu 20.04, Debian 10 and CentOS 7, and on newer distributions.

## Later

- [D] **LINUX-060**: Lidra shall run on 32-bit ARM or RISC-V.
