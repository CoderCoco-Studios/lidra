# Libraries from other languages

A program can call JavaScript, Python, Java, Rust, Go and C libraries as they are published.

```
module Names "Name a file without its folder."
  rule short "Only the last part is left."

import basename from js "node:path"

fn name_of(path: Text) -> Text fails JSError { try basename(path) }

fn run(terminal: system.Terminal) fails JSError {
  terminal.print(try name_of("photos/cat.png"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JSError as problem => system.exit(1, saying: problem.message)
  }
}

test short: name_of("photos/cat.png") == "cat.png"
```

1. `lidra add js slugify` writes the package into `project.lid`. `lidra add python Pillow`
   does so for Python, and `lidra add java org.jsoup:jsoup` for Java, by its name on Maven. For Rust: `lidra add rust semver`, and its optional parts after the word `features`. For Go, the path of
   the module: `lidra add go github.com/gosimple/slug`. For C:
   `lidra add c sqlite3 from system`, or `lidra add c miniz 3.0 from "https://..."`. A `.h`,
   `.c`, `.py`, `.java`, `.rs` or `.go` file beside the program, JavaScript's `node:` modules, and Go's,
   Python's and Java's own packages, such as `net/url`, `json` and `java.time`, need no line there.
   A JavaScript file beside the program is `from js "./mine.js"`, with the dot.
2. `lidra guide js slugify` lists what it offers, in Lidra's types. A name after it shows one.
3. `import slugify from js "slugify"`. Names are written Lidra's way: `readFile`
   is `read_file`.
4. `lidra check` writes the types into `typings/`, and asks where a library does not say them.
   Copy the line it suggests, and read the library's own words before choosing.

- **Every call can fail**, with `JSError`, `PythonError`, `JavaError`, `RustError`, `GoError` or `CError`. All have `library`, `name`, `code`
  and `message`.
- **What it may reach** stands under the import: `access Files`, `access Network` or
  `access Programs`. Without one it reaches none of them.
- **The page and the browser** need `access Browser`: `import confetti from js "canvas-confetti"`, or
  `from js "browser:navigator"` for what the browser itself has. It runs on the page, and needs a `system.Screen`.
- **An error with a meaning** gets a name of the program's own: `error ENOENT as NoSuchFile`.
- **A crash** of a library ends the call, not the program. `unsafe "reason"` under a C, Rust or Go import
  gives that up for speed. Do so only when asked to.
- **A function that C would call back**, and one with any number of inputs, cannot be
  called. Write a small `.c` file beside the program that does it, and import that.
- **A Python package** can have several modules. Lidra finds the one with the name, or
  asks: `import open from python "Pillow" module "PIL.Image"`. `lidra guide python Pillow/PIL.Image`
  lists one module. An input with a default is given by its name: `slugify("Hi you", separator: "_")`.
  `len(x)`, `x[i]` and `for it in x` are `try x.count()`, `try x.item(i)` and `try x.items()`.
- **A Java library** is imported by its classes: `import Jsoup from java "org.jsoup:jsoup"`,
  then `try Jsoup.parse(page)`. A class is made with `try ArrayDeque()`, and a class's constant is
  `try Tools.limit()`. `toString` is `to_text`. What a program holds is closed by itself. A value
  that may be `null` needs `Option` in its line in `typings/`, and the error says so.
  A Kotlin library may need the package that ends in `-jvm`.
- **A function with several forms** is written in the form that the call uses. For a second form
  the checker shows a line with a name of its own: `fn size_of_text "size"(it: Text) -> Text`.
- **A Rust type** keeps its functions: `const version = try Version.parse("1.2.3")`, then
  `try version.major()`. A function with `async` is called like any other. One that
  takes any type at all cannot be called. Write a small `.rs` file beside the program that does it. It can use the crates in
  `project.lid`: `import size_of from rust "web.rs"`.
- **A Go type** keeps its functions too. A struct is made with its fields, and `set_name`
  changes one. All Go packages of a program share their values, and run together: where one
  has `access Network`, none is sealed. A generic function, or one that takes an interface, cannot be
  called. Write a small `.go` file beside the program, which starts with `package` and any name.
- **A function of the program** can be given where the shape has `fn(A) -> B`:
  `try names.replace_all_string_func(src: line, repl: fn(name) { name.uppercase() })`. If it fails,
  the call fails with that same error. What it was given ends when it returns. A Rust function that takes
  a trait has a second form: `replace_all_with`.
- **As WebAssembly** (`--page`, `--wasm`), C, Rust and Go libraries go inside the program. JavaScript
  ones run in the browser with `--page`, and are compiled with `--wasm`, where some calls fail: test them with
  `lidra test file.lid --wasm`. Python and Java ones cannot go. `lidra check` names the import that is in the way.
- **`Any`** is a type that nobody could tell. `lidra typings` lists what is not sure, and
  `lidra guide typings` shows how to settle it.

A C library's types leave more open, so its lines say more:

| Line in `typings/` | Means |
|---|---|
| `fails unless 0`, `fails if -1` | Which results are errors |
| `out db: Sqlite3` | Filled in by the call, and given back as its result |
| `type Sqlite3 freed by sqlite3_close` | What frees it. Nobody calls that by hand |
| `-> Text freed by free` | The program frees this text |
| `size = data.count`, `room = room` | How long an input is, and how much room there is |
| `callback = None`, `n = -1` | A value that every call gives |
