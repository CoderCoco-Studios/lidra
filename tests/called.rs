//! Libraries that other languages call: docs/intent/called.
#![cfg(unix)]

mod common;
use common::*;
use std::process::Command;

const PRICES: &str = include_str!("called/prices.lid");
const ORDERS: &str = include_str!("called/orders.lid");
const WIDE: &str = include_str!("called/wide.lid");

/// The folder's name for this system, as the package has it.
fn system() -> &'static str {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => "linux-x64",
        ("linux", _) => "linux-arm64",
        (_, "x86_64") => "darwin-x64",
        _ => "darwin-arm64",
    }
}

fn exported(folder: &Folder, file: &str, language: &str) {
    let ran = folder.lidra(&["export", file, language]);
    let wanted = format!("Wrote {}_{language}\nTried it in {} with ", file.trim_end_matches(".lid"), match language { "js" => "Node", "python" => "Python", "java" => "Java", "rust" => "Rust", "go" => "Go", _ => "C" });
    assert!(ran.code == 0 && ran.out.starts_with(&wanted), "{}{}", ran.out, ran.err);
}

/// Builds a C program with GCC, so without Clang, and runs it.
fn with_c(folder: &Folder, code: &str, how: &[&str]) -> Ran {
    folder.write("main.c", code);
    let built = ran(Command::new("gcc").current_dir(&folder.0).args(["-std=c11", "-O1", "-Wall", "-Wextra", "-Werror", "-D_GNU_SOURCE", "-o", "main", "main.c"]).args(how).args(["-lm", "-lpthread"]));
    assert_eq!((built.code, built.err.as_str()), (0, ""));
    ran(Command::new(folder.0.join("main")).current_dir(&folder.0))
}

const PRICES_SAYS: &str = "\
total: worked
6.75 4
no code: No offer has the code OLD. [OLD]
not a number: what it was given is not a Decimal such as 2.50, of at most 34 digits [bug]
not a text: what it was given is not UTF-8 text [bug]
twice: worked
too big: prices.lid:44:50: n * times is too big for an Int
  goal Prices: Work out what an order costs. [bug]
deep: worked
9999
too deep: prices.lid:46:21: deep calls itself more than 10,000 calls deep. Use a loop
  goal Prices: Work out what an order costs. [bug]
keep: worked
1 of 2: Tea \u{1f375}
fine: worked
spoiled: It is 3 days too old. [Milk 3]
a bug of its own: nobody looked [bug]
oldest: worked
Milk, at most 100, 2.5
none: worked
1
0 20
0 no price
0 It is 5 days too old.
stuck: prices.lid:82:3: every task is waiting on a queue, so none can go on
  waiting at prices.lid:82:3: never.put(2)
  goal Prices: Work out what an order costs. [bug]
wrong: 0
more memory: 0
signals: 0
";

// @spec CALLED-001, CALLED-002, CALLED-020, CALLED-025, CALLED-040, CALLED-042, CALLED-043, CALLED-044, CALLED-060, CALLED-062, CALLED-070, CALLED-071, CALLED-072
#[test]
fn a_c_program_calls_a_library() {
    let folder = Folder::with("prices.lid", PRICES);
    exported(&folder, "prices.lid", "c");
    assert_eq!(names(&folder.0.join("prices_c")), [system(), "prices.h"]);
    let place = format!("prices_c/{}", system());
    let (search, loads) = (format!("-L{place}"), format!("-Wl,-rpath,{}/{place}", folder.0.display()));
    let linked = with_c(&folder, include_str!("called/prices.c"), &["-Iprices_c", &format!("{place}/libprices.a")]);
    assert_eq!((linked.out.as_str(), linked.err.as_str(), linked.code), (PRICES_SAYS, "", 0));
    let loaded = with_c(&folder, include_str!("called/prices.c"), &["-Iprices_c", &search, "-lprices", &loads]);
    assert_eq!((loaded.out.as_str(), loaded.err.as_str(), loaded.code), (PRICES_SAYS, "", 0));
}

const ORDERS_SAYS: &str = "\
save: worked
load: worked
2 Milk
outside: ../main.c could not be used: it is outside the folder shop. [1]
missing: There is no order two.txt. [4]
nothing: what it was given is not any Files to use [0]
wait: worked
4 3 1
before
Who is it?
> greet: worked
after Ann
mine: Bob
words: worked
3
other program: wc could not be run: only ls may be run here. [3]
fetch: worked
hello
other address: http://127.0.0.2/ could not be used: only http://127.0.0.1/ may be reached here. [2]
setting: worked
corner 0
dice: worked
1
wrong: 0
signals: 0
";

// @spec CALLED-050, CALLED-060, CALLED-070, CALLED-072
#[test]
fn a_c_program_hands_over_access() {
    let folder = Folder::with("orders.lid", ORDERS);
    exported(&folder, "orders.lid", "c");
    folder.write("typed.txt", "Ann\nBob\n");
    let code = format!("{}\n", include_str!("called/orders.c")).replace("  own = pthread_self();\n", "  own = pthread_self();\n  if (!freopen(\"typed.txt\", \"r\", stdin)) return 1;\n");
    let ran = with_c(&folder, &code, &["-Iorders_c", &format!("orders_c/{}/liborders.a", system())]);
    assert_eq!((ran.out.as_str(), ran.err.as_str(), ran.code), (ORDERS_SAYS, "", 0));
}

// A program with a `dlopen` that finds nothing stands for a system without libcurl.
// @spec CALLED-055
#[test]
fn without_libcurl_a_call_says_so() {
    let folder = Folder::with("orders.lid", ORDERS);
    exported(&folder, "orders.lid", "c");
    let code = "#include \"orders.h\"\n#include <stdio.h>\nvoid *dlopen(const char *name, int how) { (void)name, (void)how; return 0; }\nint main(void) {\n  orders_text *said;\n  for (int i = 0; i < 2; i++) {\n    orders_error *error = orders_fetch(orders_text_of(\"http://localhost/\"), orders_network_all(), &said);\n    puts(error->message);\n    orders_free(error);\n  }\n}\n";
    let ran = with_c(&folder, code, &["-Iorders_c", &format!("orders_c/{}/liborders.a", system())]);
    let says = "this library reaches the network through libcurl, which is not on this system\n";
    assert_eq!((ran.out, ran.code), (says.repeat(2), 0));
}

// @spec CALLED-020
#[test]
fn a_cpp_program_reads_the_header() {
    if Command::new("g++").arg("--version").output().is_err() {
        eprintln!("There is no C++ here, so the header is not tried in it.");
        return;
    }
    let folder = Folder::with("orders.lid", ORDERS);
    folder.write("wide.lid", WIDE);
    exported(&folder, "orders.lid", "c");
    exported(&folder, "wide.lid", "c");
    folder.write("main.cpp", "#include \"orders.h\"\n#include \"wide.h\"\n#include <cstdio>\nint main() {\n  bool fine;\n  if (orders_dice(orders_random_all(), &fine)) return 1;\n  std::puts(fine ? \"fine\" : \"not\");\n}\n");
    let built = ran(Command::new("g++").current_dir(&folder.0).args(["-Wall", "-Wextra", "-Werror", "-Iorders_c", "-Iwide_c", "-o", "main", "main.cpp"]).arg(format!("orders_c/{}/liborders.a", system())).args(["-lm", "-lpthread"]));
    assert_eq!((built.err.as_str(), built.code), ("", 0));
    assert_eq!(ran(&mut Command::new(folder.0.join("main"))).out, "fine\n");
}

// @spec CALLED-023, CALLED-030, CALLED-031, CALLED-032
#[test]
fn every_kind_of_value_reaches_c_and_comes_back() {
    let folder = Folder::with("wide.lid", WIDE);
    exported(&folder, "wide.lid", "c");
    let ran = with_c(&folder, include_str!("called/wide.c"), &["-Iwide_c", "-fsanitize=address,undefined", &format!("wide_c/{}/libwide.a", system())]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("1 An address has an @ in it.\n1 A span ends after it starts.\n1 what it was given is not one of the 3 cases of Color\n1 what it was given is not a Set with each value once\nann@x.org\n9 2 -1 41 Bo\"b\n", ""));
}

/// Runs a program in Node that has these packages, each by its name.
fn with_js(folder: &Folder, code: &str, packages: &[&str]) -> Ran {
    folder.write("main.mjs", code);
    let _ = std::fs::create_dir(folder.0.join("node_modules"));
    for name in packages {
        let _ = std::os::unix::fs::symlink(folder.0.join(format!("{name}_js")), folder.0.join("node_modules").join(name));
    }
    folder.write("typed.txt", "Ann\n");
    let typed = std::fs::File::open(folder.0.join("typed.txt")).unwrap();
    ran(Command::new("node").current_dir(&folder.0).args(["--expose-gc", "main.mjs"]).stdin(typed))
}

// @spec CALLED-004, CALLED-022, CALLED-050, CALLED-051, CALLED-061, CALLED-062
#[test]
fn a_javascript_program_hands_over_access() {
    let folder = Folder::with("orders.lid", ORDERS);
    exported(&folder, "orders.lid", "js");
    assert_eq!(names(&folder.0.join("orders_js")), ["README.md", "index.d.ts", "library.js", "lidra.js", system(), "native.js", "node.js", "package.json"]);
    let ran = with_js(&folder, include_str!("called/orders.mjs"), &["orders"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("Who is it?\n> all is well\n", ""));
}

// A library that gets or loses a function with access changes what its package holds.
// @spec CALLED-003, CALLED-004, CALLED-005, CALLED-006
#[test]
fn a_package_holds_what_its_library_needs() {
    let folder = Folder::with("orders.lid", ORDERS);
    folder.write("packages.lid", "packages for Orders\n  exports js \"orders\"\n");
    let ran = folder.lidra(&["check", "orders.lid"]);
    assert!(ran.out.ends_with("exports js: yes, for Node only, because save is given Files (orders.lid:7).\n"), "{}{}", ran.out, ran.err);
    exported(&folder, "orders.lid", "js");
    let other = folder.0.join("orders_js/plan9-mips");
    std::fs::create_dir(&other).unwrap();
    for file in ["made.txt", "library.node"] {
        std::fs::copy(folder.0.join("orders_js").join(system()).join(file), other.join(file)).unwrap();
    }
    let again = folder.lidra(&["export", "orders.lid", "js"]);
    assert_eq!(again.out, "Wrote orders_js\nTried it in Node with 21 values of its types.\n");
    folder.write("orders.lid", ORDERS.replace("n + 1", "n + 2"));
    let again = folder.lidra(&["export", "orders.lid", "js"]);
    assert!(again.out.contains("\nIts folder plan9-mips holds another version of the library. Run lidra export on that system again.\n"), "{}", again.out);
    let plain = "goal Orders \"Keep the orders of a shop.\"\n\nmodule Orders for Orders\n\nexport fn plain(n: Int) -> Int { n + 1 }\n";
    folder.write("orders.lid", plain);
    exported(&folder, "orders.lid", "js");
    assert_eq!(names(&folder.0.join("orders_js")), ["README.md", "index.d.ts", "index.js", "library.js", "library.wasm", "lidra.js", "node.js", "package.json", "wasm.js"]);
}

// @spec CALLED-003, CALLED-020, CALLED-021, CALLED-025, CALLED-032, CALLED-033, CALLED-040, CALLED-042, CALLED-043, CALLED-044, CALLED-060, CALLED-061, CALLED-062
#[test]
fn a_javascript_program_calls_a_library() {
    let folder = Folder::with("prices.lid", PRICES);
    exported(&folder, "prices.lid", "js");
    let ran = with_js(&folder, include_str!("called/prices.mjs"), &["prices"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("all is well\n", ""));
}

// @spec CALLED-023, CALLED-030, CALLED-031, CALLED-034, CALLED-073
#[test]
fn every_kind_of_value_reaches_javascript_and_comes_back() {
    let folder = Folder::with("wide.lid", WIDE);
    folder.write("prices.lid", PRICES);
    exported(&folder, "wide.lid", "js");
    exported(&folder, "prices.lid", "js");
    let code = format!("import {{ total }} from \"prices\";\ntotal({{ lines: [] }});\n{}", include_str!("called/wide.mjs"));
    let ran = with_js(&folder, &code, &["wide", "prices"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("all is well\n", ""));
}

// @spec CALLED-023
#[test]
fn typescript_reads_the_types() {
    if Command::new("tsc").arg("--version").output().is_err() {
        eprintln!("There is no TypeScript here, so its types are not tried.");
        return;
    }
    let folder = Folder::with("wide.lid", WIDE);
    folder.write("prices.lid", PRICES);
    exported(&folder, "wide.lid", "js");
    folder.write("orders.lid", ORDERS);
    exported(&folder, "prices.lid", "js");
    exported(&folder, "orders.lid", "js");
    with_js(&folder, "", &["wide", "prices", "orders"]);
    folder.write("types.ts", include_str!("called/types.ts"));
    let ran = ran(Command::new("tsc").current_dir(&folder.0).args(["--noEmit", "--strict", "--target", "es2022", "--module", "nodenext", "types.ts"]));
    assert_eq!((ran.out.as_str(), ran.code), ("", 0));
}

// A browser loads the library with `fetch`, which here reads the same file.
// @spec CALLED-003
#[test]
fn a_page_loads_the_library() {
    let folder = Folder::with("prices.lid", PRICES);
    exported(&folder, "prices.lid", "js");
    let code = "import { readFileSync } from \"node:fs\";\nglobalThis.fetch = async (url) => new Response(readFileSync(url));\nconst { total } = await import(\"./prices_js/index.js\");\nconsole.log(total({ lines: [{ name: \"Tea\", price: \"2.50\", count: 3 }], code: \"TEN\" }));\n";
    let ran = with_js(&folder, code, &[]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("6.75\n", ""));
}

/// Installs packages where nothing else is, and runs a program with them.
fn with_python(folder: &Folder, code: &str, packages: &[&str]) -> Ran {
    folder.write("main.py", code);
    let own = folder.0.join("venv");
    if !own.is_dir() {
        let made = ran(Command::new("python3").args(["-m", "venv"]).arg(&own));
        assert_eq!((made.err.as_str(), made.code), ("", 0));
    }
    let wheels = packages.iter().map(|name| folder.0.join(format!("{name}_python"))).map(|home| home.join(&names(&home)[1]));
    let put = ran(Command::new(own.join("bin/pip")).args(["install", "--quiet", "--no-index", "--disable-pip-version-check"]).args(wheels));
    assert_eq!((put.err.as_str(), put.code), ("", 0));
    folder.write("typed.txt", "Ann\n");
    let typed = std::fs::File::open(folder.0.join("typed.txt")).unwrap();
    ran(Command::new(own.join("bin/python")).current_dir(&folder.0).env_remove("JAVA_TOOL_OPTIONS").env_remove("_JAVA_OPTIONS").args(["-I", "main.py"]).stdin(typed))
}

// @spec CALLED-020, CALLED-021, CALLED-025, CALLED-032, CALLED-033, CALLED-040, CALLED-042, CALLED-043, CALLED-044, CALLED-060, CALLED-061, CALLED-062, CALLED-070, CALLED-071
#[test]
fn a_python_program_calls_a_library() {
    let folder = Folder::with("prices.lid", PRICES);
    exported(&folder, "prices.lid", "python");
    let ran = with_python(&folder, include_str!("called/prices.py"), &["prices"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("all is well\n", ""));
}

// @spec CALLED-050, CALLED-051, CALLED-052
#[test]
fn a_python_program_hands_over_access() {
    let folder = Folder::with("orders.lid", ORDERS);
    exported(&folder, "orders.lid", "python");
    let ran = with_python(&folder, include_str!("called/orders.py"), &["orders"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("Who is it?\n> all is well\n", ""));
}

// @spec CALLED-023, CALLED-030, CALLED-031, CALLED-034, CALLED-073
#[test]
fn every_kind_of_value_reaches_python_and_comes_back() {
    let folder = Folder::with("wide.lid", WIDE);
    folder.write("prices.lid", PRICES);
    exported(&folder, "wide.lid", "python");
    exported(&folder, "prices.lid", "python");
    let code = format!("import prices\nprices.total(prices.Order(lines=[]))\n{}", include_str!("called/wide.py"));
    let ran = with_python(&folder, &code, &["wide", "prices"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("all is well\n", ""));
}

// @spec CALLED-023
#[test]
fn mypy_reads_the_hints() {
    if Command::new("mypy").arg("--version").output().is_err() {
        eprintln!("There is no mypy here, so the type hints are not tried.");
        return;
    }
    let folder = Folder::with("wide.lid", WIDE);
    folder.write("prices.lid", PRICES);
    folder.write("orders.lid", ORDERS);
    let all = ["wide", "prices", "orders"];
    all.iter().for_each(|name| exported(&folder, &format!("{name}.lid"), "python"));
    with_python(&folder, "", &all);
    folder.write("main.py", include_str!("called/types.py"));
    let mypy = |more: &[&str], at: &std::path::Path| {
        let ran = ran(Command::new("mypy").current_dir(at).args(["--strict", "--python-executable"]).arg(folder.0.join("venv/bin/python")).args(more));
        assert_eq!((ran.err.as_str(), ran.code), ("", 0), "{}", ran.out);
    };
    mypy(&["main.py"], &folder.0);
    let inside = std::fs::read_dir(folder.0.join("venv/lib")).unwrap().next().unwrap().unwrap().path().join("site-packages");
    mypy(&["-p", "wide", "-p", "prices", "-p", "orders"], &inside);
}

// @spec CALLED-006, CALLED-007, CALLED-009
#[test]
fn a_wheel_has_its_name_its_version_and_its_system() {
    let folder = Folder::with("prices.lid", PRICES);
    folder.write("packages.lid", "packages for Prices\n  version 1.2.0-beta.1\n  exports python \"shop-prices\"\n");
    let home = folder.0.join("prices_python");
    exported(&folder, "prices.lid", "python");
    let wheel = names(&home)[1].clone();
    assert!(wheel.starts_with("shop_prices-1.2.0b1-py3-none-") && wheel.ends_with(".whl"), "{wheel}");
    let first = std::fs::read(home.join(&wheel)).unwrap();
    exported(&folder, "prices.lid", "python");
    assert!(std::fs::read(home.join(&wheel)).unwrap() == first, "the same library gives the same wheel");
    let ran = with_python(&folder, "import shop_prices\nfrom importlib.metadata import version\nprint(shop_prices.MOST_LINES, version(\"shop-prices\"))\n", &["prices"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("100 1.2.0b1\n", ""));
    // One for another system stays, and this system has one.
    std::fs::write(home.join("shop_prices-1.2.0b1-py3-none-win_arm64.whl"), &first).unwrap();
    folder.write("prices.lid", PRICES.replace("n * times", "times * n"));
    folder.write("packages.lid", "packages for Prices\n  version 1.2.0\n  exports python \"shop-prices\"\n");
    let again = folder.lidra(&["export", "prices.lid", "python"]);
    assert!(again.out.contains("\nIts file shop_prices-1.2.0b1-py3-none-win_arm64.whl holds another version of the library. Run lidra export on that system again.\n"), "{}{}", again.out, again.err);
    assert_eq!(names(&home).len(), 3);

    folder.write("prices.lid", PRICES.replace("export fn twice", "export fn many(_: Map<List<Int>, Text>) -> Int { 1 }\n\nexport fn twice"));
    let ran = folder.lidra(&["export", "prices.lid", "python"]);
    assert!(ran.code == 1 && plain(&ran.err).contains("44: many cannot go to Python, because a key of a Map<List<Int>, Text> cannot be a list, a map or a set there\n  instead: a list of records, each with the key and its value"), "{}", plain(&ran.err));
    folder.write("packages.lid", "packages for Prices\n  version 1.2.0-new\n  exports python\n");
    let ran = folder.lidra(&["check", "prices.lid"]);
    assert!(ran.code == 1 && plain(&ran.err).contains("a package for Python cannot have the version 1.2.0-new\n  instead: a version such as 1.2.0 or 1.2.0-beta.1"), "{}", plain(&ran.err));
}

/// Compiles a program with only the package's jar, and runs it with little memory.
fn with_java(folder: &Folder, code: &str, jars: &[&str]) -> Ran {
    folder.write("Main.java", code);
    let path = jars.iter().map(|jar| folder.0.join(jar).display().to_string()).chain([folder.0.display().to_string()]).collect::<Vec<_>>().join(":");
    let java = |tool: &str| {
        let mut command = Command::new(tool);
        command.current_dir(&folder.0).env_remove("JAVA_TOOL_OPTIONS").env_remove("_JAVA_OPTIONS").env("SHOP", "corner").arg("-cp").arg(&path);
        command
    };
    let built = ran(java("javac").args(["-encoding", "UTF-8", "Main.java"]));
    assert_eq!((built.err.as_str(), built.code), ("", 0));
    folder.write("typed.txt", "Ann\n");
    let typed = std::fs::File::open(folder.0.join("typed.txt")).unwrap();
    ran(java("java").args(["-Xms64m", "-Xmx64m", "-XX:+AlwaysPreTouch", "-Dstdout.encoding=UTF-8", "Main"]).stdin(typed))
}

// @spec CALLED-020, CALLED-025, CALLED-032, CALLED-040, CALLED-042, CALLED-043, CALLED-044, CALLED-060, CALLED-061, CALLED-062, CALLED-070, CALLED-071
#[test]
fn a_java_program_calls_a_library() {
    let folder = Folder::with("prices.lid", PRICES);
    exported(&folder, "prices.lid", "java");
    let ran = with_java(&folder, include_str!("called/prices.java"), &["prices_java/prices-0.1.0.jar"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("all is well\n", ""));
}

// @spec CALLED-050
#[test]
fn a_java_program_hands_over_access() {
    let folder = Folder::with("orders.lid", ORDERS);
    exported(&folder, "orders.lid", "java");
    let ran = with_java(&folder, include_str!("called/orders.java"), &["orders_java/orders-0.1.0.jar"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("Who is it?\n> all is well\n", ""));
}

// @spec CALLED-023, CALLED-030, CALLED-031, CALLED-034, CALLED-073
#[test]
fn every_kind_of_value_reaches_java_and_comes_back() {
    let folder = Folder::with("wide.lid", WIDE);
    folder.write("prices.lid", PRICES);
    exported(&folder, "wide.lid", "java");
    exported(&folder, "prices.lid", "java");
    let code = include_str!("called/wide.java").replace("        All all = ", "        prices.Prices.total(new prices.Order(List.of(), null));\n        All all = ");
    let ran = with_java(&folder, &code, &["wide_java/wide-0.1.0.jar", "prices_java/prices-0.1.0.jar"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("all is well\n", ""));
}

// @spec CALLED-006, CALLED-007, CALLED-009, CALLED-022
#[test]
fn a_jar_has_its_name_its_reasons_and_its_systems() {
    let folder = Folder::with("prices.lid", PRICES);
    folder.write("packages.lid", "packages for Prices\n  version 1.2.0\n  exports java \"com.example:shop-prices\"\n");
    exported(&folder, "prices.lid", "java");
    let home = folder.0.join("prices_java");
    assert_eq!(names(&home), ["README.md", system(), "shop-prices-1.2.0-sources.jar", "shop-prices-1.2.0.jar"]);
    let ran = with_java(&folder, "import com.example.shop_prices.*;\npublic class Main {\n  public static void main(String[] words) {\n    System.out.println(Prices.twice(4));\n  }\n}\n", &["prices_java/shop-prices-1.2.0.jar"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("8\n", ""));
    // No file in it is compressed.
    let holds = |jar: &str, what: &str| String::from_utf8_lossy(&std::fs::read(home.join(jar)).unwrap()).contains(what);
    assert!(holds("shop-prices-1.2.0-sources.jar", "     * <p>rule never_negative: A total is never below zero.\n     * @throws NoSuchCode No offer has the code {code}.\n     */\n    public static BigDecimal total(Order order) throws NoSuchCode {\n"));
    assert!(holds("shop-prices-1.2.0.jar", "<artifactId>shop-prices</artifactId>"));

    // The library of another system comes along in the jar while it is of this version.
    let other = home.join("plan9-mips");
    std::fs::create_dir(&other).unwrap();
    for file in ["made.txt", "library"] {
        std::fs::copy(home.join(system()).join(file), other.join(file)).unwrap();
    }
    exported(&folder, "prices.lid", "java");
    assert!(holds("shop-prices-1.2.0.jar", "com/example/shop_prices/plan9-mips/library"));
    folder.write("prices.lid", PRICES.replace("n * times", "times * n"));
    let again = folder.lidra(&["export", "prices.lid", "java"]);
    assert!(again.out.contains("\nIts folder plan9-mips holds another version of the library."), "{}{}", again.out, again.err);
    assert!(!holds("shop-prices-1.2.0.jar", "plan9-mips"));

    folder.write("prices.lid", PRICES.replace("export fn twice", "export fn many(_: Set<Bytes>) -> Int { 1 }\n\nexport fn twice"));
    let ran = folder.lidra(&["export", "prices.lid", "java"]);
    assert!(ran.code == 1 && plain(&ran.err).contains("44: many cannot go to Java, because a value of a Set<Bytes> cannot be Bytes there\n  instead: a list"), "{}", plain(&ran.err));
}

/// Builds a program with crates that stand beside it, and runs it. No warning is let pass.
fn with_rust(folder: &Folder, code: &str, crates: &[&str]) -> Ran {
    let _ = std::fs::create_dir(folder.0.join("src"));
    folder.write("src/main.rs", code);
    let crates: String = crates.iter().map(|name| format!("{name} = {{ path = \"{}_rust\" }}\n", if name.contains('-') { "prices" } else { name })).collect();
    folder.write("Cargo.toml", format!("[package]\nname = \"main\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n{crates}"));
    let built = ran(Command::new("cargo").current_dir(&folder.0).env("RUSTFLAGS", "-Dwarnings").args(["build", "--quiet", "--offline", "--target-dir", "target"]));
    assert_eq!((built.err.as_str(), built.code), ("", 0));
    folder.write("typed.txt", "Ann\n");
    let typed = std::fs::File::open(folder.0.join("typed.txt")).unwrap();
    ran(Command::new(folder.0.join("target/debug/main")).current_dir(&folder.0).stdin(typed))
}

// @spec CALLED-020, CALLED-025, CALLED-040, CALLED-042, CALLED-043, CALLED-044, CALLED-060, CALLED-061, CALLED-062, CALLED-070, CALLED-071
#[test]
fn a_rust_program_calls_a_library() {
    let folder = Folder::with("prices.lid", PRICES);
    exported(&folder, "prices.lid", "rust");
    let ran = with_rust(&folder, include_str!("called/prices.rs"), &["prices"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("all is well\n", ""));
}

// @spec CALLED-041, CALLED-050
#[test]
fn a_rust_program_hands_over_access() {
    let folder = Folder::with("orders.lid", ORDERS);
    exported(&folder, "orders.lid", "rust");
    let ran = with_rust(&folder, include_str!("called/orders.rs"), &["orders"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("Who is it?\n> all is well\n", ""));
}

// @spec CALLED-023, CALLED-030, CALLED-031, CALLED-034, CALLED-073
#[test]
fn every_kind_of_value_reaches_rust_and_comes_back() {
    let folder = Folder::with("wide.lid", WIDE);
    folder.write("prices.lid", PRICES);
    exported(&folder, "wide.lid", "rust");
    exported(&folder, "prices.lid", "rust");
    let code = include_str!("called/wide.rs").replace("    let ann = ", "    prices::total(&prices::Order { lines: vec![], code: None })?;\n    let ann = ");
    let ran = with_rust(&folder, &code, &["wide", "prices"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("all is well\n", ""));
}

// @spec CALLED-006, CALLED-007, CALLED-022
#[test]
fn a_crate_has_its_name_and_its_reasons() {
    let folder = Folder::with("prices.lid", PRICES);
    folder.write("packages.lid", "packages for Prices\n  version 1.2.0\n  exports rust \"shop-prices\"\n");
    exported(&folder, "prices.lid", "rust");
    let home = folder.0.join("prices_rust");
    let library = names(&home.join(system()));
    let ran = with_rust(&folder, "fn main() {\n    println!(\"{}\", shop_prices::twice(4, None));\n}\n", &["shop-prices"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("8\n", ""));
    let code = std::fs::read_to_string(home.join("src/lib.rs")).unwrap();
    assert!(code.contains("/// Work out what an order costs.\n///\n/// rule never\\_negative: A total is never below zero.\n///\n/// # Result\n///\n/// a Decimal such as 2.50\n///\n/// # Errors\n///\n/// - [`NoSuchCode`]: No offer has the code {code}.\n#[track_caller]\npub fn total(order: &Order) -> Result<String, NoSuchCode> {\n"), "{code}");
    folder.write("prices.lid", PRICES.replace("n * times", "times * n"));
    exported(&folder, "prices.lid", "rust");
    let again = names(&home.join(system()));
    assert!(again.len() == 2 && again != library, "{again:?}");
}

/// Builds a program with modules that stand beside it, and runs it. Go's own check of code
/// has nothing to say.
fn with_go(folder: &Folder, code: &str, modules: &[(&str, &str)]) -> Ran {
    folder.write("main.go", code);
    let modules: String = modules.iter().map(|(name, at)| format!("require {name} v1.0.0\n\nreplace {name} => ./{at}\n\n")).collect();
    folder.write("go.mod", format!("module main\n\ngo 1.21\n\n{modules}"));
    for words in [&["vet", "./..."][..], &["build", "-o", "main", "."]] {
        let built = ran(Command::new("go").current_dir(&folder.0).env("GOFLAGS", "-mod=mod").env("GOPROXY", "off").args(words));
        assert_eq!((built.err.as_str(), built.code), ("", 0));
    }
    folder.write("typed.txt", "Ann\n");
    let typed = std::fs::File::open(folder.0.join("typed.txt")).unwrap();
    ran(Command::new(folder.0.join("main")).current_dir(&folder.0).stdin(typed))
}

// @spec CALLED-020, CALLED-025, CALLED-040, CALLED-042, CALLED-043, CALLED-044, CALLED-060, CALLED-061, CALLED-062, CALLED-070, CALLED-071
#[test]
fn a_go_program_calls_a_library() {
    let folder = Folder::with("prices.lid", PRICES);
    exported(&folder, "prices.lid", "go");
    let ran = with_go(&folder, include_str!("called/prices.go"), &[("prices", "prices_go")]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("all is well\n", ""));
}

// @spec CALLED-050
#[test]
fn a_go_program_hands_over_access() {
    let folder = Folder::with("orders.lid", ORDERS);
    exported(&folder, "orders.lid", "go");
    let ran = with_go(&folder, include_str!("called/orders.go"), &[("orders", "orders_go")]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("Who is it?\n> all is well\n", ""));
}

// @spec CALLED-023, CALLED-030, CALLED-031, CALLED-034, CALLED-073
#[test]
fn every_kind_of_value_reaches_go_and_comes_back() {
    let folder = Folder::with("wide.lid", WIDE);
    folder.write("prices.lid", PRICES);
    exported(&folder, "wide.lid", "go");
    exported(&folder, "prices.lid", "go");
    let code = include_str!("called/wide.go").replace("\t\"wide\"\n", "\t\"prices\"\n\t\"wide\"\n").replace("\tann := ", "\tprices.Twice(1, nil)\n\tann := ");
    let ran = with_go(&folder, &code, &[("wide", "wide_go"), ("prices", "prices_go")]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("all is well\n", ""));
    let formatted = ran_in(&folder, "gofmt", &["-l", "wide_go", "prices_go"]);
    assert_eq!((formatted.out.as_str(), formatted.err.as_str()), ("", ""));
}

fn ran_in(folder: &Folder, tool: &str, words: &[&str]) -> Ran {
    ran(Command::new(tool).current_dir(&folder.0).args(words))
}

// @spec CALLED-006, CALLED-007, CALLED-022
#[test]
fn a_module_has_its_name_and_its_reasons() {
    let folder = Folder::with("prices.lid", PRICES);
    let named = |version: &str, name: &str| folder.write("packages.lid", format!("packages for Prices\n  version {version}\n  exports go \"{name}\"\n"));
    named("2.1.0", "example.com/shop-prices");
    let checked = folder.lidra(&["check", "prices.lid"]);
    assert!(checked.err.contains("a package for Go of the version 2.1.0 has a name that ends in /v2"), "{}", checked.err);
    named("2.1.0", "example.com/shop-prices/v2");
    exported(&folder, "prices.lid", "go");
    let home = folder.0.join("prices_go");
    let code = "package main\n\nimport shopprices \"example.com/shop-prices/v2\"\n\nfunc main() {\n\tprintln(shopprices.Twice(4, nil))\n}\n";
    folder.write("main.go", code);
    folder.write("go.mod", "module main\n\ngo 1.21\n\nrequire example.com/shop-prices/v2 v2.1.0\n\nreplace example.com/shop-prices/v2 => ./prices_go\n");
    // What a program keeps of its modules has the library too.
    let kept = ran(Command::new("go").current_dir(&folder.0).env("GOPROXY", "off").args(["mod", "vendor"]));
    assert_eq!((kept.err.as_str(), kept.code), ("", 0));
    let eight = ran_in(&folder, "go", &["run", "."]);
    assert_eq!((eight.err.as_str(), eight.code), ("8\n", 0));
    let said = std::fs::read_to_string(home.join("shopprices.go")).unwrap();
    assert!(said.contains("// Work out what an order costs.\n//\n// rule never_negative: A total is never below zero.\n//\n// # Result\n//\n// a Decimal such as 2.50\n//\n// # Errors\n//\n//   - [NoSuchCode]: No offer has the code {code}.\nfunc Total(order Order) (string, error) {\n"), "{said}");

    // Another system's library stays, and is linked only where it is of the same version.
    let copied = home.join("other-arm64");
    std::fs::create_dir(&copied).unwrap();
    std::fs::copy(home.join(system()).join("made.txt"), copied.join("made.txt")).unwrap();
    exported(&folder, "prices.lid", "go");
    assert!(home.join("link_other_arm64.go").is_file());
    folder.write("prices.lid", PRICES.replace("n * times", "times * n"));
    let again = folder.lidra(&["export", "prices.lid", "go"]);
    assert!(again.out.contains("Its folder other-arm64 holds another version of the library."), "{}", again.out);
    assert!(!home.join("link_other_arm64.go").exists());
    // Go turns cgo off by itself for another processor.
    let refused = ran(Command::new("go").current_dir(&home).envs([("GOARCH", "mips64"), ("CGO_ENABLED", "0")]).args(["build", "."]));
    for says in ["this_package_has_no_library_for_this_system", "this_package_needs_cgo_and_a_C_compiler"] {
        assert!(refused.code != 0 && refused.err.contains(says), "{}", refused.err);
    }
}

// @spec CALLED-007, CALLED-010, CALLED-020
#[test]
fn names_that_a_language_has_itself_are_kept_apart() {
    let folder = Folder::with("time.lid", include_str!("called/time.lid"));
    for (language, says) in [("c", None), ("js", None), ("python", Some("import time_library")), ("java", None), ("rust", None), ("go", Some("time-library"))] {
        exported(&folder, "time.lid", language);
        let read_me = std::fs::read_to_string(folder.0.join(format!("time_{language}/README.md"))).unwrap_or_default();
        assert!(says.is_none_or(|says| read_me.contains(says)), "{read_me}");
    }
}

// @spec CALLED-073
#[test]
fn two_libraries_are_in_one_program() {
    let folder = Folder::with("prices.lid", PRICES);
    folder.write("wide.lid", WIDE);
    exported(&folder, "prices.lid", "c");
    exported(&folder, "wide.lid", "c");
    let code = "#include \"prices.h\"\n#include \"wide.h\"\n#include <stdio.h>\nint main(void) {\n  int64_t n;\n  wide_text *said;\n  if (prices_deep(9000, &n) || wide_mail(wide_text_of(\"a@b\"), &said)) return 1;\n  printf(\"%d %s\\n\", (int)n, said->at);\n  wide_free(said);\n}\n";
    let ran = with_c(&folder, code, &["-Iprices_c", "-Iwide_c", &format!("prices_c/{}/libprices.a", system()), &format!("wide_c/{}/libwide.a", system())]);
    assert_eq!((ran.out.as_str(), ran.code), ("9000 a@b\n", 0));
}

const PACKS: &str = include_str!("called/packs.lid");

/// A library that needs two C libraries, one of which reads files.
fn packs() -> Folder {
    let folder = Folder::with("packs.lid", PACKS);
    folder.write("box.h", include_str!("called/box.h"));
    folder.write("box.c", include_str!("called/box.c"));
    folder.write("file.h", "long file_size(const char *name);\n");
    folder.write("file.c", "#include <stdio.h>\nlong file_size(const char *name) { FILE *file = fopen(name, \"rb\"); if (!file) return -1; fseek(file, 0, SEEK_END); long size = ftell(file); fclose(file); return size; }\n");
    std::fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/box.h.c.types.lid", include_str!("called/box.types.lid"));
    folder.write("typings/file.h.c.types.lid", "typings for c \"file.h\"\n\nfn file_size(name: Text) -> Int\n");
    folder
}

const PACKS_SAYS: &str = "\
words: worked
it is 42
fits: worked
4, 0 open
too big: packs.lid:14:17: It is too big.
  goal Packs: Say how much fits in a box. [bug]
0 open
inside itself: worked
6, 0 open
broken: box.h reached outside its memory while it ran crash
endless: box.h called itself without end while it ran deep
after: worked
size of: worked
171
wrong: 0, 0 open
more memory: 0
more: worked
1, 0 open
signals: 0
";

// @spec CARRIED-001, CARRIED-005, CARRIED-006, CALLED-024, CALLED-043, CALLED-044, CALLED-062, CALLED-070, CALLED-072, CALLED-073
#[test]
fn a_package_brings_c_libraries_along() {
    let folder = packs();
    folder.write("more.lid", "goal More \"Fill a box.\"\n\nmodule More for More\n\nimport box_new, box_size, boxes from c \"box.h\" for More\n\nexport fn filled() -> Int32 fails CError {\n  const it = try box_new(3)\n  const all = try boxes()\n  if (try box_size(it)) != 3 { bug \"It is another.\" }\n  all\n}\n");
    exported(&folder, "packs.lid", "c");
    exported(&folder, "more.lid", "c");
    let header = std::fs::read_to_string(folder.0.join("packs_c/packs.h")).unwrap();
    for says in ["It uses box.h for C, which may reach nothing outside it.\n", "It uses file.h for C, which may reach Files. */", "PACKS_C_ERROR: A library that this one uses failed, and said why. */"] {
        assert!(header.contains(says), "{header}");
    }
    let ran = with_c(&folder, include_str!("called/packs.c"), &["-DMORE", "-Ipacks_c", "-Imore_c", &format!("packs_c/{}/libpacks.a", system()), &format!("more_c/{}/libmore.a", system())]);
    assert_eq!((ran.out.as_str(), ran.err.as_str(), ran.code), (PACKS_SAYS, "", 0));
}

// @spec CARRIED-001
#[test]
fn a_package_brings_a_c_library_along_that_nothing_guards() {
    let folder = packs();
    let code = PACKS.replace("import box_new, box_size, boxes, text_of, crash, deep from c \"box.h\" for Packs\n", "import box_new, box_size, boxes, text_of from c \"box.h\" for Packs\n  unsafe \"It is tried.\"\n");
    folder.write("packs.lid", code.replace("try crash()", "const _ = try boxes()").replace("try deep(1)", "try boxes()"));
    exported(&folder, "packs.lid", "c");
    let ran = with_c(&folder, include_str!("called/packs.c"), &["-Ipacks_c", &format!("packs_c/{}/libpacks.a", system())]);
    assert!(ran.out.ends_with("\nbroken: worked\nendless: worked\nafter: worked\nsize of: worked\n171\nwrong: 0, 0 open\nmore memory: 0\nsignals: 0\n"), "{}{}", ran.out, ran.err);
}

// @spec CALLED-003, CALLED-004, CALLED-005, CARRIED-001, CALLED-051
#[test]
fn a_javascript_package_brings_c_libraries_along() {
    let folder = packs();
    let says = "it is 3 171\n9 0\nLidraBug packs.lid:14:17: It is too big. 0\nCError box.h reached outside its memory while it ran crash 0\nCError box.h called itself without end while it ran deep 0\nTypeError mine 0\n";
    let of = "export fn size_of(name: Text) -> Int fails CError { try file_size(name) }\n";
    folder.write("packages.lid", "packages for Packs\n  exports js \"packs\"\n");
    let ran = folder.lidra(&["check", "packs.lid"]);
    assert!(ran.out.ends_with("exports js: yes, for Node only, because size_of uses file.h, which may reach Files (packs.lid:25).\n"), "{}{}", ran.out, ran.err);
    exported(&folder, "packs.lid", "js");
    let ran = with_js(&folder, include_str!("called/packs.mjs"), &["packs"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), (says, ""));
    assert!(!folder.0.join("packs_js/library.wasm").exists());

    folder.write("packs.lid", PACKS.replace(of, "export fn size_of(_: Text) -> Int { 171 }\n").replace("import file_size from c \"file.h\" for Packs\n  access Files\n", ""));
    exported(&folder, "packs.lid", "js");
    let ran = with_js(&folder, include_str!("called/packs.mjs"), &["packs"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), (says.replace(":14:", ":12:").as_str(), ""));
    assert!(folder.0.join("packs_js/library.wasm").exists());
}

const WORDS_SAYS: &str = "['bcd', 'ef']\n['a!', 'c!']\nUnnamed There is no name for b.\nKeyError 'mine'\nwrong: [] more memory: False\n";

/// Tries a package that brings a library along which runs functions it is given.
fn brings(language: &str, name: &str, error: &str, files: &[(&str, &str)]) {
    let folder = Folder::new();
    std::fs::create_dir_all(folder.0.join("list/src")).unwrap();
    for (name, what) in files {
        folder.write(&format!("list/{name}"), what);
    }
    folder.write("packages.lid", format!("packages for Words\n  {language} \"{name}\" 0.1.0 from \"list\"\n"));
    folder.write("words.lid", format!("goal Words \"Pick words.\"\n\nmodule Words for Words\n\nimport picked, renamed from {language} \"{name}\" for Words\n\nexport error Unnamed(word: Text) \"There is no name for {{word}}.\"\n\nexport fn chosen(all: List<Text>, keep: fn(Text) -> Bool) -> List<Text> fails {error} {{\n  try picked(all: all, keep: keep)\n}}\n\nexport fn named(all: List<Text>, by: fn(Text) -> Text fails Unnamed) -> List<Text> fails {error}, Unnamed {{\n  try renamed(all: all, by: by)\n}}\n"));
    let checked = folder.lidra(&["check", "words.lid"]);
    assert_eq!(checked.code, 0, "{}{}", checked.out, checked.err);
    exported(&folder, "words.lid", "python");
    let ran = with_python(&folder, include_str!("called/words.py"), &["words"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), (WORDS_SAYS, ""));
}

// @spec CARRIED-001, CALLED-043, CALLED-044, CALLED-061, CALLED-062
#[test]
fn a_package_brings_a_rust_library_along() {
    let code = "use std::error::Error;

pub fn picked<F: Fn(&str) -> bool>(all: Vec<String>, keep: F) -> Vec<String> { all.into_iter().filter(|one| keep(one)).collect() }
pub fn renamed(all: Vec<String>, by: impl Fn(&str) -> Result<String, Box<dyn Error>>) -> Result<Vec<String>, Box<dyn Error>> { all.iter().map(|one| by(one)).collect() }
";
    brings("rust", "list", "RustError", &[("Cargo.toml", "[package]\nname = \"list\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"), ("src/lib.rs", code)]);
}

// @spec CARRIED-001, CALLED-043, CALLED-044, CALLED-061, CALLED-062
#[test]
fn a_package_brings_a_go_library_along() {
    let code = "package list

func Picked(all []string, keep func(string) bool) []string {
	made := []string{}
	for _, one := range all {
		if keep(one) {
			made = append(made, one)
		}
	}
	return made
}

func Renamed(all []string, by func(string) (string, error)) ([]string, error) {
	made := []string{}
	for _, one := range all {
		name, err := by(one)
		if err != nil {
			return nil, err
		}
		made = append(made, name)
	}
	return made, nil
}
";
    brings("go", "example.com/list", "GoError", &[("go.mod", "module example.com/list\n\ngo 1.21\n"), ("list.go", code)]);
}

// @spec CALLED-022, CALLED-024
#[test]
fn the_header_has_the_reasons_of_the_file() {
    let folder = Folder::with("prices.lid", PRICES);
    exported(&folder, "prices.lid", "c");
    let header = std::fs::read_to_string(folder.0.join("prices_c/prices.h")).unwrap();
    let wanted = "\
/* Work out what an order costs.
   rule never_negative: A total is never below zero.
   result: a Decimal such as 2.50
   PRICES_NO_SUCH_CODE: No offer has the code {code}. */
PRICES_API prices_error *prices_total(prices_order order, prices_text **result);
";
    assert!(header.contains(wanted), "{header}");
    assert!(header.starts_with("/* Prices 0.1.0. Work out what an order costs.\n"), "{header}");
}

/// What `lidra export` says about code that follows `TOP`.
fn refused(code: &str) -> String {
    let folder = Folder::with("try.lid", format!("{TOP}{code}"));
    let ran = folder.lidra(&["export", "try.lid", "c"]);
    assert_eq!((ran.code, ran.out.as_str()), (1, ""), "{code}");
    assert_eq!(folder.names().iter().filter(|name| *name == "try_c").count(), 0);
    plain(&ran.err).lines().take_while(|line| !line.starts_with("  goal")).collect::<Vec<_>>().join("\n")
}

// @spec CALLED-009
#[test]
fn what_cannot_cross_is_named() {
    let of = |code: &str, wanted: &str| assert_eq!(refused(code), wanted);
    of("export fn how_many<T>(items: List<T>) -> Int { items.count }\n", "3: how_many cannot be exported, because its T is left open\n  instead: a function for each type that is wanted");
    of("export fn add(shared total: Int) { total += 1 }\n", "3: add cannot be exported, because its total is lent\n  instead: an input, and the new value as the result");
    of("export fn adder(n: Int) -> fn(Int) -> Int { fn(more) { n + more } }\n", "3: adder cannot be exported, because for its result, a function is not data\n  instead: data, such as a record or a list");
    of("export fn put(items: Queue<Int>) { items.put(1) }\n", "3: put cannot be exported, because for its items, a Queue<Int> is not data\n  instead: data, such as a record or a list");
    of("export fn draw(_: Screen) -> Int { 1 }\n", "3: draw cannot be exported, because for its _, a Screen belongs to a program\n  instead: a program of its own");
    of("export fn run(net: Network, answer: fn(request: Request) -> Answer) fails NetworkError {\n  try net.serve(port: 80, answer)\n}\n", "4: run cannot be exported, because it can call Network.serve here, which has no end\n  instead: a program of its own");
    of("export fn both(it: Option<Option<Int>>) -> Bool { it is None }\n", "3: both cannot be exported, because for its it, an Option<Option<Int>> cannot say which of the two holds nothing\n  instead: a type with cases");
    of("fn own() -> Int { 1 }\n", "2: this file exports nothing, so there is nothing for another language\n  try: export fn ...");
    let app = Folder::with("try.lid", APP);
    let ran = app.lidra(&["export", "try.lid", "c"]);
    assert!(ran.err.contains("an app cannot be exported"), "{}", ran.err);
}

// @spec CARRIED-001
#[test]
fn a_library_that_a_package_cannot_bring_is_named() {
    let folder = packs();
    folder.write("box.h", format!("#pragma once\n{}", include_str!("called/box.h")));
    folder.write("packages.lid", "packages for Packs\n  c \"zlib\" from system\n");
    folder.write("packs.lid", "goal Packs \"Look up a name.\"\n\nmodule Packs for Packs\n\nimport zlibVersion from c \"zlib\" for Packs\n  unsafe \"It is tried.\"\n\nexport fn version() -> Option<Text> fails CError { try zlibVersion() }\n");
    let ran = folder.lidra(&["export", "packs.lid", "c"]);
    assert_eq!((ran.code, plain(&ran.err).as_str()), (1, "5: a package cannot bring zlib for C along, since its import says unsafe and it is the system's own and there is no source to seal\n  instead: a function that the caller gives, which does that work\n  goal Packs: Look up a name.\n"));
}

/// A library that needs one of another language, which runs in a helper, and what its
/// package does in Python. It is given what the caller's functions do, fails and has bugs.
fn helped(language: &str, name: &str, error: &str, files: &[(&str, &str)], needs: &str) -> Folder {
    // Java's functions belong to a class.
    let (class, names) = if language == "java" { ("Tools.", "Tools") } else { ("", "up, each, kept") };
    let folder = Folder::with("up.lid", format!("goal Up \"Add one.\"\n\nmodule Up for Up\n\nimport {names} from {language} \"{name}\" for Up\n\nexport error Unlucky(n: Int) \"{{n}} is unlucky.\"\n\nexport fn more(n: Int) -> Int fails {error} {{ try {class}up(n) }}\n\nexport fn all_of(all: List<Int>, by: fn(Int) -> Int fails Unlucky) -> List<Int> fails {error}, Unlucky {{\n  try {class}each(all: all, by: by)\n}}\n\nexport fn spoiled() -> Int fails {error} {{\n  const it = try {class}kept(3)\n  if (try it.size()) > 2 {{ bug \"It is too big.\" }}\n  try it.size()\n}}\n"));
    for (name, what) in files {
        std::fs::create_dir_all(folder.0.join(name).parent().unwrap()).unwrap();
        folder.write(name, what);
    }
    folder.write("packages.lid", format!("packages for Up\n{needs}"));
    let checked = folder.lidra(&["check", "up.lid"]);
    assert_eq!(checked.code, 0, "{}{}", checked.out, checked.err);
    exported(&folder, "up.lid", "python");
    let ran = with_python(&folder, &include_str!("called/up.py").replace("AnyError", error), &["up"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("all is well\n", ""));
    folder
}

const UP_JS: [(&str, &str); 3] = [
    ("own/package.json", "{ \"name\": \"own\", \"version\": \"1.0.0\", \"type\": \"module\", \"exports\": \"./own.js\" }\n"),
    ("own/own.js", "export const up = (n) => n + 1;\nexport const each = (all, by) => all.map((one) => by(one));\nclass Kept { constructor(n) { this.n = n } size() { return this.n } }\nexport const kept = (n) => new Kept(n);\n"),
    ("typings/own.js.types.lid", "typings for js \"own\"\n\ntype Kept\n\nfn up(n: Int) -> Int\n\nfn each(all: List<Int>, by: fn(Int) -> Int) -> List<Int>\n\nfn kept(n: Int) -> Kept\nfn Kept.size() -> Int\n"),
];

// @spec CALLED-004, CARRIED-001, CALLED-044, CALLED-051, CARRIED-002, CARRIED-003, CARRIED-004, CARRIED-006, CARRIED-007, CALLED-061, CALLED-062
#[test]
fn a_package_brings_a_javascript_library_along() {
    let folder = helped("js", "own", "JSError", &UP_JS, "  needs node 20.0\n  js \"own\" 1.0.0 from \"own\"\n");
    exported(&folder, "up.lid", "js");
    let code = "import { more, allOf, Unlucky } from \"up\";
const by = (n) => {
  if (n === 13) throw new Unlucky({ n });
  return n * 2;
};
console.log((await Promise.all([1, 2, 3].map((n) => more(n)))).join(), await allOf({ all: [1, 5], by }));
await allOf({ all: [13], by }).catch((why) => console.log(why instanceof Unlucky, why.message));
";
    let in_node = with_js(&folder, code, &["up"]);
    assert_eq!((in_node.out.as_str(), in_node.err.as_str()), ("2,3,4 [ 2, 10 ]\ntrue 13 is unlucky.\n", ""));

    let words = std::fs::read_to_string(folder.0.join("up_js/README.md")).unwrap();
    assert!(words.contains("It uses own for JavaScript, which may reach nothing outside it. The machine that runs it needs Node."), "{words}");

    // Without Node, a call says what to install.
    folder.write("main.py", "import up\ntry:\n    up.more(n=1)\nexcept up.JSError as why:\n    print(why)\n");
    let without = ran(Command::new(folder.0.join("venv/bin/python")).current_dir(&folder.0).args(["-I", "main.py"]).env("PATH", "/nowhere"));
    assert_eq!((without.out.as_str(), without.err.as_str()), ("there is no Node on this machine. Install it from nodejs.org\n", ""));
}

// @spec CARRIED-001, CARRIED-003, CARRIED-004, CARRIED-006, CARRIED-007, CALLED-044, CALLED-061, CALLED-062
#[test]
fn a_package_brings_a_python_library_along() {
    let code = "from typing import Callable\n\n\ndef up(n: int) -> int:\n    return n + 1\n\n\ndef each(all: list[int], by: Callable[[int], int]) -> list[int]:\n    return [by(one) for one in all]\n\n\nclass Kept:\n    def __init__(self, n: int) -> None:\n        self.n = n\n\n    def size(self) -> int:\n        return self.n\n\n\ndef kept(n: int) -> Kept:\n    return Kept(n)\n";
    helped("python", "tools.py", "PythonError", &[("tools.py", code)], "  needs python 3.9\n");
}

// Big lists are in memory that Python sees too, which is on no list of the call's own.
// @spec CALLED-044, CARRIED-006, CARRIED-007, CARRIED-008, PY-018
#[test]
fn a_package_gives_back_the_big_lists_of_a_call() {
    let folder = Folder::with("big.lid", "goal Big \"Add many up.\"\n\nmodule Big for Big\n\nimport first, forget, halves, keep, total from python \"sums.py\" for Big\n\nfn numbers(count: Int) -> List<Float> {\n  var made: List<Float> = []\n  for at in 1 to count { made = made.add(Float(at) + 0.5) }\n  made\n}\n\nexport fn sum(count: Int) -> Float fails PythonError { try total(numbers(count)) }\n\nexport fn half(count: Int) -> List<Float> fails PythonError { try halves(count) }\n\nexport fn kept(count: Int) -> Float fails PythonError {\n  const all = numbers(count)\n  try keep(all)\n  try first()\n}\n\nexport fn still() -> Float fails PythonError { try first() }\n\nexport fn gone() fails PythonError { try forget() }\n\nexport fn spoiled(count: Int) -> Int fails PythonError {\n  const all = numbers(count)\n  const more = try halves(count)\n  if (try total(all)) > 1.0 and more.count > 1 { bug \"It is too big.\" }\n  all.count\n}\n\nexport fn around(count: Int, by: fn() -> Int) -> Float fails PythonError {\n  const all = numbers(count)\n  const _ = by()\n  try total(all)\n}\n");
    folder.write("numpy.py", "class ndarray:\n    def __init__(self, view) -> None:\n        self.view = view\n\n\ndef frombuffer(buffer, dtype='f8', count=-1, offset=0) -> ndarray:\n    return ndarray(memoryview(buffer)[offset:offset + count * 8].cast('B').cast('d'))\n");
    folder.write("sums.py", "from typing import Union\n\nimport numpy\n\nNumbers = Union[numpy.ndarray, list[float]]\nkept: list = []\n\n\ndef total(all: Numbers) -> float:\n    return sum(all.view)\n\n\ndef halves(count: int) -> list[float]:\n    return [number / 2 for number in range(count)]\n\n\ndef keep(all: Numbers) -> None:\n    kept.append(all)\n\n\ndef first() -> float:\n    return kept[0].view[0] + kept[0].view[15000]\n\n\ndef forget() -> None:\n    kept.clear()\n");
    folder.write("packages.lid", "packages for Big\n  needs python 3.9\n");
    let checked = folder.lidra(&["check", "big.lid"]);
    assert_eq!(checked.code, 0, "{}{}", checked.out, checked.err);
    exported(&folder, "big.lid", "python");
    let ran = with_python(&folder, include_str!("called/big.py"), &["big"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("all is well\n", ""));
}

// @spec CARRIED-001, CARRIED-003, CARRIED-004, CARRIED-006, CARRIED-007, CALLED-044, CALLED-061, CALLED-062
#[test]
fn a_package_brings_a_java_library_along() {
    let code = "import java.util.List;\nimport java.util.function.LongUnaryOperator;\n\npublic class Tools {\n  public static long up(long n) { return n + 1; }\n  public static List<Long> each(List<Long> all, LongUnaryOperator by) { return all.stream().map(one -> by.applyAsLong(one)).toList(); }\n  public static Kept kept(long n) { return new Kept(n); }\n  public static final class Kept {\n    private final long n;\n    Kept(long n) { this.n = n; }\n    public long size() { return n; }\n  }\n}\n";
    helped("java", "Tools.java", "JavaError", &[("Tools.java", code)], "  needs java 17\n");
}

// One that starts threads is no WebAssembly, so it runs in a helper of its own.
// @spec CARRIED-001, CARRIED-003, CARRIED-005, CALLED-070
#[test]
fn a_package_brings_a_helper_along() {
    let folder = Folder::with("own.lid", "goal Own \"Add on a thread.\"\n\nmodule Own for Own\n\nimport add, crash from c \"own.c\" for Own\n\nexport fn sum(a: Int32, b: Int32) -> Int32 fails CError { try add(a: a, b: b) }\n\nexport fn broken() fails CError { try crash() }\n");
    folder.write("own.c", "#include <pthread.h>\nstatic void *run(void *it) { ((int *)it)[0] += ((int *)it)[1]; return 0; }\nint add(int a, int b) { int both[2] = {a, b}; pthread_t it; pthread_create(&it, 0, run, both); pthread_join(it, 0); return both[0]; }\nvoid crash(void) { *(volatile int *)8 = 1; }\n");
    std::fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/own.c.c.types.lid", "typings for c \"own.c\"\n\nfn add(a: Int32, b: Int32) -> Int32\nfn crash()\n");
    exported(&folder, "own.lid", "c");
    let code = "#include \"own.h\"\n#include <pthread.h>\n#include <stdio.h>\nstatic void *many(void *wrong) {\n  for (int i = 0; i < 500; i++) {\n    int32_t n = 0;\n    own_error *error = own_sum(i, 2, &n);\n    if (error || n != i + 2) *(int *)wrong += 1;\n    own_free(error);\n  }\n  return 0;\n}\nint main(void) {\n  int wrong = 0;\n  own_error *error = own_broken();\n  printf(\"%s\\n\", error->message);\n  own_free(error);\n  pthread_t all[4];\n  for (int i = 0; i < 4; i++) pthread_create(&all[i], 0, many, &wrong);\n  for (int i = 0; i < 4; i++) pthread_join(all[i], 0);\n  printf(\"wrong: %d\\n\", wrong);\n}\n";
    let ran = with_c(&folder, code, &["-Iown_c", &format!("own_c/{}/libown.a", system())]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("own.c was stopped by signal 11 while it ran crash\nwrong: 0\n", ""));
}

// @spec CALLED-001
#[test]
fn a_language_it_cannot_write_for_is_named() {
    let ran = Folder::with("prices.lid", PRICES).lidra(&["export", "prices.lid", "cobol"]);
    assert_eq!((ran.code, ran.err.contains("not for cobol")), (2, true), "{}", ran.err);
}

// @spec CALLED-005, CALLED-007, CALLED-008
#[test]
fn the_packages_file_names_what_is_exported() {
    let folder = Folder::with("prices.lid", PRICES);
    folder.write("packages.lid", "packages for Prices\n  exports js \"@shop/prices\"\n  version 1.2.0\n  exports c \"shop_prices\"\n");
    let ran = folder.lidra(&["check", "prices.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    assert!(ran.out.ends_with("exports c: yes.\nexports js: yes, for Node and browsers.\n"), "{}", ran.out);
    assert_eq!(std::fs::read_to_string(folder.0.join("packages.lid")).unwrap(), "packages for Prices\n  version 1.2.0\n  exports c \"shop_prices\"\n  exports js \"@shop/prices\"\n");
    exported(&folder, "prices.lid", "js");
    let about = std::fs::read_to_string(folder.0.join("prices_js/package.json")).unwrap();
    assert!(about.starts_with("{\n  \"name\": \"@shop/prices\",\n  \"version\": \"1.2.0\",\n"), "{about}");
    exported(&folder, "prices.lid", "c");
    let header = std::fs::read_to_string(folder.0.join("prices_c/shop_prices.h")).unwrap();
    assert!(header.starts_with("/* Prices 1.2.0. ") && header.contains("shop_prices_total(shop_prices_order order,"), "{header}");

    folder.write("prices.lid", PRICES.replace("export fn twice", "export fn many(them: Queue<Int>) { them.put(1) }\n\nexport fn twice"));
    let ran = folder.lidra(&["check", "prices.lid"]);
    assert!(ran.code == 1 && ran.err.contains("many cannot be exported, because for its them, a Queue<Int> is not data"), "{}", ran.err);
    for (line, says) in [
        ("exports js \"Shop Prices\"", "a package for js has a name of small letters, digits and -, such as shop-prices or @shop/prices"),
        ("exports python \"Shop\"", "a package for python has a name of small letters, digits and -, such as shop-prices"),
        ("exports java \"shop-prices\"", "a package for java has a name of small letters, digits and -, after its group, such as com.example:shop-prices"),
        ("exports rust \"Shop\"", "a package for rust has a name of small letters, digits and -, such as shop-prices"),
        ("exports go \"time/shop\"", "a package for go cannot be called time/shop, which go has itself"),
        ("exports go \"Shop Prices\"", "a package for go has a name of the place that Go gets it from, such as github.com/acme/shop-prices"),
        ("exports python \"json\"", "a package for python cannot be called json, which python has itself"),
        ("exports cobol", "expected c, js, python, java, rust or go, but found cobol"),
        ("version 2", "expected a version, such as 1.2.0, but found 2"),
    ] {
        folder.write("packages.lid", format!("packages for Prices\n  {line}\n"));
        let ran = folder.lidra(&["check", "prices.lid"]);
        assert!(ran.code != 0 && ran.err.contains(says), "{}", ran.err);
    }
}

// @spec CALLED-010
#[test]
fn values_that_are_hard_to_carry_come_back() {
    let code = "goal Hard \"Hold what is hard to carry.\"\n\nmodule Hard for Hard\n\nexport type Even: Int\n  rule is_even \"It is even.\" { value.remainder(2) == 0 }\n\nexport type Chain = End | Link(next: Chain, by: Option<Even>)\n\nexport fn json(it: Json) -> Json { it }\n\nexport fn chain(_: Option<Chain>) -> List<Map<Even, Chain>> { [] }\n\nexport fn keys(_: Set<Decimal>, _: Map<Date, Set<UInt64>>) -> Map<Duration, Time> { [:] }\n";
    let folder = Folder::with("hard.lid", code);
    for language in ["c", "js", "python", "java", "rust", "go"] {
        let ran = folder.lidra(&["export", "hard.lid", language]);
        assert!(ran.code == 0 && ran.out.contains("\nTried it in "), "{}{}", ran.out, ran.err);
    }
    let code = "import { deepEqual, throws } from \"node:assert/strict\";\nimport { json } from \"hard\";\nconst all = { a: [1e-10, 1e21, -2.5, -1.25e-7, 0, 9007199254740991], b: null, c: { d: \"x\", e: true } };\ndeepEqual(json({ ...all, f: undefined }), all);\nthrows(() => json(new Date()), TypeError);\nthrows(() => json(NaN), TypeError);\n";
    let ran = with_js(&folder, code, &["hard"]);
    assert_eq!((ran.err.as_str(), ran.code), ("", 0));
}

/// Exports on a machine that has every tool but one.
fn without(tool: &str, language: &str) -> Ran {
    let folder = Folder::with("prices.lid", PRICES);
    let tools = folder.0.join("tools");
    std::fs::create_dir(&tools).unwrap();
    let path = std::env::var_os("PATH").unwrap();
    for place in std::env::split_paths(&path) {
        for there in std::fs::read_dir(place).into_iter().flatten().flatten().filter(|there| there.file_name() != tool) {
            let _ = std::os::unix::fs::symlink(there.path(), tools.join(there.file_name()));
        }
    }
    ran(folder.command().env("PATH", &tools).args(["export", "prices.lid", language]))
}

// @spec CALLED-011, CALLED-013
#[test]
fn without_its_language_a_package_was_not_tried() {
    for (tool, language, name) in [("node", "js", "Node"), ("python3", "python", "Python"), ("rustc", "rust", "Rust"), ("go", "go", "Go")] {
        let ran = without(tool, language);
        assert_eq!((ran.out, ran.code), (format!("Wrote prices_{language}\nIt was not tried, because {name} is not installed here.\n"), 0), "{}", ran.err);
    }
    let ran = without("java", "java");
    assert!(ran.code != 0 && ran.err.contains("Java") && ran.err.contains("install a JDK from adoptium.net"), "{}", ran.err);
}
