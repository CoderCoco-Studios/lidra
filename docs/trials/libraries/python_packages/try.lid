module Try "Try something."

import open, new as new_image from python "Pillow" module "PIL.Image"
  access Files
import array, zeros from python "numpy"
import BeautifulSoup from python "beautifulsoup4"
import Template from python "Jinja2"
import slugify from python "python-slugify"
import markdown from python "Markdown"
import parse from python "python-dateutil"
import safe_load, dump from python "PyYAML"

fn run(terminal: system.Terminal) fails PythonError, WrongKind {
  const made = try new_image(mode: "RGB", size: [640, 480], color: "red")
  try made.save("big.png")
  const photo = try open("big.png")
  try photo.thumbnail([320, 240])
  try photo.save(fp: "small.png", format: "PNG")
  terminal.print("{try photo.width()} {try photo.height()}")
  const numbers = try array([1.5, 2.0, 4.0])
  terminal.print("{try numbers.ndim()}")
  const total: Float = try Any.read(numbers.sum())
  terminal.print("sum {total}")
  const all: List<Float> = try Any.read(numbers.tolist())
  terminal.print("{all.count} {try zeros(3).size()}")
  const page = try BeautifulSoup(
    markup: "<p class='a'>Hi <b>zoë</b></p>",
    features: "html.parser",
  )
  terminal.print(try page.get_text())
  const tags = try page.find_all("b")
  terminal.print("{tags.count}")
  const read: Map<Text, Int> = try Any.read(safe_load("a: 1"))
  const a = read["a"] else 0
  terminal.print("a is {a}")
  const template = try Template("Hi \{\{ name \}\}!")
  terminal.print(try template.render(kwargs: ["name": "zoë"]))
  terminal.print(try slugify(text: "Crème brûlée", separator: "_"))
  terminal.print(try markdown("# Hi *you*"))
  const at = try parse("5 Jan 2027 9:30Z")
  terminal.print(at.to_text())
  terminal.print(try dump(["x", "y"]))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    PythonError | WrongKind as problem => system.exit(
      1,
      saying: problem.message,
    )
  }
}
