"""Runs Python libraries for a program written in Lidra. Messages are lines of JSON:
calls come in on file 3, or on file 5 while a library waits for a function of the
program, and answers go out on file 4. File 6 is the memory that holds the program's big
lists, where there is such."""

import binascii
import collections
import collections.abc
import contextvars
import json
import os
import queue
import signal
import sys
import threading

HERE = os.path.dirname(os.path.realpath(__file__))
BORN = int(sys.argv[1])
MODULES = json.loads(sys.argv[2])
ACCESS = sys.argv[3].split()
# Where in that memory this Python writes, or nothing.
WIDE_FROM = int(sys.argv[4]) if len(sys.argv) > 4 else None


def packages():
    """The folders that libraries are loaded from: those of packages, and of a file
    beside the program."""
    inside = os.path.join(HERE, 'packages')
    try:
        with open(os.path.join(HERE, 'packages.txt'), encoding='utf-8') as file:
            inside = file.read()
    except FileNotFoundError:
        pass
    return [folder for folder in (os.path.join(HERE, 'own'), inside) if os.path.isdir(folder)]


# @spec PY-011
FOLDERS = packages()
sys.path[:0] = FOLDERS
# What a library prints is not the program's own output.
sys.stdout = sys.stderr
sys.stderr.reconfigure(newline='\n')


# ---- What a library may reach ----

FILES = ('reach files', 'access Files')
PROGRAMS = ('run programs', 'access Programs')
NETWORK = ('reach the network', 'access Network')
CHANGES = {'os.remove', 'os.rename', 'os.rmdir', 'os.mkdir', 'os.link', 'os.symlink', 'os.truncate', 'os.chmod', 'os.chown', 'os.utime', 'shutil.rmtree', 'shutil.move', 'shutil.copyfile'}
STARTS = {'subprocess.Popen', 'os.system', 'os.exec', 'os.posix_spawn', 'os.spawn', 'os.fork', 'os.forkpty', 'os.startfile', 'pty.spawn'}
CONNECTS = {'socket.connect', 'socket.bind', 'socket.getaddrinfo', 'socket.gethostbyname', 'socket.gethostbyaddr', 'socket.sendto', 'socket.sendmsg'}
# What Python itself reads of a machine: its time zones, kinds of file and chance.
KNOWN = ('/etc/localtime', '/etc/timezone', '/etc/mime.types', '/usr/share/zoneinfo', '/dev/null', '/dev/random', '/dev/urandom')
OWN = tuple({os.path.realpath(folder) for folder in [HERE, sys.prefix, sys.base_prefix, sys.exec_prefix, os.path.dirname(os.__file__), *FOLDERS]})


def is_in(path, folders):
    return any(path == folder or path.startswith(folder.rstrip(os.sep) + os.sep) for folder in folders)


def may_open(path, mode, flags):
    if isinstance(path, int):
        return True
    path = os.path.realpath(os.fsdecode(path))
    if path == os.devnull:
        return True
    writes = any(letter in mode for letter in 'wax+') if isinstance(mode, str) else flags & (os.O_WRONLY | os.O_RDWR | os.O_CREAT)
    return not writes and is_in(path, OWN + KNOWN)


def makes_a_pair():
    """Whether Python joins two sockets of its own, as `asyncio` starts with on Windows."""
    code = sys._getframe(3).f_code
    return sys.platform == 'win32' and code.co_name.endswith('socketpair') and code.co_filename == os.path.join(os.path.dirname(os.__file__), 'socket.py')


def refused(event, given):
    """What a library is about to do that its import does not allow, or nothing."""
    if event == 'open':
        return None if 'Files' in ACCESS or may_open(*given) else FILES
    if event in ('os.listdir', 'os.scandir'):
        return None if 'Files' in ACCESS or may_open(given[0] or '.', 'r', 0) else FILES
    if event in CHANGES:
        return None if 'Files' in ACCESS else FILES
    if event == 'sqlite3.connect':
        return None if 'Files' in ACCESS or given[0] == ':memory:' else FILES
    if event in STARTS:
        return None if 'Programs' in ACCESS else PROGRAMS
    if event in CONNECTS:
        return None if 'Network' in ACCESS or makes_a_pair() else NETWORK
    return None


here = threading.local()


# @spec PY-013
def guard(event, given):
    why = refused(event, given)
    if why:
        what, line = why
        here.refused = f'{getattr(here, "library", "a library")} may not {what} here. Its import needs: {line}'
        raise PermissionError(here.refused)


if 'everything' not in ACCESS:
    sys.addaudithook(guard)


# ---- Values that come in ----

held = {}
numbers = {}
keeping = threading.Lock()
count = 0
# The numbers of the kept values that the call at hand was given.
came = contextvars.ContextVar('came', default=())


class Kept:
    def __init__(self, value):
        self.value, self.count = value, 0
        # What has to be closed and this came from, and how many came from this.
        self.source, self.under = set(), 0
        # What frees it, once the program let go of it.
        self.waiting = None


class LibraryRestarted(Exception):
    pass


def hold(value):
    """Keeps a value for the program, and gives its number and this Python's."""
    global count
    with keeping:
        number = numbers.get(id(value))
        if number is None:
            count += 1
            number = numbers[id(value)] = count
            kept = held[number] = Kept(value)
            for one in came.get():
                kept.source |= {one} if hasattr(type(one.value), '__exit__') else one.source
            for one in kept.source:
                one.under += 1
        held[number].count += 1
    return [number, BORN]


def holding(place):
    # @spec LIB-004
    if place[1] != BORN or place[0] not in held:
        raise LibraryRestarted('the library has restarted since this was made, so it is gone')
    came.set((*came.get(), held[place[0]]))
    return held[place[0]].value


def moment(text):
    import datetime

    return datetime.datetime.fromisoformat(text)


def clock(text):
    import datetime

    return datetime.time.fromisoformat(text)


def day(text):
    import datetime

    return datetime.date.fromisoformat(text)


def length(text):
    import datetime
    import decimal

    millionths = decimal.Decimal(text) * 1000000
    return datetime.timedelta(microseconds=int(millionths.to_integral_value()))


def exact(text):
    import decimal

    return decimal.Decimal(text)


# ---- Big lists ----

# What they take at least, what stands before them in memory, and how much memory there
# is for this Python.
WIDE = 65536
WIDE_HEAD = 32
WIDE_ROOM = 1 << 45
# What `array` and `memoryview` call the kinds of number that numpy calls these.
LETTERS = {'f8': 'd', 'f4': 'f', 'i8': 'q', 'i4': 'i', 'i2': 'h', 'i1': 'b', 'u8': 'Q', 'u4': 'I', 'u2': 'H', 'u1': 'B', 'b1': 'B'}


class Wide:
    """A big list that is in the program's memory, or bytes."""

    def __init__(self, place, count, kind, number):
        self.place, self.count, self.kind = place, count, kind
        # The program has it back once nothing looks at it.
        self.lent = Lent(number)

    def seen(self, writes):
        """The memory. What Python writes into it, only Python sees."""
        import mmap

        size = WIDE_HEAD + self.count * int(self.kind[1])
        # A library that writes to it needs memory of its own only for the parts that it changes.
        flags = mmap.MAP_PRIVATE | getattr(mmap, 'MAP_NORESERVE', 0)
        return mmap.mmap(6, size, flags=flags, prot=mmap.PROT_READ | (mmap.PROT_WRITE if writes else 0), offset=self.place)

    # @spec PY-016, PY-017, PY-018
    def array(self):
        import weakref

        memory = self.seen(True)
        weakref.finalize(memory, id, self.lent).atexit = False
        return sys.modules['numpy'].frombuffer(memory, self.kind, self.count, WIDE_HEAD)

    # @spec PY-019
    def copy(self):
        with self.seen(False) as memory, memoryview(memory) as whole, whole[WIDE_HEAD:] as part, part.cast(LETTERS[self.kind]) as items:
            return items.tobytes() if self.kind == 'b1' else items.tolist()


def written_out(it):
    """The same with big lists as Python's own."""
    if isinstance(it, Wide):
        return it.copy()
    if isinstance(it, list):
        return [written_out(one) for one in it] if any(isinstance(one, (Wide, list, dict)) for one in it) else it
    if isinstance(it, dict):
        return {key: written_out(one) for key, one in it.items()}
    return it


# @spec PY-019
def shown(items, kind):
    """Puts numbers or bytes where the program sees them, and gives what stands for them,
    or nothing where there is no room."""
    global WIDE_FROM
    size = WIDE_HEAD + items.nbytes
    if WIDE_FROM is None or items.nbytes < WIDE:
        return None
    with keeping:
        place, end = WIDE_FROM, WIDE_FROM + (size + 4095 & ~4095)
        if end - int(sys.argv[4]) > WIDE_ROOM:
            return None
        WIDE_FROM = end
    at, left = place + WIDE_HEAD, items.cast('B')
    try:
        while left:
            done = os.pwrite(6, left[:1 << 30], at)
            at, left = at + done, left[done:]
    except OSError:
        return None
    return {'$wide': [place, items.nbytes // int(kind[1]), kind]}


# ---- What stands for a value ----

MARKS = {
    '$bytes': binascii.a2b_base64,
    '$time': moment,
    '$clock': clock,
    '$date': day,
    '$duration': length,
    '$decimal': exact,
    '$float': float,
    '$set': set,
    '$map': lambda entries: {entry['key']: entry['value'] for entry in entries},
    '$none': lambda _: None,
    '$held': holding,
    '$wide': lambda given: Wide(*given),
    '$call': lambda given: calling(*given),
}


def reading(it):
    if len(it) == 1:
        (mark, value), = it.items()
        if mark in MARKS:
            return MARKS[mark](value)
    return it


# ---- Values that go out ----

DECIMAL = '\ue000'


def cased(name):
    """A member of an enum as Lidra calls it: `DARK_RED` is `DarkRed`."""
    parts = [part for part in name.split('_') if part]
    return ''.join(part[:1].upper() + (part[1:].lower() if part.isupper() else part[1:]) for part in parts)


class Writing:
    """Turns what a library gives into JSON. `holds` says what frees a value in it that
    is no data, and is nothing where all of it has to be data. `records` names the types
    that the program takes apart, and `wide` is whether big lists may go through memory."""

    def __init__(self, holds=None, records='', wide=False):
        self.holds, self.records, self.wide = holds, records.split(), wide and WIDE_FROM is not None
        self.has_decimals = False

    def other(self, it):
        """What JSON has no way to write, as something that it has."""
        import enum

        if isinstance(it, enum.Enum):
            return cased(it.name)
        if isinstance(it, (bytes, bytearray, memoryview)):
            return binascii.b2a_base64(it, newline=False).decode()
        if isinstance(it, os.PathLike):
            return os.fspath(it)
        known = sys.modules.get
        datetime, decimal, dataclasses, numpy, uuid = map(known, ('datetime', 'decimal', 'dataclasses', 'numpy', 'uuid'))
        if datetime:
            if isinstance(it, datetime.datetime):
                return it.isoformat() if it.tzinfo is None else it.astimezone(datetime.timezone.utc).replace(tzinfo=None).isoformat() + 'Z'
            if isinstance(it, (datetime.date, datetime.time)):
                return it.isoformat()
            if isinstance(it, datetime.timedelta):
                whole = it // datetime.timedelta(microseconds=1)
                return self.number(f'{"-" if whole < 0 else ""}{abs(whole) // 1000000}.{abs(whole) % 1000000:06}')
        if decimal and isinstance(it, decimal.Decimal):
            return self.number(format(it, 'f'))
        if uuid and isinstance(it, uuid.UUID):
            return str(it)
        if numpy and isinstance(it, numpy.generic):
            return it.item()
        is_record = dataclasses and dataclasses.is_dataclass(it) and not isinstance(it, type)
        if is_record and type(it).__name__ in self.records:
            return {field.name: getattr(it, field.name) for field in dataclasses.fields(it)}
        if self.holds is not None and not isinstance(it, (set, frozenset, collections.deque, collections.abc.Iterator, range)):
            return {'$held': [*hold(it), self.holds]}
        if is_record:
            return {field.name: getattr(it, field.name) for field in dataclasses.fields(it)}
        if numpy and isinstance(it, numpy.ndarray):
            return it.tolist()
        if isinstance(it, collections.abc.Mapping):
            return dict(it)
        if isinstance(it, collections.abc.Iterable):
            return list(it)
        raise TypeError(f'it gave a {type(it).__name__}, which is not data')

    def through_memory(self, it):
        """The same with what stands for each big list of numbers in it, or bytes."""
        if isinstance(it, (bytes, bytearray)):
            return len(it) >= WIDE and shown(memoryview(it), 'b1') or it
        if isinstance(it, dict):
            return {key: self.through_memory(one) for key, one in it.items()}
        if isinstance(it, (list, tuple)):
            if len(it) < WIDE // 8:
                return [self.through_memory(one) for one in it]
            import array

            kinds = set(map(type, it))
            letter = 'd' if kinds == {float} else 'q' if kinds == {int} else None
            try:
                return letter and shown(memoryview(array.array(letter, it)), 'f8' if letter == 'd' else 'i8') or it
            except OverflowError:
                return it
        numpy = sys.modules.get('numpy')
        if numpy and self.holds is None and isinstance(it, numpy.ndarray) and it.nbytes >= WIDE and it.ndim == 1 and it.dtype.str[1:] in LETTERS and it.dtype.isnative:
            return shown(memoryview(numpy.ascontiguousarray(it)), it.dtype.str[1:]) or it
        return it

    def rest(self, it):
        made = self.other(it)
        return self.through_memory(made) if self.wide else made

    def number(self, digits):
        self.has_decimals = True
        return f'{DECIMAL}{digits}{DECIMAL}'

    def whole(self, it):
        """The same for all of a value, where JSON would write some of it wrongly."""
        if it is None or isinstance(it, (str, bool, int)):
            return it
        if isinstance(it, float):
            return it if it - it == 0 else {'$float': 'NaN' if it != it else 'Infinity' if it > 0 else '-Infinity'}
        if isinstance(it, dict):
            if all(isinstance(key, str) for key in it):
                return {key: self.whole(value) for key, value in it.items()}
            return [{'key': self.whole(key), 'value': self.whole(value)} for key, value in it.items()]
        if isinstance(it, (list, tuple)):
            return [self.whole(one) for one in it]
        return self.whole(self.rest(it))

    # @spec PY-002
    def text(self, it, pairs=False):
        if self.wide:
            it = self.through_memory(it)
        try:
            made = json.dumps(self.whole(it) if pairs else it, default=self.rest, allow_nan=False, separators=(',', ':'))
        except ValueError:
            made = json.dumps(self.whole(it), separators=(',', ':'))
        # Quotes around a number that is exact would make a text of it.
        return made.replace('"\\ue000', '').replace('\\ue000"', '') if self.has_decimals else made


def taken_apart(it):
    """An enum's member that JSON would write as the text or number it is made from."""
    import enum

    return cased(it.name) if isinstance(it, enum.Enum) and not isinstance(it, (str, int)) else it


# ---- What an input has to be ----


class Fit:
    """How a value of a program becomes what a library's own types ask for: the kinds
    of value that this can turn, and what turns one."""

    def __init__(self, takes, turn):
        self.takes, self.turn = takes, turn


def records(kind, fields, make):
    fits = {name: fit for name, fit in ((name, fit_of(hint)) for name, hint in fields.items()) if fit}
    return Fit((dict,), lambda it: make({name: turned(fits.get(name), value) for name, value in it.items()}))


def turned(fit, it):
    return fit.turn(it) if fit and isinstance(it, fit.takes) else it


def member(kind):
    def find(text):
        for one in kind:
            if text in (cased(one.name), one.name, one.value):
                return one
        raise ValueError(f'{text} is none of {", ".join(cased(one.name) for one in kind)}')

    return find


def fit_of(hint):
    """What fits a value to this type, or nothing where it fits as it is."""
    import dataclasses
    import enum
    import io
    import pathlib
    import types
    import typing

    kind, inside = typing.get_origin(hint), typing.get_args(hint)
    if kind is typing.Annotated:
        return fit_of(inside[0])
    if kind in (typing.Union, types.UnionType):
        plain = [one for one in inside if not fit_of(one)]
        takes = {str: str, bytes: bytes, list: list, dict: dict}
        known = tuple(takes[of] for of in (typing.get_origin(one) or one for one in plain) if of in takes)
        fits = [fit for fit in map(fit_of, inside) if fit]

        def first(it):
            return next((fit.turn(it) for fit in fits if isinstance(it, fit.takes)), it) if not isinstance(it, known) else it

        return Fit(sum((fit.takes for fit in fits), ()), first) if fits else None
    if kind in (typing.IO,) or hint in (typing.IO, typing.BinaryIO, io.BytesIO, io.BufferedIOBase, io.RawIOBase):
        return Fit((bytes,), io.StringIO if inside == (str,) else io.BytesIO) if inside != (str,) else Fit((bytes,), lambda it: io.StringIO(it.decode()))
    if hint in (typing.TextIO, io.StringIO, io.TextIOBase):
        return Fit((bytes,), lambda it: io.StringIO(it.decode()))
    of = kind or hint
    if not isinstance(of, type):
        return None
    if issubclass(of, enum.Enum):
        return Fit((str, int), member(of))
    if issubclass(of, pathlib.PurePath):
        return Fit((str,), of)
    if issubclass(of, tuple) and hasattr(of, '_fields'):
        return records(of, hints_of(of), lambda given: of(**given))
    if dataclasses.is_dataclass(of):
        return records(of, hints_of(of), lambda given: of(**given))
    if of is tuple:
        fits = [fit_of(one) for one in inside if one is not ...]
        at = lambda place: fits[place if len(inside) != 2 or inside[1] is not ... else 0] if fits and (place < len(fits) or ... in inside) else None
        return Fit((list, dict), lambda it: tuple(turned(at(place), one) for place, one in enumerate(it.values() if isinstance(it, dict) else it)))
    if of in (set, frozenset):
        fit = fit_of(inside[0]) if inside else None
        return Fit((list, set), lambda it: of(turned(fit, one) for one in it))
    if inside and issubclass(of, collections.abc.Mapping):
        fit = fit_of(inside[-1])
        return fit and Fit((dict,), lambda it: {key: turned(fit, one) for key, one in it.items()})
    if inside and issubclass(of, collections.abc.Iterable):
        fit = fit_of(inside[0])
        return fit and Fit((list,), lambda it: [turned(fit, one) for one in it])
    return None


def hints_of(of):
    import typing

    try:
        return typing.get_type_hints(of)
    except Exception:
        # Some name in them is only there for a type checker.
        return {name: hint for name, hint in getattr(of, '__annotations__', {}).items() if not isinstance(hint, str)}


known_fits = {}


def fits_of(function):
    """How each input of a function is fitted, by its place and by its name."""
    import inspect

    of = getattr(function, '__func__', function)
    key = (id(of), of is function)
    if key not in known_fits:
        fits, places = {}, []
        try:
            inputs = inspect.signature(function).parameters.values()
            hints = hints_of(function.__init__ if isinstance(function, type) else function)
        except (TypeError, ValueError):
            inputs = []
        for one in inputs:
            fit = fit_of(hints[one.name]) if one.name in hints else None
            fits[one.name] = fit
            if one.kind in (one.POSITIONAL_ONLY, one.POSITIONAL_OR_KEYWORD):
                places.append(fit)
            elif one.kind == one.VAR_POSITIONAL:
                places.extend([fit] * 100)
        # It is kept too, so that nothing else gets its number.
        known_fits[key] = (of, places, fits)
    return known_fits[key][1:]


# @spec PY-016
def takes_arrays(function, place):
    """Whether a function wants an array for this input, which is what it says where it
    says something. One that says nothing does if its package uses numpy, but not if it is
    a file of the program's own, which may count on a list."""
    import inspect

    if 'numpy' not in sys.modules:
        return False
    try:
        inputs = inspect.signature(function).parameters
        one = inputs.get(place) if isinstance(place, str) else list(inputs.values())[place]
        said = one.annotation if one else inspect.Parameter.empty
    except (TypeError, ValueError, IndexError):
        said = inspect.Parameter.empty
    if said is not inspect.Parameter.empty:
        return any(word in str(said) for word in ('numpy', 'ndarray', 'NDArray', 'ArrayLike', 'np.'))
    of = getattr(function, '__self__', None)
    name = getattr(function, '__module__', None) or type(of if of is not None else function).__module__
    first = name.split('.')[0]
    if first == 'numpy':
        return True
    if (getattr(sys.modules.get(first), '__file__', None) or HERE).startswith(os.path.join(HERE, 'own')):
        return False
    numpy = sys.modules['numpy']
    modules = [module for name, module in list(sys.modules.items()) if name.split('.')[0] == first]
    return any(numpy in (getattr(module, 'np', None), getattr(module, 'numpy', None)) for module in modules)


def given_as(function, place, fit, it):
    if isinstance(it, Wide):
        it = it.array() if it.kind != 'b1' and takes_arrays(function, place) else it.copy()
    return turned(fit, it)


SIMPLE = (bool, int, float, type(None))


def fitted(function, args, named):
    if all(isinstance(it, SIMPLE) for it in args) and all(isinstance(it, SIMPLE) for it in named.values()):
        return args, named
    places, fits = fits_of(function)
    args = [given_as(function, at, places[at] if at < len(places) else None, it) for at, it in enumerate(args)]
    return args, {name: given_as(function, name, fits.get(name), it) for name, it in named.items()}


# ---- Functions of the program ----

whose = contextvars.ContextVar('whose', default=None)
running = collections.OrderedDict()
asked = {}
waiting = []
asking = 0
gone = collections.deque()
sending = threading.Lock()


class LidraError(Exception):
    pass


class Lent:
    """Tells the program when no library has its function any more."""

    def __init__(self, number):
        self.number = number

    def __del__(self):
        gone.append(self.number)


def say(line):
    global asking
    with sending:
        while gone:
            line = f'{gone.popleft()} un\n{line}'
        data = (line + '\n').encode()
        while data:
            data = data[os.write(4, data):]


# @spec IMP-030, IMP-031, IMP-032, IMP-033
def calling(number, takes):
    """A function that has the program run one of its own, and waits for the value."""
    lent = Lent(number)

    def run(*args, **named):
        global asking
        call = whose.get()
        if call not in running:
            call = next(reversed(running), None)
        turn = running.get(call)
        if turn is None:
            raise RuntimeError("no call to a library is running, so the program's function cannot run")
        given = [*args, *named.values()]
        sent = []
        for at, take in enumerate(takes):
            it = given[at] if at < len(given) else None
            sent.append(json.dumps(hold(it)) if take == 'h' else Writing().text(taken_apart(it)))
        # One of a call's threads asks at a time.
        with turn:
            mine = queue.SimpleQueue()
            with keeping:
                asking += 1
                own = asking
                asked[own] = mine
            waiting.append(mine)
            is_loop = threading.current_thread() is loop_thread
            here.blocks = is_loop
            try:
                say(f'{call} fn {own} {lent.number} ' + '\t'.join(sent))
                while 'back' not in (message := mine.get()):
                    work(message)
            finally:
                here.blocks = False
                waiting.remove(mine)
                del asked[own]
        if 'lost' in message:
            error = LidraError(message['said'])
            error.call, error.lost = call, message['lost']
            raise error
        return message['value']

    import inspect

    run.__signature__ = inspect.Signature([inspect.Parameter(f'value_{at + 1}', inspect.Parameter.POSITIONAL_OR_KEYWORD) for at in range(len(takes))])
    return run


# ---- Libraries ----

loaded = {}
failed = {}


def load(library):
    import importlib

    here.library = library
    try:
        loaded[library] = importlib.import_module(library)
    except BaseException as error:
        failed[library] = error


def module(library):
    if library not in loaded:
        if library not in failed:
            load(library)
        if library in failed:
            raise failed[library]
    return loaded[library]


def plain(name):
    return name.replace('_', '').lower()


def part(thing, name, exact):
    """A member by its name, or by the name that Lidra writes for it."""
    try:
        return getattr(thing, name)
    except AttributeError:
        found = None if exact else next((other for other in dir(thing) if plain(other) == plain(name)), None)
        if not found:
            raise
        return getattr(thing, found)


def find(thing, library, name, exact):
    try:
        for one in name.split('.'):
            thing = part(thing, one, exact)
    except AttributeError as error:
        if hasattr(thing, name):
            raise
        raise AttributeError(f'{library} has nothing called {name}' + (' on this' if error.obj is not loaded.get(library) else '')) from None
    return thing


# ---- Calls ----


def readable(text):
    """The same without halves of letters, so that the program can say it."""
    return ''.join('\ufffd' if '\ud800' <= letter <= '\udfff' else letter for letter in text)


# @spec PY-008, PY-009, PY-013
def fault(error, library):
    import errno
    import traceback

    if isinstance(error, KeyError) and len(error.args) == 1:
        said = f'there is no {error.args[0]!r}'
    else:
        said = str(error) or type(error).__name__
    refusal = getattr(here, 'refused', None)
    if refusal:
        said, here.refused = refusal, None
    if isinstance(error, ImportError):
        said += made_for()
    steps = [step for step in traceback.extract_tb(error.__traceback__) if step.filename != __file__]
    trace = ''.join(traceback.format_list(steps)) + f'{type(error).__name__}: {said}'
    number = getattr(error, 'errno', None)
    kinds = [kind.__name__ for kind in type(error).__mro__[:-1]]
    return json.dumps({
        'name': type(error).__name__,
        'code': errno.errorcode.get(number, '') if isinstance(number, int) else '',
        'said': readable(said),
        'trace': readable(trace),
        'about': readable(str(getattr(error, 'filename', None) or said)),
        'kinds': f' {" ".join(kinds)} ',
    })


def made_for():
    """Says where packages with native parts were fetched for another Python."""
    try:
        with open(os.path.join(HERE, 'python.txt'), encoding='utf-8') as file:
            other = file.read()
    except OSError:
        return ''
    this = f'{sys.version_info[0]}.{sys.version_info[1]}'
    return '' if other == this else f'. The packages were fetched for Python {other}, and this is Python {this}'


loop = None
loop_thread = None


def on_loop(answer):
    """Has the one event loop run something that waits."""
    global loop, loop_thread
    import asyncio

    with keeping:
        if loop is None:
            loop = asyncio.new_event_loop()
            loop_thread = threading.Thread(target=loop.run_forever, daemon=True)
            loop_thread.start()
    return asyncio.run_coroutine_threadsafe(answer, loop)


async def waited(message, answer):
    whose.set(message['id'])
    here.library = message['lib']
    try:
        ended(message, await answer)
    except BaseException as error:
        lost(message, error)


async def made(message, make, args, named):
    return make(*args, **named)


def ended(message, answer):
    came.set(message['came'])
    number, how = message['id'], message['how']
    if how in ('new', 'keep', 'any'):
        said = json.dumps(None if answer is None and how != 'any' else hold(answer))
    else:
        said = Writing(message.get('holds'), message.get('records', ''), message.get('wide', False)).text(taken_apart(answer), message.get('pairs', False))
    saw = f'0 saw {message["lib"]}\t{message["name"]}\t{kind_of(answer)}\n' if message.get('unsure') and 'LIDRA_SAW' in os.environ else ''
    running.pop(number, None)
    say(f'{saw}{number} ok {said}')


def lost(message, error):
    number = message['id']
    running.pop(number, None)
    own = f'me {error.lost}' if isinstance(error, LidraError) and error.call == number else 'no'
    say(f'{number} {own} {fault(error, message["lib"])}')


# @spec PY-012
def work(message):
    if 'drop' in message:
        return let_go(message)
    number, library, name, how = message['id'], message['lib'], message['name'], message['how']
    outer, given = whose.set(number), came.set(message['came'])
    before, here.library = getattr(here, 'library', None), library
    here.refused = None
    running[number] = threading.RLock()
    try:
        on = message['on']
        if how == 'read':
            return ended({**message, 'how': 'call'}, on)
        it = find(module(library) if on is None else on, library, name, message['exact'])
        args, named = message['args'], message.get('named', {})
        for more in [name for name in named if name.startswith('**')]:
            named.update(named.pop(more))
        if not callable(it):
            return ended(message, it)
        if message.get('sees'):
            args = [one if isinstance(one, Wide) else written_out(one) for one in args]
            named = {name: one if isinstance(one, Wide) else written_out(one) for name, one in named.items()}
        message['args'] = message['named'] = None
        args, named = fitted(it, args, named)
        try:
            answer = it(*args, **named)
        except RuntimeError as error:
            # Some things can be made only where an event loop runs.
            if how != 'new' or 'no running event loop' not in str(error):
                raise
            answer = on_loop(made(message, it, args, named)).result()
        # What it was lent goes back before the program goes on, unless the library kept it.
        del args, named
        if hasattr(type(answer), '__await__') and how != 'keep' or is_coroutine(answer):
            if getattr(here, 'blocks', False):
                raise RuntimeError(f'{name} gives its answer later, and a function given to a library cannot wait for that')
            on_loop(waited(message, answer))
        else:
            ended(message, answer)
    except BaseException as error:
        lost(message, error)
    finally:
        whose.reset(outer)
        came.reset(given)
        here.library = before


def is_coroutine(it):
    return type(it).__name__ == 'coroutine'


# @spec PY-007, IMP-048
def let_go(message):
    with keeping:
        kept = held.get(message['drop'])
        if not kept:
            return
        kept.count -= 1
        if kept.count:
            return
        kept.waiting = message['free']
    end(message['drop'], kept)


def end(number, kept):
    """Frees a value that nobody holds. One that others came from waits for these: a
    cursor is of no use once its connection to the database is closed."""
    with keeping:
        if kept.count or kept.under or kept.waiting is None or held.pop(number, None) is None:
            return
        del numbers[id(kept.value)]
    if kept.waiting:
        try:
            answer = part(kept.value, kept.waiting, False)()
            if is_coroutine(answer):
                on_loop(answer)
        except BaseException as error:
            print(f'{type(error).__name__}: {error}', file=sys.stderr)
    with keeping:
        for one in kept.source:
            one.under -= 1
        left = [(numbers.get(id(one.value)), one) for one in kept.source]
    for number, one in left:
        end(number, one)


# ---- What tests saw ----


# @spec TYPING-030
def kind_of(it, deep=0):
    """What a value is, in Lidra's words."""
    for kind, name in ((type(None), 'None'), (bool, 'Bool'), (int, 'Int'), (float, 'Float'), (str, 'Text'), (bytes, 'Bytes')):
        if isinstance(it, kind):
            return name
    if isinstance(it, dict):
        inside = ', '.join(f'{key}: {kind_of(value, deep + 1)}' for key, value in list(it.items())[:12])
        return f'{{ {inside} }}' if deep < 2 else 'an object'
    if isinstance(it, (list, tuple, set, frozenset)):
        kinds = dict.fromkeys(kind_of(one, deep + 1) for one in list(it)[:20])
        return f'List<{" or ".join(kinds) or "nothing"}>'
    names = {'datetime': 'Time', 'date': 'Date', 'timedelta': 'Duration', 'Decimal': 'Decimal'}
    return names.get(type(it).__name__, f'something of its own, {type(it).__name__}')


# ---- Messages ----

todo = queue.SimpleQueue()
beside = {module['name'] for module in MODULES if module.get('together')}


def take(line):
    came.set(())
    try:
        message = json.loads(line, object_hook=reading) if b'"$' in line else json.loads(line)
    except BaseException as error:
        # Only a value that is gone cannot be read.
        return say(f'{json.loads(line)["id"]} no {fault(error, "")}')
    message['came'], message['sees'] = came.get(), b'"$wide"' in line
    if 'back' in message:
        asked[message['back']].put(message)
    elif message.get('lib') in beside:
        threading.Thread(target=work, args=(message,), daemon=True).start()
    elif message.get('inside') and waiting:
        waiting[-1].put(message)
    else:
        todo.put(message)


def hear():
    """Takes what comes, until the program has ended."""
    import select

    parts = {3: b'', 5: b''}
    while True:
        ready = select.select(list(parts), [], [])[0]
        for way in ready:
            data = os.read(way, 1 << 20)
            if not data:
                if way == 3:
                    todo.put(None)
                    return
                del parts[way]
                continue
            *lines, rest = (parts[way] + data).split(b'\n')
            parts[way] = rest
            for line in lines:
                take(line)


def hear_way(way):
    """The same for one way in, since Windows cannot wait for one of several."""
    part = b''
    while data := os.read(way, 1 << 20):
        *lines, part = (part + data).split(b'\n')
        for line in lines:
            take(line)
    if way == 3:
        todo.put(None)


signal.signal(signal.SIGINT, signal.SIG_DFL)
if sys.platform == 'win32':
    for way in 3, 5:
        threading.Thread(target=hear_way, args=(way,), daemon=True).start()
else:
    threading.Thread(target=hear, daemon=True).start()
for one in MODULES:
    load(one['name'])
while (message := todo.get()) is not None:
    work(message)
os._exit(0)
