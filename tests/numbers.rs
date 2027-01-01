//! Decimal numbers: docs/intent/types and docs/intent/apps.

mod common;
use common::*;

/// A whole number is an Int unless a Decimal is asked for, and these are about Decimals.
fn equal(pairs: &[(&str, &str)]) {
    let tests: String = pairs.iter().enumerate().map(|(at, (left, right))| format!("fn a{at}() -> Decimal {{ {left} }}\ntest \"{{a{at}()}}\" == \"{right}\"\n")).collect();
    passes(&tests);
}

const TOO_BIG: &str = "9999999999999999999999999999999999";

// @spec APP-050
#[test]
fn works_out_sums_in_the_usual_order() {
    equal(&[
        ("2 + 3 * 4", "14"),
        ("(2 + 3) * 4", "20"),
        ("10 - 4 - 3", "3"),
        ("2 - 3 * -4", "14"),
        ("16 / 4 / 2", "2"),
        ("-(1 + 2)", "-3"),
        ("-(-2)", "2"),
        ("3-1", "2"),
    ]);
}

// @spec TYPE-006
#[test]
fn is_exact_up_to_34_digits() {
    equal(&[
        ("0.1 + 0.2", "0.3"),
        ("1.10 * 1.10", "1.21"),
        ("1 - 0.9999999999999999999999999999999999", "0.0000000000000000000000000000000001"),
        ("1111111111111111111111111111111111 + 2222222222222222222222222222222222", "3333333333333333333333333333333333"),
        ("12345678901234567 * 98765432109876543", "1219326311370217861743636654061881"),
    ]);
    equal(&[("99999999999999999 * 99999999999999999", "9999999999999999800000000000000001")]);
}

// @spec TYPE-007
#[test]
fn rounds_the_35th_digit_to_the_nearest_with_ties_to_even() {
    equal(&[
        ("1 / 3", "0.3333333333333333333333333333333333"),
        ("2 / 3", "0.6666666666666666666666666666666667"),
        ("1000000000000000000000000000000000 + 0.5", "1000000000000000000000000000000000"),
        ("1000000000000000000000000000000001 + 0.5", "1000000000000000000000000000000002"),
        ("1000000000000000000000000000000000 + 0.51", "1000000000000000000000000000000001"),
        ("9999999999999999999999999999999999 + 1", "10000000000000000000000000000000000"),
        ("1000000000000000000000000000000000 - 0.04", "1000000000000000000000000000000000"),
        ("1000000000000000000000000000000000 - 0.06", "999999999999999999999999999999999.9"),
        ("1000000000000000000000000000000000 * 1000 + 1", "1000000000000000000000000000000000000"),
    ]);
}

// @spec APP-051
#[test]
fn shows_numbers_plainly() {
    equal(&[
        ("2.50", "2.5"),
        ("100", "100"),
        ("0.0", "0"),
        ("-0", "0"),
        ("0 * -5", "0"),
        ("007", "7"),
        ("0.00000001", "0.00000001"),
        ("100000000000 * 100000000000 * 100000000000 * 100000000000", "100000000000000000000000000000000000000000000"),
    ]);
}

// @spec APP-052
#[test]
fn rounds_to_a_number_of_places() {
    equal(&[
        ("(2.345).round(2)", "2.34"),
        ("(2.355).round(2)", "2.36"),
        ("(-2.5).round(0)", "-2"),
        ("(3.5).round(0)", "4"),
        ("(0.4).round(0)", "0"),
        ("(-0.4).round(0)", "0"),
        ("(12.5).round(9)", "12.5"),
        ("(9.99).round(1)", "10"),
        ("(1234).round(0)", "1234"),
    ]);
    equal(&[("(1234.5).round(-2)", "1200"), ("(1.5).round(99999)", "1.5")]);
    has(&problems("fn a(n: Decimal) -> Decimal { n.round(1.5) }"), "3: round needs an Int, but got a Decimal");
    has(&problems("fn a(n: Decimal) -> Decimal { n.round() }"), "3: round needs 1 value, but got 0");
    has(&problems("fn a(n: Text) -> Decimal { n.round(1) }"), "3: a Text cannot round");
    has(&problems("fn a(n: Decimal) -> Decimal { n.rond(1) }"), "  try: round");
}

// @spec APP-053
#[test]
fn reads_a_number_from_a_text() {
    let read = |text: &str, number: &str| format!("test Decimal(\"{text}\") == {number}\n");
    passes(
        &[("12", "12"), (" -3.5  ", "-3.5"), (".5", "0.5"), ("5.", "5"), ("-0", "0"), ("0000000000000000000000000000000000000001", "1"), (TOO_BIG, TOO_BIG)]
            .map(|(text, number)| read(text, number))
            .concat(),
    );
    for text in ["", " ", ".", "-", "+3", "--3", "- 3", "1.2.3", "1 2", "1e5", "NaN", "٣", "0x1", "12345678901234567890123456789012345", "1\\n"] {
        passes(&format!("test Decimal(\"{text}\") fails NotANumber"));
    }
    passes("fn a(b: Text) -> Text { match Decimal(b) { n => \"{n}\"\nNotANumber => \"no\" } }\ntest a(\"4\") == \"4\"\ntest a(\"x\") == \"no\"");
    has(&problems("test Decimal(\"  a b \") == 1"), "  Decimal(\"  a b \") gave back NotANumber: \"a b\" is not a number.");
    has(&problems("test Decimal(true) == 1"), "3: Decimal needs a Text or a number, but got a Bool");
}

#[test]
fn rejects_a_number_written_wrongly() {
    has(&problems("test Decimal(1) == 12345678901234567890123456789012345"), "3: a Decimal holds up to 34 digits");
    has(&problems("test 1a == 1"), "3: a name cannot start with a digit: 1a");
    has(&problems("test 1.2.3 == 1"), "3: expected what to use of it, such as count, but found 3");
    has(&problems("test \"a\" + 1 == 1"), "3: + adds numbers, but got a Text. To join texts, put them in braces");
    has(&problems("test -\"a\" == 1"), "3: - needs a number, but got a Text");
}

// @spec TYPE-004, ERR-023
#[test]
fn a_number_too_big_to_hold_ends_a_program_without_an_app() {
    let square = "fn a(n: Decimal) -> Decimal { n * n }\nfn big(n: Decimal) -> Decimal { a(a(a(a(a(a(a(a(n)))))))) }\n";
    let folder = Folder::with("try.lid", format!("{TOP}{square}fn main(t: system.Terminal) {{\n  t.print(\"{{big({TOO_BIG})}}\")\n}}"));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str()), (101, ""));
    assert_eq!(ran.err, format!("try.lid:3:31: n * n is too big for a Decimal\n{GOAL}"));
    has(&problems(&format!("{square}test big({TOO_BIG}) == 1")), "5: this test stopped before it finished");
}

// @spec APP-058
#[test]
fn compares_numbers_by_value() {
    passes("test 2.50 == 2.5");
    let shown = problems("test 1 + 1 == 3");
    has(&shown, "  1 + 1 gave 2");
    has(&shown, "  expected 3");
    has(&problems("test 1 == \"1\""), "3: == compares two of the same type, but this one compares an Int with a Text");
}
