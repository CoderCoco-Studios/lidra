---
title: License
summary: Lidra's license, the GNU AGPL version 3 or later with the Lidra Program Exception, in plain words, and what it means for programs you write in Lidra.
---

Lidra is free software. Its license is the GNU Affero General Public License (AGPL), version 3 or any later version, with one exception added: the Lidra Program Exception, version 1. In short, the `lidra` tool and changes to it stay open, and programs that you write in Lidra are yours.

This page says in plain words what the files `LICENSE`, `LICENSE-EXCEPTION.md` and `NOTICES.md` of the repository state. It is a summary, not legal advice, and where it differs from those files, the files count. They come with every release, beside the tool.

| File | What it holds |
|---|---|
| `LICENSE` | The full text of the GNU Affero General Public License, version 3 |
| `LICENSE-EXCEPTION.md` | The copyright line, the statement that Lidra is under that license, and the Lidra Program Exception |
| `NOTICES.md` | The work of others that the tool holds, each with its own license |

## The license of Lidra itself

Copyright (C) 2026 CoderCoco Studios.

You can redistribute Lidra and change it under the terms of the AGPL, version 3 or, at your option, any later version, with the exception below. Lidra comes without any warranty.

This covers everything in the repository, except what says that it has another license, and the work of others that `NOTICES.md` lists.

In plain words, the AGPL asks this of someone who hands out Lidra, changed or not, or who offers a changed Lidra to others over a network: give those people the source, under the same license. A changed copy of the tool cannot be made closed.

:::why
A tool that builds programs puts parts of itself into them. The license keeps Lidra and changes to it open, and the exception keeps that from reaching the programs: both halves are needed for the sentence "the tool stays open, your programs are yours".
:::

## The Lidra Program Exception, version 1

The exception is an additional permission under section 7 of the AGPL, version 3.

### What it is for

When Lidra checks, runs, builds, exports or packs a program, it puts parts of Lidra into the result. Without the exception, those parts would carry the AGPL into your program. The exception lets people do what they want with programs that they write in Lidra, and keep the source of those programs to themselves.

### What its words mean

| Word | Meaning |
|---|---|
| Lidra | The `lidra` tool and its source, changed or not |
| A Program | Work that somebody writes in Lidra, or in another language to be used from Lidra or to use Lidra. A changed copy of the `lidra` tool, or of another tool that does its job and is based on it, is no Program |
| The Included Parts | What Lidra puts into or beside a Program when it does its usual work: its standard library, its runtime, the files of its pages and apps, its helpers for other languages, and code that it writes itself. The samples in `examples` and the texts in `kit` belong to them too |

### What it allows

You may copy, change, run and hand out the Included Parts as a part of a Program or of its tests, in any form, and offer their use over a network. You may do so under terms of your choice, without giving anybody the source of the Program or of the Included Parts, and without a notice about Lidra.

### What it leaves as it is

The license covers Lidra itself, and changes to Lidra, the Included Parts among them, when they are handed out or offered over a network as Lidra or as another tool, and not as a part of a Program.

If you change Lidra, you may extend the exception to your version, but you do not have to. If you do not, delete it from your version.

## What this means for you

| You | The license asks |
|---|---|
| Write a program in Lidra and keep it, sell it, or run it as a service | Nothing. The program is yours, under any terms, and its source can stay private. You need no notice about Lidra |
| Hand out a program that Lidra built: a native program, a page, a `.wasm` file, an Android app, or a package from `lidra export` | Nothing for Lidra's own parts. For a program built for Windows or as WebAssembly, see the notices of others below |
| Write a library in another language to be used from Lidra, or use an exported Lidra library from another language | Nothing. Both count as a Program |
| Publish a package written in Lidra | Nothing from Lidra. You choose your package's license yourself |
| Copy the samples in `examples` or the texts of the agent kit into your own program or its tests | Nothing. They belong to the Included Parts |
| Use the `lidra` tool, unchanged, at work or at home | Nothing |
| Hand out a copy of the `lidra` tool, changed or not | The AGPL applies, with its terms for handing out copies, which include giving the source |
| Change the `lidra` tool and offer it to others over a network, for example as a hosted service that checks or builds code | The AGPL applies, which asks you to offer those users the source of your version |
| Build another tool that does Lidra's job and is based on it | The AGPL, as for a changed Lidra. Such a tool is no Program |
| Send a change to the Lidra project | What you send comes under Lidra's license and its exception |

## What Lidra holds of others

The `lidra` tool holds work of other projects, each under its own license. `NOTICES.md` has the list and the full text of each notice.

| Work | Where it is |
|---|---|
| LLVM, LLD and Polly, with isl, a regular expression library and BLAKE3 (public domain) | The tool |
| zlib, Zstandard, Rust's standard library | The tool |
| GCC's standard library for C++ | The tool for Linux |
| Tables of characters made from Unicode's data | The tool, and the programs it builds |
| wasi-libc with musl, cloudlibc and dlmalloc (public domain), and LLVM's compiler-rt | The programs it builds as WebAssembly |
| MinGW-w64 with winpthreads, and LLVM's compiler-rt | The programs it builds for Windows |

:::warning
Somebody who hands out a program that Lidra built for Windows or as WebAssembly hands out parts of the last two rows with it. Their licenses ask for their notices to come along. The Lidra Program Exception covers Lidra's own parts only, so copy the matching sections of `NOTICES.md` when you hand out such a program.
:::

Libraries of other languages that your program imports keep their own licenses as well. Lidra neither changes nor checks them.

## Thanks

Lidra's README gives this credit:

Lidra is inspired by [Linked-Intent Development](https://github.com/jszmajda/lid) (LID) by Jess Szmajda, a way of working with AI agents in which the intent comes before the code and stays linked to it. Lidra takes that idea into the language itself, and is built with LID too.

How Lidra is built with LID is on the page [Contributing and the design tree](contributing.md).

## See also

- [Contributing and the design tree](contributing.md)
- [Giving your program to someone](../platforms/distributing.md)
- [Publishing a package](../packages/publishing.md)
- [Calling Lidra from other languages](../interop/export.md)
- [Release notes](releases.md)
