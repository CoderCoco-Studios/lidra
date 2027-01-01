//! Default inputs of Kotlin functions, with a library that Kotlin's compiler made.

mod common;

use common::*;
use std::fs;
use std::process::Command;

const START: &str = "module Try \"Try something.\"\n";

/// Some machines give every JVM settings, which it then speaks of.
fn quiet(command: &mut Command) -> Ran {
    ["JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS", "JDK_JAVA_OPTIONS"].iter().for_each(|name| {
        command.env_remove(name);
    });
    ran(command)
}

fn lidra(folder: &Folder, words: &[&str]) -> Ran {
    quiet(folder.command().args(words))
}

fn write(folder: &Folder, names: &str, code: &str) {
    folder.write("try.lid", format!("{START}\nimport {names} from java \"org.shop:shop\"\n\nfn run(terminal: system.Terminal) fails JavaError {{\n{code}}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    JavaError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n"));
}

fn add(folder: &Folder) {
    let ran = lidra(folder, &["add", "java", "org.shop:shop", "from", "shop-1.0.jar"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
}

/// A program beside the Kotlin library.
fn program(names: &str, code: &str) -> Folder {
    let folder = Folder::new();
    fs::write(folder.0.join("shop-1.0.jar"), include_bytes!("kotlin/shop.jar")).unwrap();
    write(&folder, names, code);
    add(&folder);
    folder
}

/// The lines of the typings that have these names, and what the program prints.
fn both(names: &str, code: &str) -> (String, String) {
    let folder = program(names, code);
    let checked = lidra(&folder, &["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}{}\n{}", checked.out, checked.err, typings(&folder));
    let ran = lidra(&folder, &["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}\n{}", ran.out, typings(&folder));
    (typings(&folder), ran.out)
}

fn typings(folder: &Folder) -> String {
    fs::read_to_string(folder.0.join("typings/org.shop-shop.java.types.lid")).unwrap_or_default()
}

fn has(typings: &str, line: &str) {
    assert!(typings.lines().any(|one| one == line), "{line}\n{typings}");
}

// @spec JAVA-021, JAVA-022, JAVA-023
#[test]
fn a_constructor_leaves_out_what_has_a_default() {
    let (typings, out) = both("Order", "  const order = try Order(\"tea\")\n  terminal.print(try order.get_note())\n  terminal.print(\"{try order.get_count()}\")\n");
    has(&typings, "fn Order(item: Text) -> Order");
    assert_eq!(out, "1 of tea\n1\n");
    // The last is worked out from the others.
    let (typings, out) = both("Order", "  terminal.print(try Order(\"tea\", count: 3).get_note())\n");
    has(&typings, "fn Order(item: Text, options { count: Int32 }) -> Order");
    assert_eq!(out, "3 of tea\n");
    // One can be given without those before it.
    let (typings, out) = both("Order", "  const order = try Order(\"tea\", order_note: \"mine\")\n  terminal.print(\"{try order.get_note()} {try order.get_count()}\")\n");
    has(&typings, "fn Order(item: Text, options { order_note: Text }) -> Order");
    assert_eq!(out, "mine 1\n");
}

// @spec JAVA-021, JAVA-022
#[test]
fn a_function_uses_the_defaults_that_kotlin_works_out() {
    let (typings, out) = both("Order", "  const order = try Order(\"tea\", count: 2)\n  terminal.print(try order.priced(10.0))\n  terminal.print(try order.priced(10.0, off: 1.0))\n  terminal.print(try order.priced(10.0, tax: 0.0))\n");
    has(&typings, "fn Order.priced(each: Float, options { off: Float, tax: Float }) -> Text");
    assert_eq!(out, "2 of tea for 22.0\n2 of tea for 20.0\n2 of tea for 20.0\n");
}

// @spec JAVA-021, JAVA-022, JAVA-023
#[test]
fn functions_of_a_file_and_those_added_to_a_type_have_defaults_too() {
    let (typings, out) = both("ShopKt, Order", "  terminal.print(try ShopKt.greet(\"zoë\"))\n  terminal.print(try ShopKt.greet(\"zoë\", marks: 7))\n  const order = try Order(\"tea\")\n  terminal.print(try ShopKt.sent(order))\n  terminal.print(try ShopKt.sent(order, java_to: \"work\"))\n");
    has(&typings, "fn ShopKt..greet(name: Text, options { marks: Int32 }) -> Text");
    has(&typings, "fn ShopKt..sent(it: Order, options { java_to \"to\": Text }) -> Text");
    assert_eq!(out, "hello zoë 3\nhello zoë 7\n1 of tea to home\n1 of tea to work\n");
}

// @spec JAVA-021, JAVA-022
#[test]
fn a_function_that_takes_any_number_has_defaults_before_them() {
    let (typings, out) = both("Order", "  const order = try Order(\"tea\")\n  terminal.print(try order.lines())\n");
    has(&typings, "fn Order.lines() -> Text");
    assert_eq!(out, "- 1 of tea\n");
    let (_, out) = both("Order", "  const order = try Order(\"tea\")\n  terminal.print(try order.lines(more: [\"milk\", \"jam\"]))\n");
    assert_eq!(out, "- 1 of tea, - milk, - jam\n");
    let (_, out) = both("Order", "  const order = try Order(\"tea\")\n  terminal.print(try order.lines(more: [\"milk\"], before: \"* \"))\n");
    assert_eq!(out, "* 1 of tea, * milk\n");
}

// @spec JAVA-021, JAVA-022
#[test]
fn a_needed_input_after_a_default_is_given_by_its_name() {
    let (typings, out) = both("Order", "  const order = try Order(\"tea\")\n  terminal.print(try order.show(text: \"hey\"))\n");
    has(&typings, "fn Order.show(text \"text\": Text) -> Text");
    assert_eq!(out, "hey\n");
    let (_, out) = both("Order", "  const order = try Order(\"tea\")\n  terminal.print(try order.show(text: \"hey\", loud: true))\n");
    assert_eq!(out, "hey!\n");
    // Another function of the same name has defaults of its own.
    let (_, out) = both("Order", "  const order = try Order(\"tea\")\n  terminal.print(try order.show(4))\n  terminal.print(try order.show(4, times: 5))\n");
    assert_eq!(out, "8\n20\n");
}

// @spec JAVA-021, JAVA-022
#[test]
fn defaults_come_from_the_class_or_interface_that_has_them() {
    let (typings, out) = both("Fence, Wall", "  terminal.print(try Fence().paint())\n  terminal.print(try Fence().paint(coats: 3))\n  terminal.print(try Wall(name: \"shed\").paint(color: \"blue\"))\n");
    has(&typings, "fn Fence.paint(options { color: Text, coats: Int32 }) -> Text");
    has(&typings, "fn Wall(options { name: Text }) -> Wall");
    assert_eq!(out, "tall fence red 1\ntall fence red 3\nshed blue 1\n");
}

// @spec JAVA-021, JAVA-022
#[test]
fn more_than_32_inputs_have_defaults() {
    let (typings, out) = both("Wide", "  const wide = try Wide()\n  terminal.print(\"{try wide.sum()} {try wide.sum(a33: 10)} {try wide.sum(a01: 5, a34: 0)}\")\n  terminal.print(\"{try Wide(b: 10).sum()}\")\n");
    has(&typings, "fn Wide(options { b: Int32 }) -> Wide");
    has(&typings, "fn Wide.sum(options { a01: Int32, a33: Int32, a34: Int32 }) -> Int32");
    assert_eq!(out, "38 65 40\n46\n");
}

// @spec JAVA-024
#[test]
fn notes_that_cannot_be_read_make_every_input_needed_and_the_check_says_so() {
    let folder = Folder::new();
    let work = Folder::new();
    // A Kotlin of the future, as far as Lidra can see.
    fs::create_dir_all(work.0.join("org/shop")).unwrap();
    fs::write(work.0.join("shop.jar"), include_bytes!("kotlin/shop.jar")).unwrap();
    work.write("org/shop/Later.java", "package org.shop;\n@kotlin.Metadata(k = 1, mv = {9, 0, 0}, d1 = {\"\\0x\"}, d2 = {\"x\"})\npublic class Later {\n  public Later() {}\n  public static String join(String one, int two) { return one + two; }\n}\n");
    assert_eq!(quiet(Command::new("javac").current_dir(&work.0).args(["--release", "17", "-g", "-cp", "shop.jar", "-d", "made", "org/shop/Later.java"])).code, 0);
    assert_eq!(quiet(Command::new("jar").current_dir(&work.0).args(["--update", "--file", "shop.jar", "-C", "made", "."])).code, 0);
    fs::copy(work.0.join("shop.jar"), folder.0.join("shop-1.0.jar")).unwrap();
    write(&folder, "Later", "  terminal.print(try Later.join(one: \"a\", two: 2))\n");
    add(&folder);
    let says = "\nKotlin's notes in Later of org.shop:shop are of a version that Lidra does not know, so every input has to be given";
    for _ in 0..2 {
        let ran = lidra(&folder, &["check", "try.lid"]);
        assert_eq!(ran.code, 0, "{}", ran.err);
        assert!(ran.out.contains(says), "{}", ran.out);
    }
    has(&typings(&folder), "fn Later..join(one: Text, two: Int32) -> Text");
    // What can be read is not spoken of.
    fs::remove_dir_all(folder.0.join("typings")).unwrap();
    write(&folder, "Order", "  terminal.print(try Order(\"tea\").get_note())\n");
    let ran = lidra(&folder, &["check", "try.lid"]);
    assert!(ran.code == 0 && !ran.out.contains("Kotlin's notes"), "{}{}", ran.out, ran.err);
}
