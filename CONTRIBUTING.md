# Changing Lidra

Report a problem or an idea as an [issue](https://github.com/CoderCoco-Studios/lidra/issues) first, so that nobody builds something that will not be taken. What you send comes
under [Lidra's license and its exception](LICENSE-EXCEPTION.md).

Lidra is designed before it is built. The [high-level design](docs/high-level-design.md) says what it is for, and each part has a design and a list of specs in
[docs/intent](docs/intent). A change goes through them in this order: design, specs, tests, code. [CLAUDE.md](CLAUDE.md) says how, for people and agents alike.

## Building the tool

Building needs Rust:

```
cargo build --release
target/release/lidra run examples/hello.lid
```

A tool built this way has the installed Clang do part of its work. The released one has [LLVM inside](docs/intent/llvm/llvm-design.md#what-the-tool-holds).

## What programs need

| A program that | Needs |
|---|---|
| Uses JavaScript packages | Node |
| Uses Python packages | Python 3.10 |
| Uses Java packages | Java 17, and Maven to build |
| Uses Rust or Go packages | Rust 1.93 or Go to build |
| Seals a library, or is built with `--wasm` or `--page` by a tool without LLVM inside | `sudo apt install wabt lld wasi-libc libclang-rt-dev-wasm32`, and for Rust `rustup target add wasm32-wasip1` |
| Opens a window | `libwebkitgtk-6.0-4` on Linux, or WebView2 on Windows, which comes with Edge |
| Runs on a phone | Android's build tools and Java |

## Tests

`cargo test` runs them all, and `cargo test --test page` one group. Some need more:

| Tests that | Need |
|---|---|
| Draw a page | Node with Playwright and its Chromium |
| Draw in a terminal | tmux |
| Open a window | `sudo apt install xvfb xdotool imagemagick libwebkitgtk-6.0-4 libgtk-4-1 gstreamer1.0-plugins-good at-spi2-core gir1.2-atspi-2.0` |
| Debug | `sudo apt install gdb lldb` |
| Use a phone | `LIDRA_PHONE=1`, `ANDROID_HOME`, and a phone or emulator that is plugged in |

GitHub runs them on Windows every day, and [builds the releases](docs/intent/systems/systems-design.md#getting-lidra).

## Where the code is

A program travels through the compiler from top to bottom.

| Folder in `src/` | What it holds |
|---|---|
| `shared` | What every part uses and that belongs to none: names of files and folders, fingerprints, JSON, and the memory of which tests passed |
| `compiler/ast` | Text into a syntax tree (the AST): `lex.rs` splits text into words, `reader.rs` builds the tree, `tree.rs` says what it is made of |
| `compiler/check` | The tree into a checked program: every name found, every type known |
| `compiler/steps` | The checked program into steps, one function at a time |
| `compiler/output` | Steps into a program that runs |
| `library` | Lidra's own library: the `.lid` files written in Lidra, and `native`, the part still in C, JavaScript and Java, in folders by subject: `core`, `tasks`, `outside`, `screens`, `languages`, `testing` and `wasm` |
| `languages` | Libraries from other languages, one folder each, `imports` for what they all share, and `called` for other languages calling Lidra |
| `tool` | The commands of `lidra`: `command.rs` chooses one, `load.rs` reads the program and `build.rs` builds it. `main.rs` only starts the tool |
