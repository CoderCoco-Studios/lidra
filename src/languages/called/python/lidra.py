"""What stands between Python's values and the bytes that a Lidra library works with."""

# The design is in docs/intent/called/called-design.md of Lidra.
from __future__ import annotations

import ctypes
import datetime
import decimal
import enum
import math
import os
import struct
import sys
from collections.abc import Callable, Iterable, Sequence
from typing import Any, NoReturn, Optional, TypeVar

A = TypeVar("A", bound="Access")


class LidraBug(Exception):
    """A fault in the library. The program that called it can go on."""


class LidraError(Exception):
    """What every error that the library lists has in common."""

    _fields: tuple[tuple[str, Any], ...] = ()

    def __reduce__(self) -> Any:
        return _error_again, (type(self), self.args, {name: getattr(self, name) for name, _ in self._fields})


def _error_again(kind: type[LidraError], args: tuple[Any, ...], values: dict[str, Any]) -> LidraError:
    made = kind.__new__(kind)
    made.args = args
    for name, value in values.items():
        setattr(made, name, value)
    return made


# Stands for an input that the caller left out.
LEFT_OUT: Any = type("LeftOut", (), {"__repr__": lambda self: "..."})()


# ---- Bytes ----

_count = struct.Struct("<I")
_whole = struct.Struct("<q")
_natural = struct.Struct("<Q")
_float = struct.Struct("<d")
_single = struct.Struct("<f")


def _show(it: Any) -> str:
    if it is LEFT_OUT:
        return "missing"
    if isinstance(it, (enum.Enum, datetime.date)):
        return str(it)
    if it is None or isinstance(it, (bool, int, float, str, bytes, decimal.Decimal)):
        said = repr(it)
        return said if len(said) < 50 else said[:50] + "..."
    return f"of the type {type(it).__name__}"


class Out:
    __slots__ = ("bytes", "path", "asks")

    def __init__(self, *path: str) -> None:
        self.bytes = bytearray()
        self.path = list(path)
        # What the library can ask, in the order of the inputs.
        self.asks: list[Callable[[bytes], tuple[int, bytes]]] = []

    def count(self, it: int) -> None:
        self.bytes += _count.pack(it)

    def raw(self, it: bytes) -> None:
        self.bytes += _count.pack(len(it))
        self.bytes += it

    # @spec CALLED-032
    def unfit(self, wanted: str, it: Any, how: type[Exception] = TypeError) -> NoReturn:
        raise how(f"{''.join(self.path)} has to be {wanted}, and is {_show(it)}")


class In:
    __slots__ = ("bytes", "at")

    def __init__(self, given: bytes) -> None:
        self.bytes = given
        self.at = 0

    def byte(self) -> int:
        self.at += 1
        return self.bytes[self.at - 1]

    def part(self, how: struct.Struct) -> Any:
        self.at += how.size
        return how.unpack_from(self.bytes, self.at - how.size)[0]

    def raw(self) -> bytes:
        size = self.part(_count)
        self.at += size
        return self.bytes[self.at - size : self.at]


# ---- Kinds of values ----


class Kind:
    """Writes a value with `put`, and reads one with `take`."""

    __slots__ = ()

    def put(self, out: Out, it: Any) -> None:
        raise NotImplementedError

    def take(self, given: In) -> Any:
        raise NotImplementedError


class _Bool(Kind):
    def put(self, out: Out, it: Any) -> None:
        if not isinstance(it, bool):
            out.unfit("True or False", it)
        out.bytes.append(it)

    def take(self, given: In) -> bool:
        return given.byte() == 1


class Whole(Kind):
    __slots__ = ("named", "least", "most", "how")

    def __init__(self, named: str, least: int, most: int) -> None:
        self.named, self.least, self.most = named, least, most
        self.how = _whole if most < 2**63 else _natural

    def put(self, out: Out, it: Any) -> None:
        if not isinstance(it, int) or isinstance(it, bool):
            out.unfit("an int", it)
        if not self.least <= it <= self.most:
            out.unfit(f"{self.named} from {self.least} to {self.most}", it, ValueError)
        out.bytes += self.how.pack(it)

    def take(self, given: In) -> int:
        it: int = given.part(self.how)
        return it


class _Float(Kind):
    def put(self, out: Out, it: Any) -> None:
        if isinstance(it, bool) or not isinstance(it, (float, int)):
            out.unfit("a float", it)
        if isinstance(it, int) and (abs(it) > 2**1023 or int(float(it)) != it):
            out.unfit("a number that a float holds exactly", it, ValueError)
        out.bytes += _float.pack(it)

    def take(self, given: In) -> float:
        it: float = given.part(_float)
        return it


class _Float32(_Float):
    def put(self, out: Out, it: Any) -> None:
        super().put(out, it)
        try:
            fits = math.isnan(it) or _single.unpack(_single.pack(it))[0] == it
        except OverflowError:
            fits = False
        if not fits:
            out.unfit("a number that a Float32 holds exactly", it, ValueError)


class _Text(Kind):
    def put(self, out: Out, it: Any) -> None:
        if not isinstance(it, str):
            out.unfit("a str", it)
        try:
            out.raw(it.encode())
        except UnicodeEncodeError:
            out.unfit("whole text, without half a character", it, ValueError)

    def take(self, given: In) -> str:
        return given.raw().decode()


class Said(_Text):
    """What Lidra has a type for and Python gets as text, such as a time."""

    __slots__ = ("what",)

    def __init__(self, what: str) -> None:
        self.what = what

    def put(self, out: Out, it: Any) -> None:
        if not isinstance(it, str):
            out.unfit(f"a str with {self.what}", it)
        super().put(out, it)


class _Decimal(Kind):
    def put(self, out: Out, it: Any) -> None:
        if not isinstance(it, decimal.Decimal):
            out.unfit("a Decimal", it)
        if not it.is_finite():
            out.unfit("a Decimal that is a number", it, ValueError)
        out.raw(format(it, "f").encode())

    def take(self, given: In) -> decimal.Decimal:
        return decimal.Decimal(given.raw().decode())


class _Date(Kind):
    def put(self, out: Out, it: Any) -> None:
        # A `datetime` is a `date` too, but its time would be lost.
        if not isinstance(it, datetime.date) or isinstance(it, datetime.datetime):
            out.unfit("a date", it)
        out.raw(it.isoformat().encode())

    def take(self, given: In) -> datetime.date:
        said = given.raw().decode()
        try:
            return datetime.date.fromisoformat(said)
        except ValueError:
            raise ValueError(f"the date {said} does not fit in Python's date") from None


class _Bytes(Kind):
    def put(self, out: Out, it: Any) -> None:
        if not isinstance(it, (bytes, bytearray, memoryview)):
            out.unfit("bytes", it)
        out.raw(bytes(it))

    def take(self, given: In) -> bytes:
        return given.raw()


class Maybe(Kind):
    __slots__ = ("kind",)

    def __init__(self, kind: Kind) -> None:
        self.kind = kind

    def put(self, out: Out, it: Any) -> None:
        out.bytes.append(it is not None)
        if it is not None:
            self.kind.put(out, it)

    def take(self, given: In) -> Any:
        return self.kind.take(given) if given.byte() else None


class List(Kind):
    __slots__ = ("kind",)

    def __init__(self, kind: Kind) -> None:
        self.kind = kind

    def put(self, out: Out, it: Any) -> None:
        if not isinstance(it, list):
            out.unfit("a list", it)
        out.count(len(it))
        for at, one in enumerate(it):
            out.path.append(f"[{at}]")
            self.kind.put(out, one)
            out.path.pop()

    def take(self, given: In) -> list[Any]:
        return [self.kind.take(given) for _ in range(given.part(_count))]


class Set(Kind):
    __slots__ = ("kind",)

    def __init__(self, kind: Kind) -> None:
        self.kind = kind

    def put(self, out: Out, it: Any) -> None:
        if not isinstance(it, (set, frozenset)):
            out.unfit("a set", it)
        out.count(len(it))
        out.path.append("'s value")
        # Python has the values in another order each time that it starts. The library gets them in one.
        before, out.bytes = out.bytes, bytearray()
        each = []
        for one in it:
            self.kind.put(out, one)
            each.append(bytes(out.bytes))
            out.bytes.clear()
        out.bytes = before
        out.bytes += b"".join(sorted(each))
        out.path.pop()

    def take(self, given: In) -> set[Any]:
        return {self.kind.take(given) for _ in range(given.part(_count))}


class Map(Kind):
    __slots__ = ("key", "value")

    def __init__(self, key: Kind, value: Kind) -> None:
        self.key, self.value = key, value

    def put(self, out: Out, it: Any) -> None:
        if not isinstance(it, dict):
            out.unfit("a dict", it)
        out.count(len(it))
        for key, value in it.items():
            out.path.append("'s key")
            self.key.put(out, key)
            out.path[-1] = f"[{_show(key)}]"
            self.value.put(out, value)
            out.path.pop()

    def take(self, given: In) -> dict[Any, Any]:
        made = {}
        for _ in range(given.part(_count)):
            key = self.key.take(given)
            made[key] = self.value.take(given)
        return made


Fields = Sequence[tuple[str, Kind]]


def _put_fields(out: Out, it: Any, fields: Fields) -> None:
    for name, kind in fields:
        out.path.append(f".{name}")
        kind.put(out, getattr(it, name))
        out.path.pop()


def _take_fields(given: In, made: Any, fields: Fields) -> Any:
    # What the library gives keeps its rules already.
    for name, kind in fields:
        object.__setattr__(made, name, kind.take(given))
    return made


class Record(Kind):
    """`fields` is filled in later, since a record can hold others of its own type."""

    __slots__ = ("made", "fields")

    def __init__(self, made: type) -> None:
        self.made = made
        self.fields: Fields = ()

    def put(self, out: Out, it: Any) -> None:
        if not isinstance(it, self.made):
            out.unfit(f"of the type {self.made.__name__}", it)
        _put_fields(out, it, self.fields)

    def take(self, given: In) -> Any:
        return _take_fields(given, object.__new__(self.made), self.fields)


class Names(Kind):
    """A type whose cases hold nothing."""

    __slots__ = ("made", "all")

    def __init__(self, made: Any) -> None:
        self.made, self.all = made, list(made)

    def put(self, out: Out, it: Any) -> None:
        if not isinstance(it, self.made):
            out.unfit(f"of the type {self.made.__name__}", it)
        out.count(self.all.index(it))

    def take(self, given: In) -> Any:
        return self.all[given.part(_count)]


class Cases(Kind):
    __slots__ = ("named", "all")

    def __init__(self, named: str) -> None:
        self.named = named
        self.all: Sequence[tuple[type, Fields]] = ()

    def put(self, out: Out, it: Any) -> None:
        for at, (made, fields) in enumerate(self.all):
            if isinstance(it, made):
                out.count(at)
                return _put_fields(out, it, fields)
        out.unfit(f"{self.named}, so one of {', '.join(made.__name__ for made, _ in self.all)}", it)

    def take(self, given: In) -> Any:
        made, fields = self.all[given.part(_count)]
        return _take_fields(given, object.__new__(made), fields)


class _Json(Kind):
    """What JSON can hold, as Python has it."""

    def put(self, out: Out, it: Any) -> None:
        if it is None:
            out.count(0)
        elif isinstance(it, bool):
            out.count(1)
            out.bytes.append(it)
        elif isinstance(it, (int, float, decimal.Decimal)) and math.isfinite(it):
            out.count(2)
            out.raw(format(decimal.Decimal(repr(it) if isinstance(it, float) else it), "f").encode())
        elif isinstance(it, str):
            out.count(3)
            text.put(out, it)
        elif isinstance(it, list):
            out.count(4)
            _jsons.put(out, it)
        elif isinstance(it, dict):
            out.count(5)
            _named_jsons.put(out, it)
        else:
            out.unfit("what JSON can hold", it)

    def take(self, given: In) -> Any:
        which = given.part(_count)
        if which == 0:
            return None
        if which == 2:
            said = decimal.Decimal(given.raw().decode())
            if said == said.to_integral_value():
                return int(said)
            if decimal.Decimal(repr(float(said))) != said:
                raise ValueError(f"the number {said} does not fit in a float")
            return float(said)
        return (boolean, text, text, _jsons, _named_jsons)[which - 1].take(given)


boolean = _Bool()
whole = Whole("an Int", -(2**63), 2**63 - 1)
floating = _Float()
float32 = _Float32()
text = _Text()
decimals = _Decimal()
dates = _Date()
raw = _Bytes()
json = _Json()
_jsons = List(json)
_named_jsons = Map(text, json)


class Given(Kind):
    """A function of the caller's, which the library can ask while the call lasts."""

    # @spec CALLED-060, CALLED-061
    __slots__ = ("inputs", "result", "errors")

    def __init__(self, inputs: Sequence[Kind], result: Optional[Kind], errors: Sequence[tuple[int, type[LidraError]]] = ()) -> None:
        self.inputs, self.result, self.errors = inputs, result, errors

    def put(self, out: Out, it: Any) -> None:
        if not callable(it):
            out.unfit("a function", it)
        named = "".join(out.path)
        out.count(len(out.asks))

        def ask(given: bytes) -> tuple[int, bytes]:
            said = In(given)
            values = [kind.take(said) for kind in self.inputs]
            try:
                result = it(*values)
            except LidraError as why:
                for at, kind in self.errors:
                    if isinstance(why, kind):
                        failed = Out(named)
                        failed.count(at)
                        _put_fields(failed, why, kind._fields)
                        return 1, bytes(failed.bytes)
                raise
            made = Out(f"what {named} gives")
            if self.result:
                self.result.put(made, result)
            return 0, bytes(made.bytes)

        out.asks.append(ask)


# ---- Access ----


class Access:
    """What a caller hands over, whole or a part."""

    # @spec CALLED-050
    __slots__ = ("_steps",)
    _steps: tuple[tuple[int, str], ...]

    def __init__(self) -> None:
        raise TypeError(f"{type(self).__name__} is not made by calling it. Hand over {type(self).__name__}.all or a part of it")

    @classmethod
    def _made(cls: type[A], steps: tuple[tuple[int, str], ...]) -> A:
        made = object.__new__(cls)
        made._steps = steps
        return made


class Limit:
    """Narrows access, from all of it or from a part."""

    def __init__(self, how: int) -> None:
        self.how = how

    def __get__(self, it: Optional[A], owner: type[A]) -> Callable[[str], A]:
        def narrowed(what: str) -> A:
            if not isinstance(what, str):
                raise TypeError(f"{owner.__name__} is narrowed with a str, and was given {_show(what)}")
            return owner._made((*(it._steps if it else ()), (self.how, what)))

        return narrowed


class Handed(Kind):
    __slots__ = ("made",)

    def __init__(self, made: type[Access]) -> None:
        self.made = made

    def put(self, out: Out, it: Any) -> None:
        if not isinstance(it, self.made):
            out.unfit(f"{self.made.__name__}, such as {self.made.__name__}.all", it)
        out.count(len(it._steps))
        for how, what in it._steps:
            out.bytes.append(how)
            text.put(out, what)


# ---- Calls ----

_Ask = ctypes.CFUNCTYPE(ctypes.c_int, ctypes.c_void_p, ctypes.c_int, ctypes.c_void_p, ctypes.c_int64, ctypes.POINTER(ctypes.c_void_p), ctypes.POINTER(ctypes.c_int64))
_nobody = _Ask()


class Library:
    def __init__(self) -> None:
        ending = {"win32": "dll", "darwin": "dylib"}.get(sys.platform, "so")
        built = ctypes.CDLL(os.path.join(os.path.dirname(os.path.abspath(__file__)), f"library.{ending}"))
        self._call = built.lidra_call
        self._call.restype = ctypes.c_int
        self._call.argtypes = [ctypes.c_int, ctypes.c_char_p, ctypes.c_int64, ctypes.POINTER(ctypes.c_void_p), ctypes.POINTER(ctypes.c_int64), _Ask, ctypes.c_void_p]
        self._room = built.lidra_room
        self._room.restype = ctypes.c_void_p
        self._room.argtypes = [ctypes.c_int64]
        self._free = built.lidra_free
        self._free.restype = None
        self._free.argtypes = [ctypes.c_void_p]
        # The class of each error that the library lists.
        self.errors: Sequence[type[LidraError]] = ()

    # Other threads of Python go on while the library works, since `ctypes` lets them.
    # @spec CALLED-040, CALLED-042, CALLED-052
    def run(self, what: int, given: Out) -> bytes:
        out, size = ctypes.c_void_p(), ctypes.c_int64()
        thrown: list[BaseException] = []

        def ask(_: Any, which: int, at: Any, count: int, to: Any, to_size: Any) -> int:
            try:
                how, made = given.asks[which](ctypes.string_at(at, count) if count else b"")
                room = self._room(len(made))
                if not room:
                    raise MemoryError
                ctypes.memmove(room, made, len(made))
                to[0], to_size[0] = room, len(made)
                return how
            except BaseException as why:
                thrown.append(why)
                return 3

        how = self._call(what, bytes(given.bytes), len(given.bytes), out, size, _Ask(ask) if given.asks else _nobody, None)
        made = ctypes.string_at(out, size.value) if out else b""
        self._free(out)
        if how == 0:
            return made
        if thrown:
            why = thrown[0]
            try:
                raise why
            finally:
                del why
                thrown.clear()
        if how == 1:
            said = In(made)
            kind = self.errors[said.part(_count)]
            error = kind.__new__(kind)
            error.args = (said.raw().decode(),)
            for name, field in kind._fields:
                setattr(error, name, field.take(said))
            raise error
        words = made.decode()
        raise TypeError(f"what it was given is not {words}") if how == 4 else LidraBug(words)

    def call(self, what: int, inputs: Iterable[tuple[Any, ...]], result: Optional[Kind] = None) -> Any:
        out = Out()
        for name, kind, it, *start in inputs:
            # @spec CALLED-025
            if start:
                out.bytes.append(it is not LEFT_OUT)
                if it is LEFT_OUT:
                    continue
            out.path.append(name)
            kind.put(out, it)
            out.path.pop()
        made = self.run(what, out)
        return result.take(In(made)) if result else None

    def check(self, what: int, kind: Kind, it: Any) -> None:
        """Fails with the error of the rule that a value breaks.

        @spec CALLED-031
        """
        out = Out(type(it).__name__)
        kind.put(out, it)
        self.run(what, out)

    def tried(self, what: int, kind: Kind, given: bytes) -> bytes:
        """Takes a value as bytes, sends it through the library, and gives it as bytes again."""
        out, again = Out(), Out()
        kind.put(out, kind.take(In(given)))
        kind.put(again, kind.take(In(self.run(what, out))))
        return bytes(again.bytes)
