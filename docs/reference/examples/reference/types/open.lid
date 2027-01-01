module Open "Show a type parameter that nothing settles."

fn none<T>() -> List<T> { [] }

fn count() -> Int {
  const items = none()
  items.count
}
