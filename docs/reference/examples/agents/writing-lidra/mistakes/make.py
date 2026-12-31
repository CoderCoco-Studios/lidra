"""Writes one wrong program per folder and saves what `lidra check` (or the command
named) says, in message.txt beside it. Run: python3 make.py"""
import os, subprocess, sys
TOP = 'goal Shop "Sell tea."\n\nmodule Shop for Shop\n\n'
PRICE = 'fn price(cost: Decimal, count: Int) -> Decimal { cost * count }\n'
SELL = 'error Sold "That seat is sold."\n\nfn sell(seat: Int) -> Int fails Sold {\n  if seat == 1 { fail Sold }\n  seat\n}\n'
CASES = {
 'positional': TOP + PRICE + 'test price(2.50, 2) == 5\n',
 'no_try': TOP + SELL + 'fn twice(seat: Int) -> Int fails Sold { sell(seat) * 2 }\n',
 'option': TOP + 'fn first(names: List<Text>) -> Text { names[0] }\n',
 'unused_add': TOP + 'fn more(names: List<Text>) -> List<Text> {\n  names.add("Ann")\n  names\n}\n',
 'and_or': TOP + 'fn fits(a: Bool, b: Bool, c: Bool) -> Bool { a and b or c }\n',
 'divide': TOP + 'fn half(count: Int) -> Int { count / 2 }\n',
 'comment': TOP + '// the price of tea\n' + PRICE,
 'is_error': TOP + SELL + 'fn free(seat: Int) -> Bool { sell(seat) is Sold }\n',
 'null': TOP + 'fn nothing() -> Option<Text> { null }\n',
 'ternary': TOP + 'fn most_of(a: Int, b: Int) -> Int { a > b ? a : b }\n',
 'arrow': TOP + 'fn doubled(all: List<Int>) -> List<Int> { all.map(x => x * 2) }\n',
 'throw': TOP + SELL + 'fn again(seat: Int) -> Int fails Sold { throw Sold }\n',
 'class': TOP + 'class Tea { name: Text }\n',
 'word_name': TOP + 'fn move(from: Int, to: Int) -> Int { to - from }\n',
 'match_misses': TOP + SELL + 'error Closed "The shop is closed."\n\nfn open_sell(seat: Int) -> Int fails Sold, Closed {\n  if seat == 0 { fail Closed }\n  try sell(seat)\n}\n\nfn cost(seat: Int) -> Int {\n  match open_sell(seat) {\n    sold => sold * 10\n    Sold => 0\n  }\n}\n',
 'top_var': TOP + 'var sold = 0\n',
 'plus_text': TOP + 'fn greeting(name: Text) -> Text { "Hello, " + name }\n',
 'dots': TOP + 'fn sum() -> Int {\n  var all = 0\n  for n in 0..10 { all += n }\n  all\n}\n',
 'recursion': TOP + 'fn count_down(n: Int) -> Int {\n  if n <= 0 { return 0 }\n  count_down(n - 1)\n}\n',
 'fails_missing': TOP + SELL + 'fn twice(seat: Int) -> Int { try sell(seat) * 2 }\n',
 'else_error': TOP + SELL + 'fn safe(seat: Int) -> Int { sell(seat) else 0 }\n',
 'change_const': TOP + 'fn sum(all: List<Int>) -> Int {\n  const total = 0\n  for n in all { total += n }\n  total\n}\n',
 'mutate': TOP + 'fn more(names: List<Text>) -> List<Text> {\n  names.push("Ann")\n  names\n}\n',
 'equals': TOP + 'fn same(a: Int, b: Int) -> Bool { a === b }\n',
 'not_bang': TOP + 'fn none(names: List<Text>) -> Bool { !names.is_empty() }\n',
 'andand': TOP + 'fn both(a: Bool, b: Bool) -> Bool { a && b }\n',
 'semicolon': TOP + 'fn one() -> Int { const a = 1; a }\n',
 'let': TOP + 'fn one() -> Int {\n  let a = 1\n  a\n}\n',
 'return_type_missing': TOP + 'fn one() { 1 }\n',
 'string_single': TOP + "fn name() -> Text { 'Ann' }\n",
 'increment': TOP + 'fn up(n: Int) -> Int {\n  var m = n\n  m++\n  m\n}\n',
 'wrong_file': 'goal Other "Sell tea."\n\nmodule Other for Other\n\n' + PRICE,
 'no_goal': 'module Shop\n\n' + PRICE,
 'state_outside': 'goal Shop "Sell tea."\n\napp Shop for Shop\n  state sold: Int = 0\n\nfn sell_one() { sold += 1 }\n',
 'test_main': TOP + 'fn main(terminal: Terminal) { terminal.print("tea") }\ntest main(Terminal.mock()) == 0\n',
 'json_braces': TOP + 'fn body() -> Text { "{"tea": 1}" }\n',
 'if_no_else': TOP + 'fn size(n: Int) -> Text { if n > 5 { "big" } }\n',
 'while_change': TOP + 'fn shout(names: List<Text>) -> List<Text> {\n  for name in names { name = name.uppercase() }\n  names\n}\n',
 'int_text': TOP + 'fn label(n: Int) -> Text { "n" + n.to_text() }\n',
 'access': TOP + 'fn stamp() -> Time { Clock.now() }\n',
 'int_parse': TOP + 'fn number(text: Text) -> Int { Int(text) }\n',
 'named_wrong_order': TOP + PRICE + 'test price(count: 2, cost: 2.50) == 5\n',
 'length': TOP + 'fn size(names: List<Text>) -> Int { names.length }\n',
}
CASES['rule_untested'] = ('goal Shop "Sell tea."\n  rule never_free "Tea always costs something."\n\nmodule Shop for Shop\n\n' + 'fn price(cost: Decimal, count: Int) -> Decimal\n  keeps never_free\n{\n  cost * count\n}\n', 'test')
for name, case in CASES.items():
    code, command = case if isinstance(case, tuple) else (case, 'check')
    os.makedirs(name, exist_ok=True)
    open(f'{name}/shop.lid', 'w').write(code)
    open(f'{name}/original.txt', 'w').write(code)
    ran = subprocess.run(['lidra', command, 'shop.lid'], cwd=name, capture_output=True, text=True)
    open(f'{name}/message.txt', 'w').write(f'$ lidra {command} shop.lid\n{ran.stdout}{ran.stderr}[exit {ran.returncode}]\n')
