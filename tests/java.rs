//! Calling Java libraries: a JVM that runs beside the program.

mod common;

use common::*;
use std::fs;
use std::path::Path;

const START: &str = "module Try \"Try something.\"\n";

/// A Java file beside the program.
const TOOLS: &str = r#"import java.math.*;
import java.time.*;
import java.util.*;
import java.util.concurrent.*;
import java.util.function.*;

public class Tools {
    public static final int LIMIT = 42;

    public static String loud(String text) { return text.toUpperCase() + "!"; }
    public static int add(int a, int b) { return Math.addExact(a, b); }
    public static long pid() { return ProcessHandle.current().pid(); }
    public static String nothing() { return null; }
    public static Optional<String> maybe(String text) { return text.isEmpty() ? Optional.empty() : Optional.of(text); }

    public record Person(String firstName, int age) {}
    public static Person older(Person person) { return new Person(person.firstName(), person.age() + 1); }

    public enum Color { RED, DARK_BLUE }
    public static Color other(Color color) { return color == Color.RED ? Color.DARK_BLUE : Color.RED; }

    public static Map<String, Integer> counts(List<String> words) {
        Map<String, Integer> all = new LinkedHashMap<>();
        for (String word : words) all.put(word, word.length());
        return all;
    }

    public static String show(int number) { return "int " + number; }
    public static String show(String text) { return "text " + text; }
    public static String show(List<String> texts) { return "list " + texts; }

    public static String join(String between, String... parts) { return String.join(between, parts); }
    public static byte[] turned(byte[] bytes) {
        byte[] made = new byte[bytes.length];
        for (int i = 0; i < made.length; i++) made[i] = bytes[made.length - 1 - i];
        return made;
    }

    public static BigDecimal half(BigDecimal of) { return of.divide(BigDecimal.valueOf(2)); }
    public static LocalDate next(LocalDate day) { return day.plusDays(1); }
    public static Instant later(Instant moment, Duration by) { return moment.plus(by); }
    public static CompletableFuture<Integer> soon(int value) { return CompletableFuture.supplyAsync(() -> value * 2); }

    public static List<String> each(List<String> words, Function<String, String> change) { return words.stream().map(change).toList(); }
    public static long many(int times, LongUnaryOperator change) {
        long value = 0;
        for (int i = 0; i < times; i++) value = change.applyAsLong(value);
        return value;
    }

    public static class Missing extends RuntimeException {
        public Missing(String what) { super("there is no " + what); }
    }
    public static class MissingKey extends Missing {
        public MissingKey(String what) { super(what); }
    }
    public static String find(String key) { throw new MissingKey(key); }
    public static void end() { Runtime.getRuntime().halt(3); }

    public static class Counter implements AutoCloseable {
        private int count;
        public final String name;
        public Counter(String name) { this.name = name; }
        public Counter() { this("nobody"); }
        public Counter more(int by) { count += by; return this; }
        public int getCount() { return count; }
        @Override public String toString() { return name + " " + count; }
        @Override public void close() { System.err.println("closed " + name); }
    }
    public static class Shop implements AutoCloseable {
        private boolean open = true;
        public class Shelf {
            public String first() { return open ? "tea" : "closed"; }
        }
        public Shelf shelf() { return new Shelf(); }
        @Override public void close() { open = false; System.err.println("closed the shop"); }
    }
    public static class Counters extends Counter {
        public Counters(int count) { super("many"); more(count); }
        public static class Part { public String name() { return "part"; } }
    }
    public static String named(Counter counter) { return counter.name; }
    public static int total(List<Counter> all) { return all.stream().mapToInt(Counter::getCount).sum(); }
    public static List<String> gaps() { return Arrays.asList("a", null); }
    public static String match(String text) { return "matched " + text; }
    public static LocalDateTime noon(LocalDate day) { return day.atTime(12, 30); }
    public static Set<Integer> only(Set<Integer> numbers) { return new TreeSet<>(numbers).tailSet(2); }
    public static BigInteger big() { return BigInteger.TWO.pow(70); }
    public static <T> T last(List<T> all) { return all.get(all.size() - 1); }
    public static void tell(List<String> words, BiConsumer<String, Integer> done) {
        for (int i = 0; i < words.size(); i++) done.accept(words.get(i), i);
    }
    private static int now, most;
    private static synchronized void step(int by) { now += by; most = Math.max(most, now); }
    public static String slow(String name) throws InterruptedException { step(1); Thread.sleep(500); step(-1); return name; }
    /** The most calls of slow that ran at once. */
    public static int atOnce() { return most; }
    public static CompletableFuture<String> wait(String name) {
        return CompletableFuture.supplyAsync(() -> name, CompletableFuture.delayedExecutor(1000, TimeUnit.MILLISECONDS));
    }
    @Deprecated public static @Nullable String perhaps(boolean there) { return there ? "yes" : null; }
    @interface Nullable {}
    public static Object anything(int which) { return which == 0 ? List.of(1, "two") : new Counter("any"); }
    public static void say(String text) { System.out.println(text); }
}
"#;

/// Some machines give every JVM settings, which it then speaks of.
const SETTINGS: [&str; 3] = ["JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS", "JDK_JAVA_OPTIONS"];

fn quiet(command: &mut std::process::Command) -> Ran {
    SETTINGS.iter().for_each(|name| {
        command.env_remove(name);
    });
    ran(command)
}

fn lidra(folder: &Folder, words: &[&str]) -> Ran {
    quiet(folder.command().args(words))
}

/// A program that imports these from a file beside it.
fn program(names: &str, says: &str, code: &str) -> Folder {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  needs java 17\n");
    folder.write("Tools.java", TOOLS);
    let says = if says.is_empty() { String::new() } else { format!("\n  {says}") };
    folder.write("try.lid", format!("{START}\nimport {names} from java \"Tools.java\"{says}\n\n{code}"));
    // Writes the typings first, which the tool says.
    let checked = lidra(&folder, &["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}{}\n{}", checked.out, checked.err, typings(&folder));
    folder
}

fn main_of(code: &str) -> String {
    format!("fn run(terminal: system.Terminal) fails JavaError {{\n{code}}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    JavaError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n")
}

fn prints(names: &str, code: &str) -> String {
    let ran = lidra(&program(names, "", &main_of(code)), &["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
    ran.out
}

fn typings(folder: &Folder) -> String {
    text_of(folder, "typings/Tools.java.java.types.lid")
}

fn text_of(folder: &Folder, name: &str) -> String {
    fs::read_to_string(folder.0.join(name)).unwrap_or_default()
}

// @spec IMP-046, JAVA-001, JAVA-002, JAVA-003, JAVA-010
#[test]
fn a_program_calls_a_class_of_a_file() {
    let folder = program("Tools", "", &main_of("  terminal.print(try Tools.loud(\"zoë \\\"x\\\"\"))\n  terminal.print(\"{try Tools.limit()} {try Tools.add(a: 1, b: 2)}\")\n"));
    assert_eq!(typings(&folder), "typings for java \"Tools.java\"\n\ntype Tools\n\nfn Tools..limit \"LIMIT\"() -> Int32\nfn Tools..add(a: Int32, b: Int32) -> Int32\nfn Tools..loud(text: Text) -> Text\n");
    let ran = lidra(&folder, &["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "ZOË \"X\"!\n42 3\n", ""));
}

// @spec JAVA-007, JAVA-010
#[test]
fn all_libraries_share_one_java_and_its_own_classes_need_no_package() {
    let folder = program("Tools", "", "import ProcessHandle from java \"java.lang\"\n\nfn run(terminal: system.Terminal) fails JavaError {\n  const same = try Tools.pid() == ProcessHandle.current().pid()\n  terminal.print(if same { \"one\" } else { \"two\" })\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    JavaError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    let ran = lidra(&folder, &["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "one\n", ""), "{}", text_of(&folder, "typings/java.lang.java.types.lid"));
}

// @spec JAVA-002
#[test]
fn records_and_enums_cross() {
    let said = prints(
        "Tools, Person, Color",
        "\
  const it = try Tools.older(Person(first_name: \"Ann\", age: 4))
  terminal.print(\"{it.first_name} {it.age}\")
  match try Tools.other(Red) {
    Red => terminal.print(\"red\")
    DarkBlue => terminal.print(\"blue\")
  }
",
    );
    assert_eq!(said, "Ann 5\nblue\n");
}

// @spec JAVA-002, JAVA-005
#[test]
fn lists_maps_and_what_may_be_missing_cross() {
    let said = prints(
        "Tools",
        "\
  const counts = try Tools.counts([\"a\", \"bcd\"])
  const count = counts[\"bcd\"] else 0
  const some = try Tools.only(Set([1, 2, 3]))
  terminal.print(\"{count} {some.count}\")
  terminal.print(try Tools.join(between: \"-\", parts: [\"a\", \"b\"]))
  terminal.print((try Tools.maybe(\"\")) else \"none\")
  terminal.print((try Tools.maybe(\"x\")) else \"none\")
  terminal.print((try Tools.perhaps(false)) else \"nothing\")
  terminal.print(try Tools.java_match(\"it\"))
",
    );
    assert_eq!(said, "3 2\na-b\nnone\nx\nnothing\nmatched it\n");
}

// @spec JAVA-002
#[test]
fn dates_money_and_bytes_cross() {
    let said = prints(
        "Tools",
        "\
  const day = Date(year: 2027, month: 2, day: 28)
  terminal.print(try Tools.next(day).to_text())
  const next = try Tools.later(moment: Time(946728000.5), by: 24.hours)
  if next == Time(946814400.5) { terminal.print(\"next\") }
  terminal.print(\"{try Tools.half(0.3)}\")
  terminal.print((try Tools.turned(\"abc\".bytes)).to_hex())
  terminal.print(try Tools.noon(day).to_text())
",
    );
    assert_eq!(said, "2027-03-01\nnext\n0.15\n636261\n2027-02-28T12:30:00\n");
}

// @spec JAVA-004
#[test]
fn a_null_fails_the_call_where_the_line_says_a_value() {
    for (call, name) in [("Tools.nothing()", "nothing"), ("Tools.gaps()", "gaps")] {
        let ran = lidra(&program("Tools", "", &main_of(&format!("  const it = try {call}\n  terminal.print(\"{{it.count}}\")\n").replace("it.count", if name == "gaps" { "it.count" } else { "it" }))), &["run", "try.lid"]);
        assert!(ran.code == 1 && ran.err.contains(name) && ran.err.contains("null") && ran.err.contains("Option<Text>"), "{}", ran.err);
    }
}

// @spec IMP-043, IMP-044
#[test]
fn a_function_with_several_forms_goes_by_the_call_and_a_second_form_gets_a_name() {
    let folder = program("Tools", "", &main_of("  terminal.print(try Tools.show([\"a\"]))\n"));
    assert!(typings(&folder).ends_with("fn Tools..show(texts: List<Text>) -> Text\n"), "{}", typings(&folder));
    assert_eq!(lidra(&folder, &["run", "try.lid"]).out, "list [a]\n");
    let code = |more: &str| folder.write("try.lid", format!("{START}\nimport Tools from java \"Tools.java\"\n\n{}", main_of(&format!("  terminal.print(try Tools.show([\"a\"]))\n{more}"))));
    code("  terminal.print(try Tools.show(4))\n");
    let said = lidra(&folder, &["check", "try.lid"]).err;
    let line = "fn Tools..show_with_number \"show\"(number: Int32) -> Text";
    assert!(said.contains(&format!("another form: {line}\n")), "{said}");
    folder.write("typings/Tools.java.java.types.lid", format!("{}{line}\n", typings(&folder)));
    code("  terminal.print(try Tools.show_with_number(4))\n");
    let ran = lidra(&folder, &["run", "try.lid"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("list [a]\nint 4\n", ""));
}

// @spec JAVA-002
#[test]
fn a_type_that_the_call_says_is_kept() {
    assert_eq!(prints("Tools", "  terminal.print(try Tools.last([\"a\", \"b\"]))\n"), "b\n");
}

// @spec JAVA-002
#[test]
fn a_number_too_big_for_int_fails_the_call() {
    let ran = lidra(&program("Tools", "", &main_of("  terminal.print(\"{try Tools.big()}\")\n")), &["run", "try.lid"]);
    assert!(ran.code == 1 && ran.err.contains("big") && ran.err.contains("1180591620717411303424"), "{}", ran.err);
}

// @spec JAVA-002, IMP-025
#[test]
fn a_class_is_held_and_closed_by_its_last_holder() {
    let folder = program(
        "Tools, Counter",
        "",
        &main_of(
            "\
  const counter = try Counter(\"bee\")
  const same = try counter.more(by: 5)
  terminal.print(\"{try same.get_count()} {try counter.name()} {try counter.to_text()} {try Tools.total([counter])}\")
",
        ),
    );
    assert!(typings(&folder).contains("type Counter freed by close\n") && typings(&folder).contains("fn Counter(name: Text) -> Counter\n"), "{}", typings(&folder));
    let ran = lidra(&folder, &["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "5 bee bee 5 5\n", "closed bee\n"));
}

// @spec JAVA-006, JAVA-019
#[test]
fn an_input_takes_a_class_that_comes_from_its_own() {
    let folder = program("Tools, Counters, CountersPart", "", &main_of("  terminal.print(try Tools.named(Counters(3)))\n  terminal.print(try CountersPart().name())\n"));
    assert!(typings(&folder).contains("fn Tools..named(counter: Counters) -> Text\n") && typings(&folder).contains("type CountersPart \"Tools.Counters.Part\"\n"), "{}", typings(&folder));
    assert_eq!(lidra(&folder, &["run", "try.lid"]).out, "many\npart\n");
    folder.write("try.lid", text_of(&folder, "try.lid").replace(", CountersPart", ", Counter").replace("CountersPart().name()", "Tools.named(Counter(\"one\"))"));
    let said = lidra(&folder, &["check", "try.lid"]).err;
    assert!(said.contains("another form: fn Tools..named_of_counter \"named\"(counter: Counter) -> Text\n"), "{said}");
}

// @spec IMP-048
#[test]
fn what_others_came_from_is_closed_after_them() {
    let ran = lidra(&program("Shop", "", &main_of("  const shelf = try Shop().shelf()\n  terminal.print(try shelf.first())\n")), &["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "tea\n", "closed the shop\n"));
}

// @spec JAVA-008
#[test]
fn an_exception_is_an_error_with_its_parts() {
    let code = "\
fn main(terminal: system.Terminal) {
  match Tools.find(\"zoe\") {
    JavaError(library, name, said, trace) => {
      terminal.print(\"{library} {name}: {said}\")
      if trace.contains(\"Tools.java:\") { terminal.print(\"where\") }
    }
    text => terminal.print(text)
  }
}
";
    let ran = lidra(&program("Tools", "", code), &["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "Tools.java MissingKey: there is no zoe\nwhere\n", ""));
}

// @spec JAVA-009
#[test]
fn an_error_line_takes_the_classes_that_come_from_its_class_too() {
    let code = "\
error NotThere \"not there\"

fn main(terminal: system.Terminal) {
  match Tools.find(\"zoe\") {
    NotThere => terminal.print(\"not there\")
    JavaError(said) => terminal.print(said)
    text => terminal.print(text)
  }
}
";
    let ran = lidra(&program("Tools", "error Missing as NotThere", code), &["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "not there\n", ""));
}

// @spec JAVA-012, JAVA-013
#[test]
fn access_is_not_enforced_and_unsafe_is_refused() {
    let folder = program("Tools", "", &main_of("  terminal.print(try Tools.loud(\"a\"))\n"));
    let ran = lidra(&folder, &["check", "try.lid"]);
    assert!(ran.code == 0 && ran.out.contains("nothing holds Tools.java to what its import says of access"), "{}", ran.out);
    let said = lidra(&folder, &["intent", "try.lid"]).out;
    assert!(said.ends_with("\n  java together may reach: anything, since nothing holds it back\n"), "{said}");
    folder.write("try.lid", text_of(&folder, "try.lid").replace("\"Tools.java\"\n\nfn", "\"Tools.java\"\n  unsafe \"It is quick.\"\n\nfn"));
    let ran = lidra(&folder, &["check", "try.lid"]);
    assert!(ran.code == 1 && ran.err.contains("Java runs beside the program, so its import cannot be unsafe"), "{}{}", ran.out, ran.err);
}

// @spec IMP-030, IMP-031, IMP-033
#[test]
fn a_library_calls_functions_of_the_program() {
    let said = prints("Tools", "  const all = try Tools.each(words: [\"a\", \"b\"], change: fn(word) { \"{word}{word}\" })\n  terminal.print(all.join(\" \"))\n  try Tools.tell(words: [\"x\", \"y\"], done: fn(word, number) { terminal.print(\"{word}{number}\") })\n  const count = try Tools.many(times: 5, change: fn(it) { it + 2 })\n  terminal.print(\"{count}\")\n");
    assert_eq!(said, "aa bb\nx0\ny1\n10\n");
}

// @spec IMP-032
#[test]
fn an_error_in_a_given_function_ends_the_call_with_it() {
    let code = "\
error Stop(at: Text) \"stopped at {at}\"

fn main(terminal: system.Terminal) {
  match Tools.each(words: [\"a\", \"b\"], change: fn(word) { if word == \"b\" { fail Stop(at: word) } else { word } }) {
    Stop(at) => terminal.print(\"stopped at {at}\")
    JavaError(said) => terminal.print(said)
    all => terminal.print(all.join(\"\"))
  }
}
";
    let ran = lidra(&program("Tools", "", code), &["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "stopped at b\n", ""));
}

/// How many of three calls that a program makes at once ran at once.
fn three(says: &str) -> u32 {
    let code = main_of(&format!("  const all = try [\"a\", \"b\", \"c\"].map_together(fn(it) {{ try Tools.slow(it) }})\n  terminal.print(all.join(\"\"))\n  terminal.print(\"{{try Tools.at_once()}}\")\n"));
    let folder = program("Tools", says, &code);
    let ran = lidra(&folder, &["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""));
    ran.out.trim().strip_prefix("abc\n").expect(&ran.out).parse().unwrap()
}

// @spec JAVA-011
#[test]
fn calls_run_one_at_a_time_unless_the_import_says_more() {
    assert_eq!(three(""), 1);
    assert!(three("together") > 1);
}

// @spec JAVA-002
#[test]
fn a_call_waits_for_what_comes_later() {
    assert_eq!(prints("Tools", "  terminal.print(\"{try Tools.soon(4)}\")\n  terminal.print(try Tools.wait(\"b\"))\n"), "8\nb\n");
}

// @spec JAVA-014
#[test]
fn a_crash_gives_an_error_and_the_next_call_a_fresh_java() {
    let code = "\
fn run(terminal: system.Terminal) fails JavaError {
  match Tools.end() {
    JavaError(said) => terminal.print(said)
  }
  terminal.print(try Tools.loud(\"still\"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    JavaError as problem => system.exit(1, saying: problem.message)
  }
}
";
    let ran = lidra(&program("Tools", "", code), &["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "Java stopped with exit code 3 while Tools.java ran Tools.end\nSTILL!\n", ""));
}

#[test]
fn what_a_library_prints_goes_to_standard_error() {
    let ran = lidra(&program("Tools", "", &main_of("  try Tools.say(\"printed\")\n  terminal.print(\"a\")\n")), &["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "a\n", "printed\n"));
}

// ---- Packages ----

/// Puts a package beside the program, as a registry has it. Each file is the name of a
/// class, and its source.
fn jar(folder: &Folder, file: &str, files: &[(&str, &str)]) {
    let work = Folder::new();
    let mut compile = std::process::Command::new("javac");
    compile.current_dir(&work.0);
    compile.args(["--release", "17", "-d", "made"]);
    for (path, text) in files {
        fs::create_dir_all(work.0.join(path).parent().unwrap_or(Path::new("."))).unwrap();
        work.write(path, text);
        if path.ends_with(".java") {
            compile.arg(path);
        } else {
            let place = work.0.join("made").join(path);
            fs::create_dir_all(place.parent().unwrap()).unwrap();
            fs::write(place, text).unwrap();
        }
    }
    if files.iter().any(|(path, _)| path.ends_with(".java")) {
        assert_eq!(quiet(&mut compile).code, 0);
    }
    let made = quiet(std::process::Command::new("jar").current_dir(&work.0).arg("--create").arg("--file").arg(folder.0.join(file)).args(["-C", "made", "."]));
    assert_eq!(made.code, 0, "{}", made.err);
}

const HELLO: &str = "package org.greet;\npublic class Greeter {\n  private Greeter() {}\n  public static String hello(String name) { return \"hello \" + name; }\n}\n";

fn with_package(says: &str, files: &[(&str, &str)]) -> Folder {
    let folder = Folder::new();
    jar(&folder, "big-greet-1.2.jar", files);
    folder.write("try.lid", format!("{START}\nimport Greeter from java \"org.greet:big-greet\"{says}\n\n{}", main_of("  terminal.print(try Greeter.hello(\"zoë\"))\n")));
    let ran = lidra(&folder, &["add", "java", "org.greet:big-greet", "from", "big-greet-1.2.jar"]);
    assert_eq!((ran.code, ran.out.as_str()), (0, "Added org.greet:big-greet 1.2.\n"), "{}", ran.err);
    folder
}

// @spec PKG-004, PKG-007, PKG-021, PKG-035, JAVA-003, JAVA-015
#[test]
fn a_package_is_added_locked_and_called() {
    let folder = with_package("", &[("org/greet/Greeter.java", HELLO)]);
    let listed = text_of(&folder, "project.lid");
    assert!(listed.starts_with("project Try\n  needs java ") && listed.ends_with("\n  java \"org.greet:big-greet\" 1.2 from \"big-greet-1.2.jar\"\n"), "{listed}");
    let lock = text_of(&folder, "packages.lock");
    assert!(lock.starts_with("java \"org.greet:big-greet\" 1.2 \"sha256:") && lock.lines().count() == 1, "{lock}");
    assert_eq!(lidra(&folder, &["check", "try.lid"]).code, 0);
    // The file does not say the names of its inputs, and nobody has its source.
    assert_eq!(text_of(&folder, "typings/org.greet-big-greet.java.types.lid"), "typings for java \"org.greet:big-greet\"\n\ntype Greeter\n\nfn Greeter..hello(first: Text) -> Text\n");
    let ran = lidra(&folder, &["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "hello zoë\n", ""));
    assert_eq!(lidra(&folder, &["remove", "java", "org.greet:big-greet"]).out, "Removed org.greet:big-greet.\n");
    assert_eq!(text_of(&folder, "packages.lock"), "");
}

// @spec JAVA-020
#[test]
fn a_package_of_kotlin_that_has_its_classes_elsewhere_says_where() {
    let folder = with_package("", &[("org/greet/Greeter.java", HELLO)]);
    jar(&folder, "more-1.0.jar", &[("META-INF/kotlin-project-structure-metadata.json", "{}")]);
    let ran = lidra(&folder, &["add", "java", "org.more:more", "from", "more-1.0.jar"]);
    assert!(ran.code != 0 && ran.err.contains("org.more:more has no classes for Java. Kotlin keeps these in a package of their own.\n  try: lidra add java org.more:more-jvm\n"), "{}", ran.err);
}

// @spec JAVA-018
#[test]
fn a_package_that_others_find_by_themselves_needs_no_import() {
    for (extra, code) in [("META-INF/services/org.greet.Greeter", 0), ("notes.txt", 1)] {
        let folder = with_package("", &[("org/greet/Greeter.java", HELLO)]);
        jar(&folder, "more-1.0.jar", &[("org/more/More.java", "package org.more;\npublic class More {}\n"), (extra, "org.more.More\n")]);
        assert_eq!(lidra(&folder, &["add", "java", "org.more:more", "from", "more-1.0.jar"]).code, 0);
        let ran = lidra(&folder, &["check", "try.lid"]);
        assert_eq!((ran.code, ran.err.contains("nothing imports org.more:more")), (code, code == 1), "{}", ran.err);
    }
}

// @spec JAVA-019
#[test]
fn an_input_takes_a_class_of_a_library_that_is_imported_later() {
    let folder = with_package("", &[("org/greet/Greeter.java", &HELLO.replace("public static", "public static void send(java.io.OutputStream out) throws java.io.IOException { out.write(65); }\n  public static"))]);
    let main = main_of("  const out = try ByteArrayOutputStream()\n  try Greeter.send(out)\n  terminal.print(try out.to_text())\n");
    folder.write("try.lid", format!("{START}\nimport Greeter from java \"org.greet:big-greet\"\nimport ByteArrayOutputStream from java \"java.io\"\n\n{main}"));
    let checked = lidra(&folder, &["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}", checked.err);
    let ran = lidra(&folder, &["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "A\n", ""));
}

// @spec JAVA-006
#[test]
fn a_name_that_several_packages_have_needs_the_whole_one() {
    let loud = HELLO.replace("org.greet", "org.greet.loud").replace("\"hello \" + name", "name.toUpperCase()");
    let folder = with_package("", &[("org/greet/Greeter.java", HELLO), ("org/greet/loud/Greeter.java", &loud)]);
    let ran = lidra(&folder, &["check", "try.lid"]);
    assert!(ran.code == 1 && ran.err.contains("org.greet:big-greet has several classes called Greeter: org.greet.Greeter, org.greet.loud.Greeter\n") && ran.err.contains("type Greeter \"org.greet.Greeter\""), "{}{}", ran.out, ran.err);
    fs::create_dir_all(folder.0.join("typings")).unwrap();
    folder.write("typings/org.greet-big-greet.java.types.lid", "typings for java \"org.greet:big-greet\"\n\ntype Greeter \"org.greet.loud.Greeter\"\n");
    let ran = lidra(&folder, &["run", "try.lid"]);
    assert!(ran.code == 0 && ran.out.ends_with("ZOË\n"), "{}{}", ran.out, ran.err);
}

// @spec PKG-030, IMP-046
#[test]
fn a_built_program_has_its_packages_beside_it() {
    let folder = with_package("", &[("org/greet/Greeter.java", HELLO)]);
    folder.write("Mine.java", "import org.greet.Greeter;\n\npublic class Mine {\n  public static String twice(String name) { return Greeter.hello(Greeter.hello(name)); }\n}\n");
    folder.write("try.lid", format!("{START}\nimport Greeter from java \"org.greet:big-greet\"\nimport Mine from java \"Mine.java\"\n\n{}", main_of("  terminal.print(try Greeter.hello(Mine.twice(\"a\")))\n")));
    let ran = lidra(&folder, &["build", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    assert!(ran.out.contains("or newer, and the folder try.java beside the program."), "{}", ran.out);
    // Somewhere else, without the folder that it was built from.
    let there = Folder::new();
    fs::rename(folder.0.join(PROGRAM), there.0.join(PROGRAM)).unwrap();
    fs::rename(folder.0.join("try.java"), there.0.join("try.java")).unwrap();
    assert!(there.0.join("try.java/packages/org.greet.big-greet-1.2.jar").exists() && !there.0.join("try.java/packages.txt").exists());
    let ran = quiet(&mut std::process::Command::new(there.0.join("try")));
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "hello hello hello a\n", ""));
}

// @spec JAVA-001, IMP-008
#[test]
fn lidra_guide_shows_classes_and_what_they_have() {
    let folder = with_package("", &[("org/greet/Greeter.java", HELLO)]);
    let ran = lidra(&folder, &["guide", "java", "org.greet:big-greet"]);
    assert_eq!((ran.code, ran.out.as_str()), (0, "org.greet:big-greet has these classes:\n  Greeter\n  try: lidra guide java org.greet:big-greet Greeter\n"), "{}", ran.err);
    let ran = lidra(&folder, &["guide", "java", "org.greet:big-greet", "Greeter"]);
    assert_eq!((ran.code, ran.out.as_str()), (0, "fn Greeter..hello(first: Text) -> Text\nfn Greeter.to_text \"toString\"() -> Text\n"), "{}", ran.err);
}

// @spec JAVA-016
#[test]
fn what_is_missing_says_how_to_get_it() {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  needs java 17\n");
    folder.write("Tools.java", TOOLS);
    folder.write("try.lid", format!("{START}\nimport Tools from java \"Tools.java\"\n\n{}", main_of("  try Tools.say(\"a\")\n")));
    let ran = quiet(folder.command().args(["check", "try.lid"]).env("PATH", folder.0.join("nowhere")));
    assert!(ran.code != 0 && format!("{}{}", ran.out, ran.err).contains("Lidra needs Java for Java libraries, and it is not installed.\n  try: install a JDK from adoptium.net"), "{}{}", ran.out, ran.err);
}
