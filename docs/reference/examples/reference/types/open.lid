goal Open "Show a type parameter that nothing settles."

module Open for Open

fn none<T>() -> List<T> { [] }

fn count() -> Int {
  const items = none()
  items.count
}
