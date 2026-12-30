import dataclasses
import datetime
import decimal
import enum
from typing import Any, Optional


def describe(it: Any) -> str:
    return type(it).__name__


def show(it: Any) -> str:
    return f'{type(it).__name__} {it!r}'


@dataclasses.dataclass
class Person:
    first_name: str
    last_name: Optional[str] = None


class Color(enum.Enum):
    RED = 1
    DARK_BLUE = 2


def swap(person: Person) -> Person:
    return Person(person.last_name or '', person.first_name)


def other(color: Color) -> Color:
    return Color.RED if color is Color.DARK_BLUE else Color.DARK_BLUE


def pair(name: str, count: int) -> tuple[str, int]:
    return name, count


def third(price: decimal.Decimal) -> decimal.Decimal:
    return price / 3


def week_later(day: datetime.date) -> datetime.date:
    return day + datetime.timedelta(days=7)


def twice(wait: datetime.timedelta) -> datetime.timedelta:
    return wait * 2


def next_day(at: datetime.datetime) -> datetime.datetime:
    return at + datetime.timedelta(days=1)


def now_here() -> datetime.datetime:
    return datetime.datetime(2027, 1, 30, 12, 0, 0)


def big() -> int:
    return 2 ** 70


def by_size(words: list[str]) -> dict[int, str]:
    return {len(word): word for word in words}


def odd(numbers: set[int]) -> set[int]:
    return {number for number in numbers if number % 2}
