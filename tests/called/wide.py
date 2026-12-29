# Every kind of value, there and back.
import math
from dataclasses import replace
from datetime import date, datetime
from decimal import Decimal

from wide import AGES, SHAPES, START, All, Both, Circle, Color, Email, EmailHasAt, Nowhere, PageEmail, Path, Point, Small, Span, SpanInOrder, Tree, Weekday, mail, same


def fails(how, words, call):
    try:
        call()
    except Exception as why:
        assert type(why) is how and str(why) == words, repr(why)
        return
    raise AssertionError(f"it did not fail with {how.__name__}")


ann = Email("ann@x.org")
leaf = Tree(name="leaf", below=[])
small = Small(a=-128, b=-32768, c=-(2**31), d=255, e=65535, f=2**32 - 1, g=2**64 - 1, h=0.5)
all = All(
    yes=True,
    whole=-(2**63),
    exact=Decimal("-0.1234567890123456789012345678901234"),
    near=1 / 3,
    small=small,
    words="\ufeffa\0b 👍",
    raw=b"\0\xff",
    email=ann,
    maybe_email=ann,
    color=Color.BLUE,
    shape=Both(one=Circle(at=Point(x=0.1, y=-0.0), size=1e300), default=Nowhere()),
    span=Span(first=-1, last=1),
    tree=Tree(name="root", below=[leaf, leaf], first=leaf),
    days={date(2027, 1, 5): 1, date.min: 2},
    colors={Color.GREEN, Color.RED},
    by_color={Color.RED: ["", "x"]},
    maybe=[5, None, 0],
    at="2027-01-05T09:30:00.5Z",
    noon="09:30:00",
    long="0.5",
    weekday=Weekday.FRIDAY,
    page=PageEmail(items=[ann], next=5),
)
assert same(all) == all
bare = replace(all, maybe_email=None, span=None, weekday=None)
assert same(bare) == bare
assert math.isnan(same(replace(all, near=math.nan)).near)
assert same(replace(all, near=-math.inf)).near == -math.inf
assert math.copysign(1, same(all).shape.one.at.y) == -1
assert same(replace(all, near=5)).near == 5
path = Path(points=[], kind=Color.RED)
assert same(replace(all, shape=path)).shape == path


def wrong(words, how=TypeError, **change):
    fails(how, words, lambda: same(replace(all, **change)))


wrong("all.color has to be of the type Color, and is 'Blue'", color="Blue")
wrong("all.shape has to be a Shape, so one of Nowhere, Circle, Path, Both, and is Color.RED", shape=Color.RED)
wrong("all.small.a has to be an Int8 from -128 to 127, and is 128", ValueError, small=replace(small, a=128))
wrong("all.small.h has to be a number that a Float32 holds exactly, and is 0.1", ValueError, small=replace(small, h=0.1))
wrong("all.near has to be a number that a float holds exactly, and is 9007199254740993", ValueError, near=2**53 + 1)
wrong("all.days's key has to be a date, and is 'yesterday'", days={"yesterday": 1})
wrong("all.days's key has to be a date, and is 2027-01-05 00:00:00", days={datetime(2027, 1, 5): 1})
wrong("all.by_color[Color.RED][0] has to be a str, and is 1", by_color={Color.RED: [1]})
wrong("what it was given is not a time such as 2027-01-05T09:30:00Z", at="noon")

fails(EmailHasAt, "An address has an @ in it.", lambda: Email("nobody"))
fails(SpanInOrder, "A span ends after it starts.", lambda: Span(first=2, last=1))
fails(SpanInOrder, "A span ends after it starts.", lambda: replace(Span(first=1, last=2), last=0))
assert mail(ann) == "ann@x.org"
assert START == Span(first=1, last=9)
assert SHAPES == [Nowhere(), Circle(at=Point(x=0.5, y=-1), size=2), Path(points=[], kind=Color.BLUE), Both(one=Nowhere(), default=Nowhere())]
assert AGES == {"Ann": 41, 'Bo"b': None}
print("all is well")
