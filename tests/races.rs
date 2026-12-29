//! Tests try other orders of their tasks: docs/intent/race.

mod common;
use common::*;

const TICKETS: &str = r#"goal Tickets "Sell the seats of a show, and never one seat twice."
  rule never_oversold "No more tickets are sold than there are seats."

module Tickets for Tickets

const seats = 1

fn buy(sold: Locked<List<Text>>, name: Text)
  keeps never_oversold
{
  if sold.value.count < seats {
    sold.change(fn(all) { all.add(name) })
  }
}

fn none_sold() -> Locked<List<Text>> { Locked(start: [], why: "Every buyer reaches it.") }

test never_oversold {
  const sold = none_sold()
  together {
    buy(sold, name: "Ana")
    buy(sold, name: "Ben")
  }
  sold.value.count == 1
}
"#;

const SAFE: &str = "  sold.change(fn(all) { if all.count < seats { all.add(name) } else { all } })";

/// The tickets, sold in one step.
fn safe() -> String {
    let (before, rest) = TICKETS.split_once("  if sold.value").unwrap();
    format!("{before}{SAFE}\n}}{}", rest.split_once("  }\n}").unwrap().1)
}

/// Checks a run: how it ends, and what both outputs hold.
#[track_caller]
fn says(folder: &Folder, args: &[&str], code: i32, wanted: &[&str]) -> String {
    let ran = folder.lidra(args);
    let all = format!("{}{}", ran.out, ran.err);
    assert_eq!(ran.code, code, "{all}");
    for wanted in wanted {
        assert!(all.contains(wanted), "wanted {wanted:?} in:\n{all}");
    }
    all
}

// @spec RACE-001, RACE-002, RACE-005, RACE-006
#[test]
fn an_unlucky_order_is_found_shown_and_repeated() {
    let folder = Folder::with("tickets.lid", TICKETS);
    let story = [
        "tickets.lid:26:3: test failed in one order of its tasks",
        "sold.value.count gave 2",
        "expected 1",
        "1  buy(sold, name: \"Ana\")  line 11  looks at sold",
        "2  buy(sold, name: \"Ben\")  line 11  looks at sold",
        "3  buy(sold, name: \"Ben\")  line 12  changes sold",
        "4  buy(sold, name: \"Ana\")  line 12  changes sold",
        "repeat it: lidra test tickets.lid never_oversold --order ",
        "rule never_oversold: No more tickets are sold than there are seats.",
    ];
    says(&folder, &["check", "tickets.lid"], 1, &[]);
    let said = says(&folder, &["check", "tickets.lid"], 1, &story);
    assert_eq!(said, says(&folder, &["check", "tickets.lid"], 1, &[]), "the same orders are tried each time");
    let number = said.split("--order ").nth(1).unwrap().lines().next().unwrap();
    says(&folder, &["test", "tickets.lid", "never_oversold", "--order", number], 1, &story);
}

// @spec RACE-003, RACE-004
#[test]
fn a_test_with_few_orders_tries_every_one() {
    let folder = Folder::with("tickets.lid", safe());
    says(&folder, &["check", "tickets.lid"], 0, &["1 test (1 run)"]);
    says(&folder, &["intent", "tickets.lid"], 0, &["proved by the test on line 20, in every order"]);
    let many: String = (1..=5).map(|at| format!("    buy(sold, name: \"{at}\")\n    buy(sold, name: \"{at}\")\n")).collect();
    folder.write("tickets.lid", safe().replace("    buy(sold, name: \"Ana\")\n", &many));
    says(&folder, &["check", "tickets.lid"], 0, &["1 test (1 run)"]);
    let said = says(&folder, &["intent", "tickets.lid"], 0, &["proved by the test on line 20"]);
    assert!(!said.contains("every order"), "{said}");
    folder.write("tickets.lid", "module Plain\n\ntest 1 + 1 == 2\n");
}

// @spec RACE-007
#[test]
fn a_list_that_only_the_order_decides_is_said() {
    let test = "\ntest {\n  const sold = none_sold()\n  together {\n    sold.change(fn(all) { all.add(\"Ana\") })\n    sold.change(fn(all) { all.add(\"Ben\") })\n  }\n  sold.value == [\"Ana\", \"Ben\"]\n}\n";
    let folder = Folder::with("tickets.lid", safe() + test);
    says(&folder, &["check", "tickets.lid"], 1, &["in one order of its tasks", "The order of the tasks decides the order of this list. Compare it sorted."]);
    folder.write("tickets.lid", safe() + &test.replace("sold.value ==", "sold.value.sorted() =="));
    says(&folder, &["check", "tickets.lid"], 0, &[]);
}

// @spec RACE-001, RACE-005
#[test]
fn values_that_a_test_tries_come_in_other_orders_too() {
    let test = "test never_oversold for any name: Text {\n  const sold = none_sold()\n  together {\n    buy(sold, name)\n    buy(sold, name: \"Ben\")\n  }\n  sold.value.count == 1\n}\n";
    let (before, _) = TICKETS.split_once("test never_oversold").unwrap();
    let folder = Folder::with("tickets.lid", format!("{before}{}", test.replace("sold for any", "sold: for any")));
    let said = says(&folder, &["check", "tickets.lid"], 1, &["in one order of its tasks", "with name = \"\"", "changes sold", "--order "]);
    let number = said.split("--order ").nth(1).unwrap().lines().next().unwrap();
    says(&folder, &["test", "tickets.lid", "never_oversold", "--order", number], 1, &["with name = \"\"", "changes sold"]);
}

// @spec RACE-001, RACE-002
#[test]
fn a_bug_that_one_order_meets_is_found() {
    let test = "\ntest {\n  const queue: Queue<Int> = Queue(limit: 2)\n  together {\n    queue.put(1)\n    queue.finish()\n  }\n  queue.waiting == 1\n}\n";
    let folder = Folder::with("tickets.lid", safe() + test);
    says(&folder, &["check", "tickets.lid"], 1, &["in one order of its tasks", "comes after this queue was finished", "queue.finish()", "finishes queue"]);
}

// @spec RACE-010
#[test]
fn race_tries_many_new_orders() {
    let folder = Folder::with("tickets.lid", safe());
    says(&folder, &["test", "tickets.lid", "--race"], 0, &["1 test (1 run)"]);
    says(&folder, &["test", "tickets.lid", "--race", "--orders", "200"], 0, &[]);
    folder.write("tickets.lid", TICKETS);
    says(&folder, &["test", "tickets.lid", "--race"], 1, &["in one order of its tasks"]);
    says(&folder, &["test", "tickets.lid", "--orders", "many"], 2, &["--orders takes a number"]);
}

// ---- Libraries that are watched ----

/// A program that calls `bump` of `own.c` in two tasks.
fn counting(c: &str, says: &str) -> Folder {
    let folder = Folder::new();
    folder.write("own.c", c);
    std::fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/own.c.c.types.lid", "typings for c \"own.c\"\n\nfn bump(by: Int32) -> Int32\n");
    folder.write("try.lid", twice("own.c", says));
    folder
}

fn twice(library: &str, says: &str) -> String {
    format!("{TOP}\nimport bump from c \"{library}\" for Try\n{says}\ntest {{\n  together {{\n    const a = try bump(by: 1)\n    const b = try bump(by: 1)\n  }}\n  a > 0 and b > 0\n}}\n")
}

const RACY: &str = "static int total;\nint bump(int by) { total += by; return total; }\n";

/// ThreadSanitizer is not there on Windows, which the list says.
const WATCHED: &str = if cfg!(windows) { "own.c was not watched for data races, since Lidra cannot do that on Windows yet" } else { "own.c was watched for data races" };

// @spec RACE-020, RACE-022, RACE-024
#[test]
fn a_data_race_in_a_library_with_source_fails_the_test() {
    for says in ["  together\n", "  together\n  unsafe \"Tried.\"\n"] {
        let folder = counting(RACY, says);
        says_ok(&folder, &["test", "try.lid"]);
        if cfg!(windows) {
            crate::says(&folder, &["test", "try.lid", "--race"], 0, &[WATCHED]);
            continue;
        }
        let said = says_failing(&folder);
        assert!(said.contains("test failed: own.c has a data race\n") && said.contains("own.c:2  bump ") && said.contains(" total"), "{said}");
    }
    let right = "#include <pthread.h>\nstatic int total;\nstatic pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;\nint bump(int by) { pthread_mutex_lock(&lock); int now = total += by; pthread_mutex_unlock(&lock); return now; }\n";
    let folder = counting(right, "  together\n");
    says(&folder, &["test", "try.lid", "--race"], 0, &[WATCHED]);
    let folder = counting(RACY, "");
    says(&folder, &["test", "try.lid", "--race"], 0, &["own.c needs no watching for data races, since it is sealed"]);
}

// @spec RACE-020, CLIB-032
#[test]
fn a_watched_library_runs_functions_of_the_program() {
    let folder = counting("int bump(int (*by)(int)) { int all = 0; for (int i = 0; i < 20; i++) all += by(i); return all; }\n", "  together\n");
    folder.write("typings/own.c.c.types.lid", "typings for c \"own.c\"\n\nfn bump(by: fn(Int32) -> Int32) -> Int32\n");
    folder.write("try.lid", twice("own.c", "  together\n").replace("bump(by: 1)", "bump(fn(n) { n })"));
    says(&folder, &["test", "try.lid", "--race"], 0, &[WATCHED]);
}

fn says_ok(folder: &Folder, args: &[&str]) {
    let said = says(folder, args, 0, &[]);
    assert!(!said.contains("data race"), "{said}");
}

fn says_failing(folder: &Folder) -> String {
    says(folder, &["test", "try.lid", "--race"], 1, &[])
}

// @spec RACE-021, RACE-022
#[test]
#[cfg(target_os = "linux")]
fn a_data_race_in_a_ready_built_library_is_a_warning() {
    let folder = Folder::new();
    folder.write("shaky.c", RACY);
    folder.write("shaky.h", "int bump(int by);\n");
    let made = std::process::Command::new("clang").current_dir(&folder.0).args(["-shared", "-fPIC", "-O1", "-o", "libshaky.so", "shaky.c"]).status().unwrap();
    assert!(made.success());
    folder.write("packages.lid", "packages for Try\n  c \"shaky\" from system\n");
    std::fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/shaky.c.types.lid", "typings for c \"shaky\"\n\nfn bump(by: Int32) -> Int32\n");
    folder.write("try.lid", twice("shaky", "  together\n"));
    let race = |path: Option<&str>| {
        let mut command = folder.command();
        command.args(["test", "try.lid", "--race"]).env("CPATH", &folder.0).env("LIBRARY_PATH", &folder.0).env("LD_LIBRARY_PATH", &folder.0);
        if let Some(path) = path {
            command.env("LIDRA_VALGRIND", path);
        }
        ran(&mut command)
    };
    let done = race(None);
    assert_eq!(done.code, 0, "{}{}", done.out, done.err);
    assert!(done.err.contains("warning: shaky may have a data race, says Valgrind") && done.err.contains("bump in libshaky.so writes total"), "{}", done.err);
    assert!(done.out.contains("shaky was watched for data races by Valgrind, which can only warn"), "{}", done.out);
    let done = race(Some("no-such-valgrind"));
    assert_eq!(done.code, 0, "{}{}", done.out, done.err);
    assert!(done.out.contains("shaky was not watched for data races, since Valgrind is missing. Install it: sudo apt install valgrind"), "{}", done.out);
}
