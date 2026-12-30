goal Facts "State what each function of Text gives."

module Facts for Facts

test "naïve".characters == ["n", "a", "ï", "v", "e"]
test "👍🏽".characters.count == 1
test "e\u{301}".characters.count == 1
test "🇫🇷🇯🇵".characters == ["🇫🇷", "🇯🇵"]
test "".characters.is_empty()

test "👍🏽".bytes.count == 8
test "tea".bytes.count == 3
test "tea".bytes.to_hex() == "746561"

test "Straße ÉCOLE".lowercase() == "straße école"
test "tea 42".lowercase() == "tea 42"

test "straße école".uppercase() == "STRASSE ÉCOLE"
test "ﬁ".uppercase() == "FI"

test "The quick-brown fox's 42 hats, -5 naïve.".words() == [
  "The",
  "quick",
  "brown",
  "fox's",
  "42",
  "hats",
  "5",
  "naïve",
]
test "'quoted'".words() == ["quoted"]
test "   ".words().is_empty()

test "one\ntwo\r\nthree\n".lines() == ["one", "two", "three"]
test "one\n\ntwo".lines() == ["one", "", "two"]
test "".lines().is_empty()
test "\n".lines() == [""]

test "a,b,,c".split(",") == ["a", "b", "", "c"]
test "a, b".split(", ") == ["a", "b"]
test "".split(",") == [""]
test "abc".split("") == ["a", "b", "c"]
test "abc".split("x") == ["abc"]

test "tea".contains("ea")
test not "Tea".contains("tea")
test "tea".contains("")

test "tea".starts_with("te")
test not "tea".starts_with("ea")
test "tea".starts_with("")

test "tea".ends_with("ea")
test not "tea".ends_with("te")

test "0427".is_digit()
test not "-5".is_digit()
test not "4.2".is_digit()
test not "٣".is_digit()
test not "".is_digit()

test "Éa".is_letter()
test "naïve".is_letter()
test not "a1".is_letter()
test not "a b".is_letter()
test not "".is_letter()

test " \t\n".is_space()
test "\u{a0}".is_space()
test not " a ".is_space()
test not "".is_space()

test "".is_empty()
test not " ".is_empty()

test "  tea \n".trimmed() == "tea"
test "a  b".trimmed() == "a  b"
test "\u{a0}tea".trimmed() == "\u{a0}tea"

test "banana".replace(each: "an", with: "AN") == "bANANa"
test "aaa".replace(each: "aa", with: "a") == "aa"
test "a-b-c".replace(each: "-", with: "") == "abc"
test "abc".replace(each: "", with: "x") == "abc"
test "abc".replace(each: "z", with: "x") == "abc"

test "key=value=more".after("=") == Some("value=more")
test "key=".after("=") == Some("")
test "key".after("=") == None
test "key".after("") == Some("key")

test "key=value=more".before("=") == Some("key")
test "=value".before("=") == Some("")
test "key".before("=") == None

test "7".padded(to: 3, with: "0") == "007"
test "12345".padded(to: 3, with: "0") == "12345"
test "7".padded(to: 4, with: "ab") == "aba7"
test "7".padded(to: 3, with: "") == "7"
test "é".padded(to: 3, with: ".") == "..é"

test "tea".padded_end(to: 6, with: ".") == "tea..."
test "tea".padded_end(to: 6, with: "ab") == "teaaba"
test "tea".padded_end(to: 2, with: ".") == "tea"

test "apple" < "apples"
test "Zebra" < "apple"
test "10" < "9"
test "e" < "é"
test "é" != "e\u{301}"
test "tea" == "tea"
test least(a: "pear", b: "apple") == "apple"
