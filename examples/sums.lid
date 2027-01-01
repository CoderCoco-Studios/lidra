module Sums "Work out a sum typed after the program's name, in math-class order."
  rule times_first "Multiplying and dividing happen before adding and taking away."
  rule brackets_first "What is in brackets is worked out first."
  rule says_what "A sum that cannot be read names the part that is wrong."

type Sign = Plus | Minus | Times | Over

type Token = Digits(value: Decimal) | Mark(sign: Sign) | Open | Close

type Sum =
  | Number(value: Decimal)
  | Negative(of: Sum)
  | Both(left: Sum, sign: Sign, right: Sum)

type Read {
  sum: Sum
  rest: List<Token>
}

error BadSum(found: Text) "Did not expect {found}."

fn token_for(character: Text) -> Option<Token> fails BadSum {
  match character {
    " " => None
    "+" => Some(Mark(Plus))
    "-" => Some(Mark(Minus))
    "*" => Some(Mark(Times))
    "/" => Some(Mark(Over))
    "(" => Some(Open)
    ")" => Some(Close)
    _ => fail BadSum(character)
  }
}

fn amount(digits: Text) -> Decimal fails BadSum {
  match Decimal(digits) {
    number => number
    NotANumber => fail BadSum(digits)
  }
}

fn tokens_of(line: Text) -> List<Token> fails BadSum {
  var tokens: List<Token> = []
  var digits = ""
  for character in "{line} ".characters {
    if character.is_digit() or character == "." {
      digits = "{digits}{character}"
      continue
    }
    if digits != "" {
      tokens = tokens.add(Digits(try amount(digits)))
      digits = ""
    }
    if try token_for(character) is Some(token) { tokens = tokens.add(token) }
  }
  tokens
}
test tokens_of("12*(3)") == [Digits(12), Mark(Times), Open, Digits(3), Close]

recursive fn added(tokens: List<Token>) -> Read fails BadSum
  keeps times_first
{
  var so_far = try multiplied(tokens)
  while so_far.rest is [Mark(sign), ..rest] and sign is Plus | Minus {
    const next = try multiplied(rest)
    const joined = Both(left: so_far.sum, sign, right: next.sum)
    so_far = Read(sum: joined, rest: next.rest)
  }
  so_far
}

recursive fn multiplied(tokens: List<Token>) -> Read fails BadSum {
  var so_far = try single(tokens)
  while so_far.rest is [Mark(sign), ..rest] and sign is Times | Over {
    const next = try single(rest)
    const joined = Both(left: so_far.sum, sign, right: next.sum)
    so_far = Read(sum: joined, rest: next.rest)
  }
  so_far
}

recursive fn single(tokens: List<Token>) -> Read fails BadSum
  keeps brackets_first
  ends "At a number, or at something that cannot be read."
{
  match tokens {
    [Digits(value), ..rest] => Read(sum: Number(value), rest)
    [Mark(Minus), ..rest] => {
      const inner = try single(rest)
      Read(sum: Negative(inner.sum), rest: inner.rest)
    }
    [Open, ..rest] => {
      const inner = try added(rest)
      match inner.rest {
        [Close, ..beyond] => Read(sum: inner.sum, rest: beyond)
        _ => fail BadSum("a missing )")
      }
    }
    [other, .._] => fail BadSum(shown(other))
    [] => fail BadSum("the end")
  }
}

fn shown(token: Token) -> Text {
  match token {
    Digits(value) => "{value}"
    Mark(Plus) => "+"
    Mark(Minus) => "-"
    Mark(Times) => "*"
    Mark(Over) => "/"
    Open => "("
    Close => ")"
  }
}

fn tree(line: Text) -> Sum fails BadSum
  keeps says_what
{
  const whole = try added(tokens_of(line))
  match whole.rest {
    [] => whole.sum
    [extra, .._] => fail BadSum(shown(extra))
  }
}
test says_what: tree("2 + * 3") fails BadSum("*")
test tree("(2") fails BadSum("a missing )")

recursive fn worth(sum: Sum) -> Decimal fails DivideByZero
  ends "At a number, which holds no other sum."
{
  match sum {
    Number(value) => value
    Negative(of) => try -worth(of)
    Both(left, sign, right) => {
      const a = try worth(left)
      const b = try worth(right)
      match sign {
        Plus => a + b
        Minus => a - b
        Times => a * b
        Over => try a / b
      }
    }
  }
}
test times_first: worth(tree("2 + 3 * 4")) == 14
test brackets_first: worth(tree("(2 + 3) * 4")) == 20
test worth(tree("-(1 + 1)")) == -2
test worth(tree("1 / 0")) fails DivideByZero
test for any a in -1000 to 1000, b in -1000 to 1000 {
  worth(Both(left: Number(a), sign: Plus, right: Number(b))) == a + b
}

fn run(terminal: system.Terminal, settings: system.Settings)
  fails BadSum, DivideByZero
{
  const answer = try worth(tree(settings.words.join(" ")))
  terminal.print("{answer}")
}

fn main(terminal: system.Terminal, settings: system.Settings) exits 1 {
  match run(terminal, settings) {
    BadSum | DivideByZero as problem => system.exit(1, saying: problem.message)
  }
}
