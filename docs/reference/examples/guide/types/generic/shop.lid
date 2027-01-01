module Shop "Take orders for tea."

type Page<T> {
  items: List<T>
  number: Int
}

type Tree<T> = Leaf | Branch(left: Tree<T>, item: T, right: Tree<T>)

fn main(terminal: system.Terminal) {
  const page = Page(items: ["tea", "cake"], number: 1)
  const tree: Tree<Int> = Branch(left: Leaf, item: 3, right: Leaf)
  terminal.print("{page.items.count} on page {page.number}")
  terminal.print(if tree is Leaf { "empty" } else { "not empty" })
}
