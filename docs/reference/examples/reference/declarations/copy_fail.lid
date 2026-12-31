goal CopyFail "Show a copy of a part without its errors."

module CopyFail for CopyFail

type Dated {
  made: Int
  changed: Option<Int>
  rule in_order "Nothing changes before it is made." {
    (changed else made) >= made
  }
}

fn touch<T: Dated>(item: T, today: Int) -> T { item.copy(changed: Some(today)) }
