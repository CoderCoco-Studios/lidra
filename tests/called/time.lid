goal Time "Try 100% of \{odd\} names \"here\"."

module Time for Time

export error Err(errors: Text, said: Int) "It is {errors}, 100% {said} of \{none\}."

export type Pair {
  key: Int
  string: Text
  type_: Bool
}

export type Vec = None_ | Error_(message: Text)

export type Out {
  func: List<Pair>
}

export const nil: Text = "\u{1}\u{2028}x"

export fn some(
  string: Text,
  err: Int,
  source: Int,
  out: Out,
  put_list: Bool,
  len: Int,
  errors: Text,
  self: Int,
  crate: Int,
  _: Map<Int, Bool>,
) -> Out
  fails Err
{
  if put_list {
    fail Err(
      errors: "{string}{errors}",
      said: err + source + len + self + crate,
    )
  }
  out
}

export fn pair(
  func: fn(int: Int) -> Option<Int>,
  type_: Option<Int> = Some(3),
) -> Option<Int> {
  match func(1) {
    None => type_
    Some(n) => Some(n)
  }
}

export fn pick(fmt: Vec, other: Option<Vec>, more: Vec = None_) -> Option<Vec> {
  if fmt == more { other } else { None }
}
