# A program that uses the package as a person would.
import copy
import gc
import pickle
import sys
import threading
from dataclasses import FrozenInstanceError
from decimal import Decimal

import prices
from prices import MOST_LINES, SAMPLES, LidraBug, Line, NoSuchCode, Order, Spoiled, beside, check_all, deep, keep_those, oldest, total, twice, wait_forever


def fails(how, words, call):
    try:
        call()
    except Exception as why:
        assert type(why) is how and (words is None or str(why) == words), repr(why)
        return why
    raise AssertionError(f"it did not fail with {how.__name__}")


tea = Line(name="Tea 🍵", price=Decimal("2.50"), count=3)
milk = Line(name="Milk", price=Decimal("1000.5"), count=1)

assert sorted(prices.__all__) == sorted("LidraBug NoSuchCode Spoiled Line Order beside check_all deep keep_those MOST_LINES oldest SAMPLES total twice wait_forever".split())
assert total(Order(lines=[tea], code="TEN")) == Decimal("6.75")
assert total(Order(lines=[tea])) == Decimal("7.5")
why = fails(NoSuchCode, "No offer has the code 🍵.", lambda: total(Order(lines=[tea], code="🍵")))
assert why.code == "🍵"
assert twice(n=21) == 42
assert twice(n=21, times=3) == 63
fails(LidraBug, "prices.lid:42:50: n * times is too big for an Int\n  module Prices: Work out what an order costs.", lambda: twice(n=2**62, times=5000))
fails(LidraBug, None, wait_forever)

# What is not of the right kind goes no further.
half = lambda **change: Order(lines=[tea, Line(**{"name": "Tea", "price": Decimal(1), "count": 1, **change})])
fails(TypeError, "order.lines[1].price has to be a Decimal, and is 2.5", lambda: total(half(price=2.5)))
fails(ValueError, "order.lines[1].price has to be a Decimal that is a number, and is Decimal('NaN')", lambda: total(half(price=Decimal("NaN"))))
fails(TypeError, "what it was given is not a Decimal such as 2.50, of at most 34 digits", lambda: total(half(price=Decimal("1." + "1" * 40))))
fails(TypeError, "order.lines[1].count has to be an int, and is 1.5", lambda: total(half(count=1.5)))
fails(TypeError, "order.lines[1].count has to be an int, and is True", lambda: total(half(count=True)))
fails(ValueError, "order.lines[1].count has to be an Int from -9223372036854775808 to 9223372036854775807, and is 9223372036854775808", lambda: total(half(count=2**63)))
fails(ValueError, "order.lines[1].name has to be whole text, without half a character, and is '\\ud83c'", lambda: total(half(name="\ud83c")))
fails(TypeError, "order has to be of the type Order, and is None", lambda: total(None))
fails(TypeError, None, lambda: twice(21))
fails(TypeError, "pick has to be a function, and is True", lambda: keep_those(lines=[], pick=True))

# Functions that the library is given.
seen = []
assert keep_those(lines=[tea, milk], pick=lambda line: seen.append(line) or total(Order(lines=[line])) < 10) == [tea]
assert seen == [tea, milk]
fails(TypeError, "what pick gives has to be True or False, and is None", lambda: keep_those(lines=[tea], pick=lambda line: None))
own = KeyError("mine")


def throw(line):
    raise own


assert fails(KeyError, None, lambda: keep_those(lines=[tea], pick=throw)) is own
assert own.__traceback__ is not None
fails(LidraBug, None, lambda: keep_those(lines=[tea], pick=lambda line: twice(n=2**62, times=9) > 0))
assert check_all(lines=[tea], look=lambda line: 5) is None


def spoiled(line):
    if line.name == "Milk":
        raise Spoiled(line=line, days=3)
    return line.price


why = fails(Spoiled, "It is 3 days too old.", lambda: check_all(lines=[tea, milk], look=spoiled))
assert (why.days, why.line) == (3, milk)
assert beside(lines=[tea] * 20, price=spoiled) == [Decimal("7.5")] * 20
fails(Spoiled, "It is 3 days too old.", lambda: beside(lines=[tea, milk], price=spoiled))
assert fails(KeyError, None, lambda: beside(lines=[tea, milk], price=throw)) is own

# Its values and errors do what those of Python do.
assert oldest() is None
assert oldest(second=milk) == milk
assert MOST_LINES == 100
assert SAMPLES == [Line(name="Tea", price=Decimal("2.5"), count=3)]
assert hash(tea) == hash(copy.deepcopy(tea)) and pickle.loads(pickle.dumps(tea)) == tea
again = pickle.loads(pickle.dumps(why))
assert (type(again), str(again), again.days, again.line) == (Spoiled, str(why), 3, milk)
fails(FrozenInstanceError, None, lambda: setattr(tea, "count", 5))

# The deepest calls end in a bug or work, on small stacks too.
assert deep(5000) == 5000
fails(LidraBug, None, lambda: deep(10001))
threading.stack_size(256 * 1024)
found = []
threads = [threading.Thread(target=lambda: found.append(deep(9999) + total(Order(lines=[tea])))) for _ in range(8)]
[thread.start() for thread in threads]
[thread.join() for thread in threads]
assert found == [Decimal("10006.5")] * 8


# Calls that were cut short leave nothing behind.
def cut():
    fails(KeyError, None, lambda: keep_those(lines=[tea, milk], pick=throw))
    fails(LidraBug, None, lambda: twice(n=2**62, times=9))
    own.__traceback__ = None


def memory():
    gc.collect()
    with open("/proc/self/statm") as file:
        return int(file.read().split()[1]) * 4096


if sys.platform == "linux":
    for _ in range(2000):
        cut()
    before = memory()
    for _ in range(20000):
        cut()
    assert memory() - before < 2 << 20, memory() - before
print("all is well")
