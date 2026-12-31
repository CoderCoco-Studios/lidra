---
title: Install Lidra
summary: How to install the lidra tool on Linux and Windows, check that it works, upgrade it, build it from source, and what else some features need.
---

Lidra is one command-line tool, `lidra`. It holds the checker, the test runner, the compiler and the guide. Installing it puts one file in a folder of your own. It needs no administrator rights, and nothing else has to be installed first.

| System | State |
| --- | --- |
| Linux on x64 or ARM64, any distribution | Supported and tested |
| Windows 11, x64 | Supported and tested |
| macOS | No download. It can be [built from source](#build-from-source) and is not tested |
| Linux on 32-bit ARM or RISC-V, Windows 10 | Not supported |

The tool for Linux needs no particular C library, so it starts on a distribution with glibc, on one with musl such as Alpine, on an old one such as CentOS 7, and in an empty container. ARM64 means a 64-bit system on an ARM chip, such as a Raspberry Pi 3 or later, or an ARM server. What a built program needs is on [Linux, Windows and macOS](../platforms/systems.md#linux).

## Install on Linux

Run the install line in a terminal:

```sh
curl -fsSL https://github.com/CoderCoco-Studios/lidra/releases/latest/download/install.sh | sh
```

The script does the following, in this order:

1. It reads `newest.txt` from the newest release, which holds the version and a SHA-256 fingerprint of each download.
2. It fetches the download for the machine's chip, `lidra-linux-x64.tar.gz` or `lidra-linux-arm64.tar.gz`, for that version and compares its fingerprint. If the two differ, it stops and installs nothing.
3. It unpacks the tool and starts it once, to make sure it runs on this machine.
4. It moves the tool to `~/.local/bin/lidra`.
5. If your shell does not look in that folder yet, it adds one line to the file your shell reads, so that new terminals find `lidra`.

| Shell | File that gets the line |
| --- | --- |
| Bash | `~/.bashrc` |
| Zsh | `~/.zshrc`, in `ZDOTDIR` where that is set |
| Fish | `~/.config/fish/conf.d/lidra.fish`, a file of Lidra's own |
| Another | `~/.profile` |

The file is left alone when your shell looks in the folder already, and it holds the line only once. If the file cannot be changed, the script prints the line for you to add, and the tool is installed all the same.

Open a new terminal afterward. The script also prints a line that makes the current terminal find the tool.

The script needs `curl`, `tar`, `gzip` and `sha256sum`, and says which one is missing. `tar`, `gzip` and `sha256sum` are part of BusyBox. `wget` can take the place of `curl`.

Where a machine has `wget` and no `curl`, as Alpine does before any package is added, the script fetches with `wget`, if it is GNU's or Alpine's. The `wget` that BusyBox itself brings checks no certificate, so the script does not use it and asks for `curl`. The install line itself is then started with `wget` too:

```sh
wget -qO- https://github.com/CoderCoco-Studios/lidra/releases/latest/download/install.sh | sh
```

On a chip that has no download, 32-bit x86 and 32-bit ARM included, the script names the system and the chip and changes nothing. On a 32-bit system that runs on an x64 or ARM64 chip it says that Lidra needs a system of 64 bits.

## Install on Windows

Run the install line in PowerShell:

```text
irm https://github.com/CoderCoco-Studios/lidra/releases/latest/download/install.ps1 | iex
```

The script follows the same steps with `lidra-windows-x64.zip`. It puts `lidra.exe` in `%LOCALAPPDATA%\Programs\lidra` and adds that folder to your own `Path`, so a new terminal finds `lidra`. The terminal you ran it in finds it at once.

Programs that you build on Windows are ordinary `.exe` files. They need no Visual Studio and no WSL.

:::note
Lidra is not in `winget`. Use the install line above. The `winget` command on this page installs Clang, which only some programs need.
:::

## Choose where it goes

Two environment variables change what the install line does.

| Variable | Effect | Default |
| --- | --- | --- |
| `LIDRA_TO` | The folder that gets the tool | `~/.local/bin` on Linux, `%LOCALAPPDATA%\Programs\lidra` on Windows |
| `LIDRA_FROM` | Another address that holds the same release files, such as a company's own copy. It must be an `https` address | `https://github.com/CoderCoco-Studios/lidra/releases` |

```sh
curl -fsSL https://github.com/CoderCoco-Studios/lidra/releases/latest/download/install.sh | LIDRA_TO=/opt/tools sh
```

## Get the files alone

A release is a set of files on GitHub. With the GitHub command-line tool you can fetch them without running a script:

```sh
gh release download --repo CoderCoco-Studios/lidra
```

| File | What it holds |
| --- | --- |
| `lidra-linux-x64.tar.gz`, `lidra-linux-arm64.tar.gz` | `lidra` for that chip, the license, its exception for programs, and the notices of what the tool holds |
| `lidra-windows-x64.zip` | `lidra.exe` and the same three files |
| `newest.txt` | The version on its first line, then a SHA-256 fingerprint for each of the files above |
| `install.sh`, `install.ps1` | The scripts behind the install lines |

Unpack the file for your system, compare its fingerprint with the one in `newest.txt`, and put `lidra` in a folder that your shell looks in.

## Check that it works

Ask the tool for its version:

```console
$ lidra version
lidra 0.2.0
```

Then run a program. Save this as `hello.lid`:

```lidra
goal Hello "Greet someone. The smallest useful program."

module Hello for Hello

fn greeting(name: Text) -> Text { "Hello, {name}!" }
test greeting("world") == "Hello, world!"

fn main(terminal: Terminal) { terminal.print(greeting("world")) }
```

```console
$ lidra run hello.lid
Hello, world!
```

`lidra run` checked the file, ran its test, compiled the program to machine code and started it. If all three lines appear as shown, the install is complete. [Your first program](hello.md) explains each line of the file.

`lidra guide` prints a one-page guide to the language, and `lidra --help` lists every command.

## Upgrade

```sh
lidra upgrade
```

The tool reads `newest.txt`, fetches the newer version, compares its fingerprint, starts it once, and only then puts it in its own place. If any step fails, the version you have stays as it was. It answers in one line:

| Answer | Meaning |
| --- | --- |
| `Upgraded Lidra from 0.2.0 to ...` | The newer version is in place |
| `Lidra 0.2.0 is the newest version.` | Nothing changed |
| `The download's fingerprint differs. Lidra 0.2.0 stays.` | The download was damaged or changed on the way |

`lidra upgrade` fetches with `curl`, or with `wget` as the install script does, takes the download for the machine's chip, and honors `LIDRA_FROM`. A tool built from source on a system with no download says so and changes nothing.

Until version 1.0 a new version can change the language in ways that break programs. The [release notes](../project/releases.md) say which programs and what to do.

## What some features need

The tool by itself checks, tests, runs and builds every program written only in Lidra, and writes `.wasm` files and pages. Some features use tools that Lidra does not bring.

| A program that | Needs |
| --- | --- |
| Imports JavaScript packages | Node |
| Imports Python packages | Python 3.10 |
| Imports Java packages | Java 17, and Maven to build |
| Imports Rust or Go packages | Clang, and Rust 1.93 or Go to build them. On Windows also `rustup target add x86_64-pc-windows-gnullvm` |
| Imports C libraries | Clang |
| Opens a window of its own | `libwebkitgtk-6.0-4` on Linux. On Windows, WebView2, which comes with Edge |
| Is built with `--android` | Android's build tools and Java |
| Is run with `lidra debug`, or debugged [in an editor](../tool/debug-editor.md) | GDB or LLDB |

Install Clang with your system's own installer:

| System | Command |
| --- | --- |
| Linux (Debian, Ubuntu) | `sudo apt install clang` |
| Windows | `winget install MartinStorsjo.LLVM-MinGW.UCRT` |

You do not have to work this out in advance. When a tool is missing, `lidra` says which one and how to install it:

```text
Lidra needs Clang, and it is not installed.
  try: sudo apt install clang (or your system's own installer)
```

A program that you built needs none of these on the machine that runs it, except the runtime of a library it imports: Node, Python or Java. [Where a library runs](../interop/where-libraries-run.md) explains which libraries are sealed inside the program and which run beside it.

## Build from source

Building the tool needs Rust and Clang.

```sh
git clone https://github.com/CoderCoco-Studios/lidra
cd lidra
cargo build --release
target/release/lidra run examples/hello.lid
```

A tool built this way has the installed Clang do part of the compiler's work, where the released tool has LLVM inside. To write `.wasm` files and pages, and to seal C, Rust and Go libraries, it also needs these packages on Linux:

```sh
sudo apt install wabt lld wasi-libc libclang-rt-dev-wasm32
rustup target add wasm32-wasip1
```

The second line is for Rust libraries only. [Contributing and the design tree](../project/contributing.md) describes the code and its tests.

## Remove it

To remove Lidra, delete what the installer wrote:

| System | Delete |
| --- | --- |
| Linux | <ul><li>The file `~/.local/bin/lidra`, or `lidra` in the folder you named with `LIDRA_TO`</li><li>The line `# Lidra: where the lidra tool is.` and the line under it in your shell's file. With Fish, that file is `~/.config/fish/conf.d/lidra.fish`, under `XDG_CONFIG_HOME` where that is set, and it can be deleted whole when it holds nothing else</li></ul> |
| Windows | <ul><li>The files `lidra.exe` and `lidra.old.exe` in `%LOCALAPPDATA%\Programs\lidra`, or in the folder you named with `LIDRA_TO`. The folder itself can go when nothing else is in it</li><li>That folder's entry in your own `Path`, unless it was there before Lidra and other programs still need it</li></ul> |

On both, the tool keeps what it has built in a `.lidra` folder beside each program. Those folders are caches and can be deleted at any time.

## See also

- Next: [Your first program](hello.md)
- [The lidra command](../tool/overview.md)
- [Environment variables and files](../tool/environment.md)
- [Linux, Windows and macOS](../platforms/systems.md)
- [What works today](../project/stability.md)
