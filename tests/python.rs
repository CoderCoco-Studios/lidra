//! Calling Python libraries: a Python that runs beside the program.

mod common;

use common::*;
use std::fs;

const START: &str = "module Try \"Try something.\"\n";

/// A Python file beside the program.
const TOOLS: &str = r#"
import asyncio
import dataclasses
import datetime
import decimal
import enum
import io
import os
import threading
import time
from typing import AsyncIterator, Callable, IO, Iterator, Literal, NamedTuple, Optional, TypedDict, Union


def loud(text: str) -> str:
    return text.upper() + '!'


def pid() -> int:
    return os.getpid()


@dataclasses.dataclass
class Person:
    first_name: str
    last_name: Optional[str] = None


class Spot(NamedTuple):
    x: int
    y: float


class Pet(TypedDict):
    name: str


class Color(enum.Enum):
    RED = 1
    DARK_BLUE = 2


def swap(person: Person) -> Person:
    return Person(person.last_name or '', person.first_name)


def shift(spot: Spot) -> Spot:
    return Spot(spot.x + 1, spot.y / 2)


def named(pet: Pet) -> str:
    return pet['name']


def pair(name: str, count: int) -> tuple[str, int]:
    return name, count


def sizes(size: tuple[int, int]) -> str:
    return type(size).__name__


def other(color: Color) -> Color:
    return Color.RED if color is Color.DARK_BLUE else Color.DARK_BLUE


def counts(words: list[str]) -> dict[str, int]:
    return {word: len(word) for word in words}


def by_number(words: list[str]) -> dict[int, str]:
    return {len(word): word for word in words}


def only(numbers: set[int]) -> set[int]:
    return {number for number in numbers if number > 1}


def upto(end: int) -> Iterator[int]:
    yield from range(end)


def later(date: datetime.date, by: datetime.timedelta) -> datetime.date:
    return date + by


def moment(at: datetime.datetime) -> datetime.datetime:
    return at + datetime.timedelta(days=1)


def third(price: decimal.Decimal) -> decimal.Decimal:
    return price / 4


def back(data: bytes) -> bytes:
    return data[::-1]


def size_of(file: IO[bytes]) -> int:
    return len(file.read())


def maybe(there: bool) -> Optional[str]:
    return 'yes' if there else None


def join(words: list[str], between: str = '-', *, end: str = '') -> str:
    return between.join(words) + end


def tag(text: str, *, by: str, using: Callable[[str], str]) -> str:
    return f'<{by}>{using(text)}'


def most(*numbers: int, **names: int) -> str:
    return f'{max(numbers, default=0)} {sorted(names.items())}'


def big() -> int:
    return 2 ** 70


def either(value: Union[str, bytes]) -> str:
    return type(value).__name__


def mode(how: Literal['fast', 'slow']) -> str:
    return how


class Broken(ValueError):
    pass


def refuse(kind: str) -> str:
    if kind == 'broken':
        raise Broken('it broke')
    if kind == 'key':
        raise KeyError('zoe')
    return kind


class Box:
    made = 0

    def __init__(self, name: str, room: int = 3) -> None:
        self.name = name
        self.room = room
        Box.made += 1

    def __enter__(self) -> 'Box':
        return self

    def __exit__(self, *_: object) -> None:
        self.close()

    def close(self) -> None:
        print(f'closed {self.name}')

    def bigger(self) -> 'Box':
        return Box(self.name + '+', self.room * 2)

    @classmethod
    def count(cls) -> int:
        return cls.made

    @property
    def title(self) -> str:
        return self.name.title()

    def __getitem__(self, at: int) -> str:
        return self.name[at]

    def __str__(self) -> str:
        return f'Box {self.name}'


class Shelf:
    def __init__(self, box: Box) -> None:
        self.box = box

    def first(self) -> str:
        return self.box.name


class Shop(Box):
    def shelf(self) -> Shelf:
        return Shelf(self)

    def close(self) -> None:
        self.name = 'closed'


def boxes(count: int) -> list[Box]:
    return [Box(f'b{number}') for number in range(count)]


def read(path: str) -> str:
    with open(path) as file:
        return file.read()


def start() -> int:
    return os.system('true')


def connect() -> str:
    import socket

    socket.create_connection(('127.0.0.1', 9))
    return 'connected'


def each(words: list[str], change: Callable[[str], str]) -> list[str]:
    return [change(word) for word in words]


def tell(words: list[str], done: Callable[[str, int], None]) -> None:
    for number, word in enumerate(words):
        done(word, number)


def slow(name: str) -> str:
    time.sleep(1)
    return name


async def wait(name: str) -> str:
    await asyncio.sleep(1)
    return name


def crash() -> int:
    os._exit(3)


def noisy() -> int:
    print('printed')
    return 1


def plain(name, times=2, end='.'):
    return ' '.join([name] * times) + end
"#;

/// A program that imports these from a file beside it.
fn program(names: &str, says: &str, code: &str) -> Folder {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  needs python 3.10\n");
    folder.write("tools.py", TOOLS);
    let says = if says.is_empty() { String::new() } else { format!("\n  {says}") };
    folder.write("try.lid", format!("{START}\nimport {names} from python \"tools.py\"{says}\n\n{code}"));
    // Writes the typings first, which the tool says.
    let checked = folder.lidra(&["check", "try.lid"]);
    assert_eq!(checked.code, 0, "{}{}\n{}", checked.out, checked.err, typings(&folder));
    folder
}

fn main_of(code: &str) -> String {
    format!("fn run(terminal: system.Terminal) fails PythonError {{\n{code}}}\n\nfn main(terminal: system.Terminal) exits 1 {{\n  match run(terminal) {{\n    PythonError as problem => system.exit(1, saying: problem.message)\n  }}\n}}\n")
}

fn prints(names: &str, code: &str) -> String {
    let ran = program(names, "", &main_of(code)).lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
    ran.out
}

fn typings(folder: &Folder) -> String {
    fs::read_to_string(folder.0.join("typings/tools.py.python.types.lid")).unwrap_or_default()
}

// @spec IMP-046, PY-001, PY-010
#[test]
fn a_program_calls_a_function_of_a_file() {
    let folder = program("loud", "", &main_of("  terminal.print(try loud(\"zoë \\\"x\\\"\"))\n"));
    assert_eq!(typings(&folder), "typings for python \"tools.py\"\n\nfn loud(text: Text) -> Text\n");
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "ZOË \"X\"!\n", ""));
}

// @spec PKG-003, PY-010
#[test]
fn all_libraries_share_one_python() {
    let folder = program("pid", "", "import getpid from python \"os\"\n\nfn run(terminal: system.Terminal) fails PythonError {\n  const same = try pid() == getpid()\n  terminal.print(if same { \"one\" } else { \"two\" })\n}\n\nfn main(terminal: system.Terminal) exits 1 {\n  match run(terminal) {\n    PythonError as problem => system.exit(1, saying: problem.message)\n  }\n}\n");
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "one\n", ""));
}

// @spec PY-002
#[test]
fn records_and_choices_cross() {
    let said = prints(
        "swap, Person, shift, Spot, named, Pet, pair, other, Color",
        "\
  const it = try swap(Person(first_name: \"A\", last_name: Some(\"B\")))
  const last = it.last_name else \"\"
  terminal.print(\"{it.first_name} {last}\")
  const spot = try shift(Spot(x: 1, y: 3.0))
  terminal.print(\"{spot.x} {spot.y}\")
  terminal.print(try named(Pet(name: \"rex\")))
  const both = try pair(name: \"n\", count: 4)
  terminal.print(\"{both.first} {both.second}\")
  match try other(Red) {
    Red => terminal.print(\"red\")
    DarkBlue => terminal.print(\"blue\")
  }
",
    );
    assert_eq!(said, "B A\n2 1.5\nrex\nn 4\nblue\n");
}

// @spec PY-002
#[test]
fn lists_maps_and_sets_cross() {
    let said = prints(
        "counts, by_number, only, upto, sizes, maybe",
        "\
  const sizes_of = try counts([\"a\", \"bcd\"])
  const size = sizes_of[\"bcd\"] else 0
  terminal.print(\"{size}\")
  const names = try by_number([\"a\", \"bcd\"])
  terminal.print(names[3] else \"none\")
  const some = try only(Set([1, 2, 3]))
  terminal.print(\"{some.count}\")
  terminal.print((try upto(4)).map(fn(it) { \"{it}\" }).join(\" \"))
  terminal.print(try sizes([3, 4]))
  terminal.print((try maybe(true)) else \"none\")
  terminal.print((try maybe(false)) else \"none\")
",
    );
    assert_eq!(said, "3\nbcd\n2\n0 1 2 3\ntuple\nyes\nnone\n");
}

// @spec PY-002
#[test]
fn dates_money_and_bytes_cross() {
    let said = prints(
        "later, moment, third, back, size_of",
        "\
  const day = Date(year: 2027, month: 1, day: 30)
  terminal.print(try later(date: day, by: 48.hours).to_text())
  const next = try moment(Time(946728000.5))
  if next == Time(946814400.5) { terminal.print(\"next\") }
  terminal.print(\"{try third(0.30)}\")
  terminal.print((try back(\"abc\".bytes)).to_hex())
  const size = try size_of(\"abc\".bytes)
  terminal.print(\"{size}\")
",
    );
    assert_eq!(said, "2027-02-01\nnext\n0.075\n636261\n3\n");
}

// @spec PY-002, PY-004
#[test]
fn an_input_with_a_default_is_left_out_or_named() {
    let folder = program(
        "join",
        "",
        &main_of("  terminal.print(try join([\"a\", \"b\"]))\n  terminal.print(try join(words: [\"a\", \"b\"], end: \"?\"))\n"),
    );
    assert_eq!(typings(&folder), "typings for python \"tools.py\"\n\nfn join(words: List<Text>, options { end: Text }) -> Text\n");
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "a-b\na-b?\n", ""));
}

// @spec PY-002
#[test]
fn an_input_that_python_takes_by_name_only_goes_by_name() {
    let folder = program("tag", "", &main_of("  terminal.print(try tag(text: \"a\", by: \"b\", using: fn(it) { \"{it}!\" }))\n"));
    assert_eq!(typings(&folder), "typings for python \"tools.py\"\n\nfn tag(text: Text, by \"by\": Text, using \"using\": fn(Text) -> Text) -> Text\n");
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "<b>a!\n", ""));
}

const FORMS: &str = "from typing import overload\n\n\n@overload\ndef size(it: str) -> str: ...\n@overload\ndef size(it: int, times: int) -> int: ...\ndef size(it, times=1):\n    return it * times\n";

// @spec IMP-043, IMP-044
#[test]
fn a_second_form_of_a_function_gets_a_name_of_its_own() {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  needs python 3.10\n");
    folder.write("tools.py", FORMS);
    let code = |names: &str, second: &str| folder.write("try.lid", &format!("module Try \"Try something.\"\n\nimport {names} from python \"tools.py\"\n\n{}", main_of(&format!("  terminal.print(\"{{try size(it: 3, times: 2)}}\")\n{second}"))));
    code("size", "");
    assert_eq!(folder.lidra(&["run", "try.lid"]).out, "Wrote typings/tools.py.python.types.lid\n6\n");
    assert_eq!(typings(&folder), "typings for python \"tools.py\"\n\nfn size(it: Int, times: Int) -> Int\n");
    code("size", "  terminal.print(try size(\"a\"))\n");
    let said = folder.lidra(&["check", "try.lid"]).err;
    assert!(said.contains("  another form: fn size_of_text \"size\"(it: Text) -> Text\n  try: write that line in typings/tools.py.python.types.lid, import size_of_text too, and call it here\n"), "{said}");
    folder.write("typings/tools.py.python.types.lid", &format!("{}fn size_of_text \"size\"(it: Text) -> Text\n", typings(&folder)));
    code("size, size_of_text", "  terminal.print(try size_of_text(\"a\"))\n");
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("6\na\n", ""));
}

// @spec PY-002, PY-004
#[test]
fn an_input_with_a_default_may_stand_without_a_name() {
    let folder = program("plain, most", "", &main_of("  terminal.print(try plain(\"a\"))\n  terminal.print(try most([1, 5, 2]))\n"));
    assert!(typings(&folder).contains("fn plain(name: Any) -> Text\n  guess\n") && typings(&folder).contains("fn most(each numbers: List<Int>) -> Text\n"), "{}", typings(&folder));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "a a.\n5 []\n", ""));
}

// @spec PY-002
#[test]
fn names_of_the_callers_own_go_in_a_map() {
    let folder = program("most", "", &main_of("  terminal.print(try most(names: [\"zoe\": 3]))\n"));
    assert_eq!(typings(&folder), "typings for python \"tools.py\"\n\nfn most(options { names \"**names\": Map<Text, Int> }) -> Text\n");
    assert_eq!(folder.lidra(&["run", "try.lid"]).out, "0 [('zoe', 3)]\n");
}

// @spec PY-002
#[test]
fn one_of_several_kinds_goes_by_the_call() {
    assert_eq!(prints("either, mode", "  terminal.print(try either(\"a\".bytes))\n  terminal.print(try mode(\"fast\"))\n"), "bytes\nfast\n");
}

// @spec PY-005
#[test]
fn a_number_too_big_for_int_fails_the_call() {
    let ran = program("big", "", &main_of("  terminal.print(\"{try big()}\")\n")).lidra(&["run", "try.lid"]);
    assert_eq!(ran.code, 1);
    assert!(ran.err.contains("big") && ran.err.contains("1180591620717411303424"), "{}", ran.err);
}

// @spec PY-006
#[test]
fn an_array_is_held_and_copied_where_the_typings_say_so() {
    // One that says what numpy's says of itself, as far as the helper looks.
    let numpy = "class generic:\n  def __init__(self, it: float) -> None:\n    self.it = it\n  def item(self) -> float:\n    return self.it\n\nclass ndarray:\n  def __init__(self, all: list[float]) -> None:\n    self.all = all\n  def tolist(self) -> list[float]:\n    return self.all\n  def twice(self) -> 'ndarray':\n    return ndarray([one * 2 for one in self.all])\n  def total(self) -> float:\n    return generic(sum(self.all))\n\ndef array(all: list[float]) -> ndarray:\n  return ndarray(all)\n";
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  needs python 3.10\n");
    folder.write("numpy.py", numpy);
    folder.write("try.lid", format!("{START}\nimport array from python \"numpy.py\"\n\n{}", main_of("  const both = try array([1.5, 2.0]).twice()\n  terminal.print(\"{try both.total()}\")\n  terminal.print(\"{(try both.tolist()).count}\")\n")));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.lines().rev().take(2).collect::<Vec<_>>()), (0, vec!["2", "7"]), "{}{}", ran.out, ran.err);
}

/// A numpy of a few lines, over the memory that it is given.
const NUMPY: &str = r#"
class ndarray:
    def __init__(self, view) -> None:
        self.view = view


def frombuffer(buffer, dtype='f8', count=-1, offset=0) -> ndarray:
    size = int(dtype[1:])
    letter = {'f8': 'd', 'i8': 'q', 'u1': 'B', 'f4': 'f'}[dtype]
    return ndarray(memoryview(buffer)[offset:offset + count * size].cast('B').cast(letter))
"#;

/// Functions that take big lists. `Numbers` is what one says that takes arrays.
const SUMS: &str = r#"
import os
from typing import Union

import numpy

# Counts what goes through the pipes from here on.
moved = 0
read, write = os.read, os.write


def reads(file: int, most: int) -> bytes:
    global moved
    data = read(file, most)
    moved += len(data)
    return data


def writes(file: int, data: bytes) -> int:
    global moved
    moved += len(data)
    return write(file, data)


os.read, os.write = reads, writes


def quiet() -> str:
    return 'quietly' if moved < 20000 else f'{moved} bytes'

Numbers = Union[numpy.ndarray, list[float]]
kept: list = []


def total(all: Numbers) -> float:
    return sum(all.view if isinstance(all, numpy.ndarray) else all)


def kind(all: Numbers) -> str:
    return type(all).__name__


def spoil(all: Numbers) -> float:
    view = all.view if isinstance(all, numpy.ndarray) else all
    view[0] = -1.0
    return view[0]


def keep(all: Numbers) -> None:
    kept.append(all)


def first() -> float:
    return kept[0].view[0]


def forget() -> None:
    kept.clear()


def plain(all: list[float]) -> str:
    all.append(1.0)
    return f'{type(all).__name__} {len(all)} {all[1]}'


def kinds(all: list[int]) -> str:
    return f'{type(all).__name__} {type(all[0]).__name__} {all[-1]}'


def halves(count: int) -> list[float]:
    return [number / 2 for number in range(count)]


def odd(count: int) -> list[float]:
    return [float('nan'), float('inf'), -0.0, *range(count)]


def upto(count: int) -> list[int]:
    return list(range(count))


def huge(count: int) -> list[int]:
    return [2 ** 70] * count


def crash() -> None:
    os._exit(3)


def back(data: bytes) -> bytes:
    return data[::-1]


def table(count: int) -> dict[str, list[float]]:
    return {'a': [0.5] * count, 'b': [1.5] * 3}
"#;

/// A program that imports these.
fn big(names: &str, code: &str) -> Ran {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  needs python 3.10\n");
    folder.write("numpy.py", NUMPY);
    folder.write("sums.py", SUMS);
    let mut main = main_of(code);
    if code.contains(".whole()") {
        main = main
            .replace("fails PythonError", "fails PythonError, TooBig")
            .replace("    PythonError as", "    PythonError | TooBig as");
    }
    folder.write("try.lid", format!("{START}\nimport {names} from python \"sums.py\"\n\nfn numbers(count: Int) -> List<Float> {{\n  var made: List<Float> = []\n  for at in 1 to count {{ made = made.add(Float(at) + 0.5) }}\n  made\n}}\n\n{main}"));
    // Writes the typings first, which the tool says.
    folder.lidra(&["check", "try.lid"]);
    folder.lidra(&["run", "try.lid"])
}

fn big_prints(names: &str, code: &str, out: &str) {
    let ran = big(names, code);
    assert_eq!((ran.code, quietly(&ran.out).as_str(), ran.err.as_str()), (0, out, ""));
}

/// What a program printed. Lists are shared on Linux alone, so elsewhere the bytes that went
/// as a message are no fault.
fn quietly(out: &str) -> String {
    match out.trim_end().strip_suffix(" bytes").and_then(|rest| rest.rsplit_once(' ')) {
        Some((rest, _)) if !cfg!(target_os = "linux") => format!("{rest} quietly\n"),
        _ => out.into(),
    }
}

/// What a library that takes arrays gets.
const ARRAY: &str = if cfg!(target_os = "linux") { "ndarray" } else { "list" };

// @spec PY-016
#[test]
fn a_library_that_takes_arrays_gets_one_over_a_big_list() {
    big_prints("kind, total", "  const few = numbers(100)\n  const many = numbers(20000)\n  terminal.print(\"{try kind(few)} {try kind(many)} {try total(many)}\")\n", &format!("list {ARRAY} 200020000\n"));
}

// @spec PY-017
#[test]
fn what_a_library_writes_into_an_array_stays_with_it() {
    big_prints("kind, spoil", "  const many = numbers(20000)\n  terminal.print(\"{try spoil(many)} {many[0] else 0.0} {try kind(many)}\")\n", &format!("-1 1.5 {ARRAY}\n"));
}

// @spec PY-018
#[cfg(target_os = "linux")]
#[test]
fn an_array_that_a_library_keeps_stays_as_it_was() {
    let code = "  var many = numbers(20000)\n  try keep(many)\n  many[0] = 9.0\n  terminal.print(\"{try first()} {many[0] else 0.0}\")\n  try forget()\n  many = many.add(3.0)\n  terminal.print(\"{try total(many)}\")\n";
    big_prints("first, forget, keep, total", code, "1.5 9\n200020010.5\n");
}

// @spec PY-019
#[test]
fn a_big_list_goes_to_a_library_that_wants_a_list_as_one() {
    let code = "  const many = numbers(20000)\n  const whole: List<Int> = try many.map(fn(it) { try it.floor().whole() })\n  terminal.print(\"{try plain(many)}, {try kinds(whole)}, {many.count} {try quiet()}\")\n";
    big_prints("quiet, kinds, plain", code, "list 20001 2.5, list int 20000, 20000 quietly\n");
}

// @spec PY-019
#[test]
fn a_big_list_comes_back_without_a_message() {
    let code = "  var all = try halves(20000)\n  all = all.add(7.0)\n  all[0] = 5.0\n  const whole = try upto(20000)\n  const both = try table(20000)\n  const few = both[\"b\"] else []\n  const many = both[\"a\"] else []\n  terminal.print(\"{all.count} {all[0] else 0.0} {all[3] else 0.0} {all[20000] else 0.0}, {whole[19999] else 0}, {few.count} {many[19999] else 0.0} {try quiet()}\")\n";
    big_prints("halves, quiet, table, upto", code, "20001 5 1.5 7, 19999, 3 0.5 quietly\n");
}

// @spec PY-019, TYPE-043
#[test]
fn a_big_list_keeps_every_number_as_it_is() {
    let code = "  const all = try odd(20000)\n  terminal.print(\"{all[0] else 1.0} {all[1] else 1.0} {1.0 / (all[2] else 1.0)} {all[4] else 0.0} {all.count}\")\n";
    big_prints("odd", code, "NaN Infinity -Infinity 1 20003\n");
    let ran = big("huge", "  terminal.print(\"{(try huge(10000)).count}\")\n");
    assert!(ran.code == 1 && ran.err.contains("[0]") && ran.err.contains("too big"), "{}", ran.err);
}

// @spec PY-019
#[test]
fn big_bytes_cross_without_a_message() {
    let code = "  const data = numbers(20000).map(fn(it) { \"{it}\" }).join(\",\").bytes\n  const turned = try back(data)\n  terminal.print(\"{turned.count} {turned[turned.count - 1] else 0} {data.count} {try quiet()}\")\n";
    big_prints("back, quiet", code, "148893 49 148893 quietly\n");
}

// @spec PY-018, PY-019, LIB-003
#[test]
fn a_big_list_outlives_the_python_that_made_it() {
    let code = "  var all = try halves(20000)\n  try keep(all)\n  match crash() {\n    PythonError => terminal.print(\"crashed\")\n  }\n  all[1] = 4.0\n  const next = try halves(20000)\n  terminal.print(\"{all[1] else 0.0} {all[3] else 0.0} {next[1] else 0.0}\")\n";
    big_prints("crash, halves, keep", code, "crashed\n4 1.5 0.5\n");
}

// @spec PY-019, TYPING-005
#[test]
fn a_big_list_comes_out_of_an_any_without_a_message() {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  needs python 3.10\n");
    folder.write("numpy.py", NUMPY);
    folder.write("sums.py", SUMS);
    fs::create_dir(folder.0.join("typings")).unwrap();
    folder.write("typings/sums.py.python.types.lid", "typings for python \"sums.py\"\n\nfn halves(count: Int) -> Any\n\nfn table(count: Int) -> Any\n\nfn quiet() -> Text\n");
    let code = "  const all: List<Float> = try Any.read(halves(20000))\n  const said = try quiet()\n  const whole: Map<Text, Json> = try Any.read(table(9000))\n  terminal.print(\"{all.count} {all[3] else 0.0} {whole.count} {said}\")\n";
    folder.write("try.lid", format!("{START}\nimport halves, quiet, table from python \"sums.py\"\n\n{}", main_of(code).replace("fails PythonError", "fails PythonError, WrongKind").replace("    PythonError as", "    PythonError | WrongKind as")));
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, quietly(&ran.out).as_str(), ran.err.as_str()), (0, "20000 1.5 2 quietly\n", ""));
}

// @spec PY-020
#[cfg(target_os = "linux")]
#[test]
fn only_a_program_with_python_keeps_lists_where_others_can_see_them() {
    let maps = |import: &str, call: &str| {
        let folder = Folder::new();
        folder.write("project.lid", "project Try\n  needs python 3.10\n");
        folder.write("sums.py", "def one(all: list[float]) -> int:\n    return len(all)\n");
        folder.write("try.lid", format!("{START}{import}\nfn run(terminal: system.Terminal, files: system.Files) fails NoSuchFile, FileError{} {{\n  var all: List<Float> = []\n  for at in 1 to 20000 {{ all = all.add(Float(at)) }}\n  const seen = try files.read_text(\"/proc/self/maps\")\n{call}  terminal.print(\"{{all.count}}\")\n  terminal.print(seen)\n}}\n{}", if call.is_empty() { "" } else { ", PythonError" }, main_for(if call.is_empty() { "NoSuchFile, FileError" } else { "NoSuchFile, FileError, PythonError" }).replace("terminal: system.Terminal)", "terminal: system.Terminal, files: system.Files)").replace("run(terminal)", "run(terminal, files)")));
        let ran = folder.lidra(&["run", "try.lid"]);
        assert_eq!((ran.code, ran.err.as_str()), (0, ""), "{}", ran.out);
        assert!(ran.out.contains("20000\n") && ran.out.contains("[stack]"), "{}", ran.out);
        ran.out.contains("lidra-lists")
    };
    assert!(!maps("", ""));
    assert!(maps("import one from python \"sums.py\"\n", "  terminal.print(\"{try one(all)}\")\n"));
}

// @spec PY-002, PY-007
#[test]
fn a_class_is_held_and_closed_by_its_last_holder() {
    let folder = program(
        "Box, boxes",
        "",
        &main_of(
            "\
  const box = try Box(name: \"ann\", room: 2)
  const other = try box.bigger()
  terminal.print(\"{try other.room()} {try other.title()} {try box.item(1)} {try box.to_text()}\")
  terminal.print(\"{try Box.count()}\")
  for one in try boxes(2) { terminal.print(try one.name()) }
",
        ),
    );
    assert!(typings(&folder).contains("type Box freed by close\n"), "{}", typings(&folder));
    let ran = folder.lidra(&["run", "try.lid"]);
    let mut closed: Vec<&str> = ran.err.lines().collect();
    closed.sort_unstable();
    assert_eq!((ran.code, ran.out.as_str(), closed), (0, "4 Ann+ n Box ann\n2\nb0\nb1\n", vec!["closed ann", "closed ann+", "closed b0", "closed b1"]));
}

// @spec IMP-048
#[test]
fn what_others_came_from_is_closed_after_them() {
    assert_eq!(prints("Shop", "  const shelf = try Shop(\"tea\").shelf()\n  terminal.print(try shelf.first())\n"), "tea\n");
}

// @spec PY-008
#[test]
fn an_exception_is_an_error_with_its_parts() {
    let code = "\
fn main(terminal: system.Terminal) {
  match refuse(\"broken\") {
    PythonError(library, name, said, trace) => {
      terminal.print(\"{library} {name}: {said}\")
      if trace.contains(\"tools.py\") and trace.contains(\"raise Broken\") { terminal.print(\"where\") }
    }
    text => terminal.print(text)
  }
  match refuse(\"key\") {
    PythonError(name, said) => terminal.print(\"{name}: {said}\")
    text => terminal.print(text)
  }
}
";
    let ran = program("refuse", "", code).lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "tools.py Broken: it broke\nwhere\nKeyError: there is no 'zoe'\n", ""));
}

// @spec PY-009
#[test]
fn an_error_line_takes_the_classes_that_come_from_its_class_too() {
    let code = "\
error BadInput \"bad input\"

fn main(terminal: system.Terminal) {
  match refuse(\"broken\") {
    BadInput => terminal.print(\"bad input\")
    PythonError(said) => terminal.print(said)
    text => terminal.print(text)
  }
}
";
    let ran = program("refuse", "error ValueError as BadInput", code).lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "bad input\n", ""));
}

// @spec PY-013
#[test]
fn a_library_reaches_only_what_its_import_allows() {
    let code = |call: &str| main_of(&format!("  const got = {call}\n  terminal.print(\"{{got}}\")\n"));
    let cases = [("read", "try read(\"try.lid\")", "reach files", "access Files"), ("start", "try start()", "run programs", "access Programs"), ("connect", "try connect()", "reach the network", "access Network")];
    for (name, call, what, line) in cases {
        let ran = program(name, "", &code(call)).lidra(&["run", "try.lid"]);
        assert_eq!((ran.code, ran.err.as_str()), (1, format!("tools may not {what} here. Its import needs: {line}\n").as_str()));
        let ran = program(name, line, &code(call)).lidra(&["run", "try.lid"]);
        assert!(!ran.err.contains("may not"), "{}", ran.err);
    }
}

// @spec IMP-030, IMP-031, IMP-033
#[test]
fn a_library_calls_functions_of_the_program() {
    let said = prints("each, tell, loud", "  terminal.print(try loud(\"a\"))\n  const all = try each(words: [\"a\", \"b\"], change: fn(word) { \"{word}{word}\" })\n  terminal.print(all.join(\" \"))\n  try tell(words: [\"x\", \"y\"], done: fn(word, number) { terminal.print(\"{word}{number}\") })\n");
    assert_eq!(said, "A!\naa bb\nx0\ny1\n");
}

// @spec IMP-032
#[test]
fn an_error_in_a_given_function_ends_the_call_with_it() {
    let code = "\
error Stop(at: Text) \"stopped at {at}\"

fn main(terminal: system.Terminal) {
  match each(words: [\"a\", \"b\"], change: fn(word) { if word == \"b\" { fail Stop(at: word) } else { word } }) {
    Stop(at) => terminal.print(\"stopped at {at}\")
    PythonError(said) => terminal.print(said)
    all => terminal.print(all.join(\"\"))
  }
}
";
    let ran = program("each", "", code).lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "stopped at b\n", ""));
}

/// How long a program with three calls at once takes, in thousandths of a second.
fn three(name: &str, says: &str) -> u128 {
    let code = main_of(&format!("  const all = try [\"a\", \"b\", \"c\"].map_together(fn(it) {{ try {name}(it) }})\n  terminal.print(all.join(\"\"))\n"));
    let folder = program(name, says, &code);
    assert_eq!(folder.lidra(&["build", "try.lid"]).err, "");
    let start = std::time::Instant::now();
    let ran = ran(&mut std::process::Command::new(folder.0.join("try")));
    assert_eq!((ran.out.as_str(), ran.err.as_str()), ("abc\n", ""));
    start.elapsed().as_millis()
}

// @spec PY-012
#[test]
fn calls_run_one_at_a_time_unless_the_import_or_the_function_says_more() {
    let times = [three("slow", ""), three("slow", "together"), three("wait", "")];
    assert!(times[0] >= 3000 && times[1] < 3000 && times[2] < 3000, "{times:?}");
}

// @spec PY-015
#[test]
fn a_crash_gives_an_error_and_the_next_call_a_fresh_python() {
    let code = "\
fn run(terminal: system.Terminal) fails PythonError {
  match crash() {
    PythonError(said) => terminal.print(said)
    number => terminal.print(\"{number}\")
  }
  terminal.print(try loud(\"still\"))
}

fn main(terminal: system.Terminal) exits 1 {
  match run(terminal) {
    PythonError as problem => system.exit(1, saying: problem.message)
  }
}
";
    let ran = program("crash, loud", "", code).lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "Python stopped with exit code 3 while tools ran crash\nSTILL!\n", ""));
}

#[test]
fn what_a_library_prints_goes_to_standard_error() {
    let ran = program("noisy", "", &main_of("  terminal.print(\"{try noisy()}\")\n")).lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "1\n", "printed\n"));
}

// @spec PY-001
#[test]
fn without_hints_the_defaults_and_the_code_say_what_they_can() {
    let folder = program("plain", "", &main_of("  terminal.print(try plain(name: \"a\", times: 3))\n"));
    assert_eq!(typings(&folder), "typings for python \"tools.py\"\n\nfn plain(name: Any, options { times: Int }) -> Text\n  guess\n");
    assert_eq!(folder.lidra(&["run", "try.lid"]).out, "a a a.\n");
}

// @spec PY-011
#[test]
fn what_the_machine_has_installed_is_not_found() {
    let folder = program("loud", "", &main_of("  terminal.print(try loud(\"a\"))\n"));
    folder.write("tools.py", "try:\n    import leaked\nexcept ImportError:\n    leaked = None\n\ndef loud(text: str) -> str:\n    return 'leaked' if leaked else 'alone'\n");
    fs::create_dir(folder.0.join("leaked")).unwrap();
    folder.write("leaked/leaked.py", "");
    let ran = ran(folder.command().args(["run", "try.lid"]).env("PYTHONPATH", folder.0.join("leaked")));
    assert_eq!((ran.code, ran.out.as_str()), (0, "alone\n"), "{}", ran.err);
}

// @spec PY-010, LIB-006
#[test]
fn python_cannot_be_unsafe() {
    let folder = Folder::new();
    folder.write("project.lid", "project Try\n  needs python 3.10\n");
    folder.write("tools.py", TOOLS);
    folder.write("try.lid", format!("{START}\nimport loud from python \"tools.py\"\n  unsafe \"It is quick.\"\n\n{}", main_of("  terminal.print(try loud(\"a\"))\n")));
    let ran = folder.lidra(&["check", "try.lid"]);
    assert!(ran.code == 1 && format!("{}{}", ran.out, ran.err).contains("Python runs beside the program, so its import cannot be unsafe"), "{}{}", ran.out, ran.err);
}

// ---- Packages ----

/// Puts a package beside the program, ready-made as registries have them.
fn wheel(folder: &Folder, name: &str, version: &str, needs: &str, files: &[(&str, &str)]) -> String {
    let file = format!("{}-{version}-py3-none-any.whl", name.replace('-', "_"));
    let about = format!("{}-{version}.dist-info", name.replace('-', "_"));
    let needs = if needs.is_empty() { String::new() } else { format!("Requires-Dist: {needs}\n") };
    let mut all: Vec<(String, String)> = files.iter().map(|(path, text)| (path.to_string(), text.to_string())).collect();
    all.push((format!("{about}/METADATA"), format!("Metadata-Version: 2.1\nName: {name}\nVersion: {version}\n{needs}")));
    all.push((format!("{about}/WHEEL"), "Wheel-Version: 1.0\nGenerator: test\nRoot-Is-Purelib: true\nTag: py3-none-any\n".into()));
    let record: String = all.iter().map(|(path, _)| format!("{path},,\n")).collect();
    all.push((format!("{about}/RECORD"), format!("{record}{about}/RECORD,,\n")));
    let mut pack = std::process::Command::new(if cfg!(windows) { "python" } else { "python3" });
    pack.args(["-c", "import sys, zipfile\nwith zipfile.ZipFile(sys.argv[1], 'w') as file:\n    for at in range(2, len(sys.argv), 2): file.writestr(sys.argv[at], sys.argv[at + 1])"]).arg(folder.0.join(&file));
    pack.args(all.iter().flat_map(|(path, text)| [path, text]));
    assert_eq!(ran(&mut pack).err, "");
    file
}

const HELLO_PY: &str = "def hello(name: str) -> str:\n    return f'hello {name}'\n";

/// A program that imports `hello` from a package that `lidra add` put in.
fn with_package(says: &str, files: &[(&str, &str)]) -> Folder {
    let folder = Folder::new();
    let file = wheel(&folder, "big-greet", "1.2", "", files);
    folder.write("try.lid", format!("{START}\nimport hello from python \"big-greet\"{says}\n\n{}", main_of("  terminal.print(try hello(\"zoë\"))\n")));
    let ran = folder.lidra(&["add", "python", "big-greet", "from", &file]);
    assert_eq!((ran.code, ran.out.as_str()), (0, "Added big-greet 1.2.\n"), "{}", ran.err);
    folder
}

fn text_of(folder: &Folder, name: &str) -> String {
    fs::read_to_string(folder.0.join(name)).unwrap_or_default()
}

// @spec PKG-004, PKG-007, PKG-021, PKG-035, PY-003
#[test]
fn a_package_is_added_locked_and_its_module_found() {
    let folder = with_package("", &[("greet/__init__.py", ""), ("greet/words.py", HELLO_PY), ("greet/other.py", "from greet.words import hello\n")]);
    let listed = text_of(&folder, "project.lid");
    assert!(listed.starts_with("project Try\n  needs python 3.") && listed.ends_with("\n  python \"big-greet\" 1.2 from \"big_greet-1.2-py3-none-any.whl\"\n"), "{listed}");
    let lock = text_of(&folder, "packages.lock");
    assert!(lock.starts_with("python \"big-greet\" 1.2 \"lidra-") && lock.lines().count() == 1, "{lock}");
    let ran = folder.lidra(&["check", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    assert_eq!(text_of(&folder, "typings/big-greet.python.types.lid"), "typings for python \"big-greet\" module \"greet.words\"\n\nfn hello(name: Text) -> Text\n");
    let ran = folder.lidra(&["run", "try.lid"]);
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "hello zoë\n", ""));
    assert_eq!(folder.lidra(&["remove", "python", "big-greet"]).out, "Removed big-greet.\n");
    assert_eq!(text_of(&folder, "packages.lock"), "");
}

// @spec PY-003
#[test]
fn a_name_that_several_modules_have_needs_the_module() {
    let files = [("greet/__init__.py", ""), ("greet/words.py", HELLO_PY), ("greet/loud.py", "def hello(name: str) -> str:\n    return name.upper()\n")];
    let folder = with_package("", &files);
    let ran = folder.lidra(&["check", "try.lid"]);
    let said = format!("{}{}", ran.out, ran.err);
    assert!(ran.code == 1 && said.contains("several modules of big-greet have hello: greet.loud, greet.words") && said.contains("try: from python \"big-greet\" module \"greet.loud\""), "{said}");
    let folder = with_package(" module \"greet.loud\"", &files);
    let ran = folder.lidra(&["run", "try.lid"]);
    assert!(ran.code == 0 && ran.out.ends_with("ZOË\n"), "{}{}", ran.out, ran.err);
}

// @spec PKG-030, IMP-046
#[test]
fn a_built_program_has_its_packages_beside_it() {
    let folder = with_package("", &[("big_greet.py", HELLO_PY)]);
    folder.write("mine.py", "import big_greet\n\ndef twice(name: str) -> str:\n    return big_greet.hello(big_greet.hello(name))\n");
    folder.write("try.lid", format!("{START}\nimport hello from python \"big-greet\"\nimport twice from python \"mine.py\"\n\n{}", main_of("  terminal.print(try hello(twice(\"a\")))\n")));
    let ran = folder.lidra(&["build", "try.lid"]);
    assert_eq!(ran.code, 0, "{}{}", ran.out, ran.err);
    assert!(ran.out.contains("or newer, and the folder try.python beside the program."), "{}", ran.out);
    // Somewhere else, without the folder that it was built from.
    let there = Folder::new();
    fs::rename(folder.0.join(PROGRAM), there.0.join(PROGRAM)).unwrap();
    fs::rename(folder.0.join("try.python"), there.0.join("try.python")).unwrap();
    assert!(there.0.join("try.python/packages/big_greet.py").exists() && !there.0.join("try.python/packages.txt").exists());
    let ran = common::ran(&mut std::process::Command::new(there.0.join("try")));
    assert_eq!((ran.code, ran.out.as_str(), ran.err.as_str()), (0, "hello hello hello a\n", ""));
}

// @spec PY-014
#[test]
fn a_package_that_is_only_source_needs_a_reason() {
    let folder = Folder::with("try.lid", format!("{START}\n{}", main_of("  terminal.print(\"a\")\n")));
    fs::create_dir(folder.0.join("greet")).unwrap();
    folder.write("greet/pyproject.toml", "[project]\nname = \"greet\"\nversion = \"1.0\"\n");
    let ran = folder.lidra(&["add", "python", "greet", "from", "greet"]);
    assert!(ran.code != 0 && format!("{}{}", ran.out, ran.err).contains("greet comes as source, so its own code has to run to build it.\n  try: in project.lid:\n    python \"greet\" 1.0 from \"greet\"\n      scripts \"why it may run\""), "{}{}", ran.out, ran.err);
}

// @spec PY-010
#[test]
fn lidra_guide_shows_what_a_module_offers() {
    let folder = with_package("", &[("big_greet.py", HELLO_PY)]);
    let ran = folder.lidra(&["guide", "python", "big-greet"]);
    assert!(ran.code == 0 && ran.out.contains("fn hello(name: Text) -> Text"), "{}{}", ran.out, ran.err);
    let ran = folder.lidra(&["guide", "python", "json", "dumps"]);
    assert!(ran.code == 0 && ran.out.contains("fn dumps(\n  obj: Any,"), "{}{}", ran.out, ran.err);
}
