"""Shows the values of a Lidra program in GDB and LLDB as Lidra writes them.

`lidra debug` starts the debugger with this file. The types are those that debug.rs tells
the debugger of, which this knows by their names and parts. See docs/intent/llvm.
"""

from decimal import Decimal

MOST = 200  # items of a list or map, and letters of a text times ten
DEEPEST = 8  # values inside values
OPENS = False  # the tool writes True here for an editor, where each value can be opened
INSIDE = 1000  # parts of an opened value
NO_VALUE = "<no value here: not there yet, or used for the last time above>"
# What the runtime keeps before the first part of a value that stands in memory of its own.
HEAD = 16
# How many bytes before its letters a text has its size.
BEFORE_LETTERS = 16


def quoted(letters):
    text = letters.decode("utf-8", "backslashreplace")
    for letter, said in (("\\", "\\\\"), ('"', '\\"'), ("\n", "\\n"), ("\t", "\\t"), ("\r", "\\r"), ("{", "\\{")):
        text = text.replace(letter, said)
    return '"' + text + '"'


def more_letters(size):
    return "... and {} more bytes".format(size - MOST * 10) if size > MOST * 10 else ""


def decimal(of):
    digits, power, minus = (of.part(name).number() for name in ("digits", "power", "minus"))
    text = format(Decimal(digits).scaleb(power), "f")
    if "." in text:
        text = text.rstrip("0").rstrip(".")
    return "-" + text if minus else text


def row(count, one):
    said = [one(at) for at in range(min(count, MOST))]
    return ", ".join(said) + (", ... and {} more".format(count - MOST) if count > MOST else "")


def parts_of_case(of):
    """The name of the case that a value is, and its parts after the one that says which."""
    # By their places, since a part that a person wrote may be called `case` as well.
    case = of.parts()[0][1].parts()[0][1].word()
    return case, of.part(case).parts()[1:]


def is_text(of):
    # A record may have a part of this name too, but it never stands in it as a row.
    return of.name() in ("Text", "Bytes") or of.has("letters") and of.part("letters").is_letters()


def is_decimal(of):
    # Only the runtime has numbers of 128 bits, so a record with these names is another thing.
    if not all(of.has(name) for name in ("digits", "power", "minus")):
        return False
    digits = of.part("digits")
    return digits.size_in_memory() == 16 and not digits.is_whole() and not digits.is_union()


def fields(name, parts, deep):
    if not parts:
        return name
    said = [("{}: ".format(own) if len(parts) > 1 else "") + shown(value, deep + 1) for own, value in parts]
    return "{}({})".format(name, ", ".join(said))


def entries(of, deep, both):
    said, more = [], 0
    for at in range(of.part("used").number()):
        entry = of.part("entries").item(at)
        if not entry.part("live").number():
            continue
        if len(said) == MOST:
            more = of.part("count").number() - MOST
            break
        key = shown(entry.part("key"), deep + 1)
        said.append("{}: {}".format(key, shown(entry.part("value"), deep + 1)) if both else key)
    return ", ".join(said) + (", ... and {} more".format(more) if more else "")


def shown(of, deep=0):
    """A value as Lidra writes it."""
    if of.is_letters():
        size = of.size()
        return quoted(of.letters(min(size, MOST * 10))) + more_letters(size)
    if of.is_address():
        if not of.address():
            return NO_VALUE
        if of.name() == "" or not is_lidra(of):
            return "<something of the runtime's own>"
        if deep > DEEPEST:
            return "..."
        of = of.there()
    name = of.name()
    kind = name.split("<")[0]
    if of.is_union():
        return fields(*parts_of_case(of), deep)
    if not of.is_whole():
        return of.word()
    if is_text(of):
        size = of.part("size").number()
        return quoted(of.part("letters").letters(min(size, MOST * 10))) + more_letters(size)
    if kind == "List":
        items = of.part("items")
        return "[{}]".format(row(of.part("count").number(), lambda at: shown(items.item(at), deep + 1)))
    if kind == "Map":
        return "[{}]".format(entries(of, deep, True) or ":")
    if kind == "Set":
        return "Set([{}])".format(entries(of, deep, False))
    if kind == "Option":
        has = of.part("has").number()
        return NO_VALUE if has > 1 else "Some({})".format(shown(of.part("value"), deep + 1)) if has else "None"
    if is_decimal(of):
        return decimal(of)
    if name == "range":
        return "{} to {}".format(of.part("from").number(), of.part("end").number())
    if kind == "Error":
        return of.part("kind").there().part("name").letters_to_end()
    return fields(name, of.parts(), deep)


def opened(of):
    """The parts that an editor shows when a value is opened, each with its name."""
    if of.is_letters():
        return []
    if of.is_address():
        if not of.address() or not of.name() or not is_lidra(of):
            return []
        of = of.there()
    if of.is_union():
        return parts_of_case(of)[1]
    name = of.name()
    kind = name.split("<")[0]
    if not of.is_whole() or is_text(of):
        return []
    if kind == "List":
        items = of.part("items")
        return [("[{}]".format(at), items.item(at)) for at in range(min(of.part("count").number(), INSIDE))]
    if kind in ("Map", "Set"):
        return opened_entries(of, kind == "Map")
    if kind == "Option":
        return [("value", of.part("value"))] if of.part("has").number() == 1 else []
    if is_decimal(of) or name == "range" or kind == "Error":
        return []
    return of.parts()


def opened_entries(of, both):
    found = []
    for at in range(of.part("used").number()):
        entry = of.part("entries").item(at)
        if len(found) == INSIDE:
            break
        if entry.part("live").number():
            key = entry.part("key")
            found.append((shown(key), entry.part("value")) if both else ("[{}]".format(len(found)), key))
    return found


def is_lidra(of):
    """Whether this is one of the types that Lidra tells the debugger of."""
    if not of.is_address():
        return of.is_whole()
    first = of.first_part_at()
    return first is None or first == HEAD


def is_shown(of):
    """Whether this is for `shown`. In an editor so are the runtime's own, which would open."""
    if of.is_letters():
        return OPENS
    return (of.is_address() or of.is_whole()) and (is_lidra(of) or OPENS)


def in_gdb(gdb):
    class Value:
        def __init__(self, value):
            self.value = value
            self.type = value.type.strip_typedefs()

        def is_letters(self):
            """Whether this is the text of a variable, which both debuggers know as a row."""
            return self.type.code == gdb.TYPE_CODE_ARRAY and self.type.target().name == "char"

        def size(self):
            return self.type.sizeof

        def size_in_memory(self):
            return self.type.sizeof

        def is_address(self):
            return self.type.code == gdb.TYPE_CODE_PTR

        def is_union(self):
            return self.type.code == gdb.TYPE_CODE_UNION

        def is_whole(self):
            return self.type.code == gdb.TYPE_CODE_STRUCT

        def name(self):
            of = self.type.target().strip_typedefs() if self.is_address() else self.type
            return "" if of.code == gdb.TYPE_CODE_VOID else of.name or ""

        def address(self):
            return int(self.value)

        def there(self):
            return Value(self.value.dereference())

        def first_part_at(self):
            """How many bytes stand before the first part, if this leads to something with parts."""
            of = self.type.target().strip_typedefs()
            while of.code == gdb.TYPE_CODE_UNION and of.fields():
                of = of.fields()[0].type.strip_typedefs()
            if of.code != gdb.TYPE_CODE_STRUCT:
                return 0
            return of.fields()[0].bitpos // 8 if of.fields() else None

        def has(self, name):
            return any(part.name == name for part in self.type.fields())

        def part(self, name):
            return Value(self.value[name])

        def parts(self):
            return [(part.name, Value(self.value[part])) for part in self.type.fields()]

        def item(self, at):
            return Value(self.value[at])

        def number(self):
            # GDB has no numbers of 128 bits for Python everywhere, nor a Bool that is 2.
            if self.type.code == gdb.TYPE_CODE_BOOL or self.type.sizeof > 8:
                return int.from_bytes(self.letters(self.type.sizeof), "little")
            return int(self.value)

        def word(self):
            return self.value.format_string(raw=True)

        def letters(self, size):
            return bytes(gdb.selected_inferior().read_memory(int(self.value.address), size)) if size else b""

        def letters_to_end(self):
            return self.value.string()

    class Shown:
        def __init__(self, value):
            self.value = value

        def to_string(self):
            try:
                return shown(self.value)
            except gdb.error as why:
                return "<not to be read: {}>".format(why)

    class Opened(Shown):
        """GDB takes a value with `children` for one that can be opened."""

        def __init__(self, value, inside):
            super().__init__(value)
            self.inside = inside

        def children(self):
            return ((name, part.value) for name, part in self.inside)

    def find(value):
        value = Value(value)
        # A register has no address, and is what it is.
        if not is_shown(value) or OPENS and value.value.address is None and not value.is_letters() and not is_lidra(value):
            return None
        try:
            inside = opened(value) if OPENS else []
        except gdb.error:
            inside = []
        return Opened(value, inside) if inside else Shown(value)

    gdb.pretty_printers.append(find)


def in_lldb(lldb, debugger):
    class Value:
        def __init__(self, value):
            self.value = value.GetNonSyntheticValue()
            self.type = value.GetType().GetCanonicalType()

        def is_letters(self):
            """Whether this is the text of a variable, which both debuggers know as a row."""
            return self.type.IsArrayType() and self.type.GetArrayElementType().GetName() == "char"

        def size(self):
            # LLDB counts this row wrong. The runtime keeps the count before the letters.
            return int.from_bytes(self.read(self.value.GetLoadAddress() - BEFORE_LETTERS, 8), "little")

        def size_in_memory(self):
            return self.type.GetByteSize()

        def is_address(self):
            return self.type.IsPointerType()

        def is_union(self):
            return self.type.GetTypeClass() == lldb.eTypeClassUnion

        def is_whole(self):
            return self.type.GetTypeClass() == lldb.eTypeClassStruct

        def name(self):
            of = self.type.GetPointeeType().GetCanonicalType() if self.is_address() else self.type
            return "" if of.GetName() == "void" else of.GetName() or ""

        def address(self):
            return self.value.GetValueAsUnsigned()

        def there(self):
            return Value(self.value.Dereference())

        def first_part_at(self):
            of = self.type.GetPointeeType().GetCanonicalType()
            while of.GetTypeClass() == lldb.eTypeClassUnion and of.GetNumberOfFields():
                of = of.GetFieldAtIndex(0).GetType().GetCanonicalType()
            if of.GetTypeClass() != lldb.eTypeClassStruct:
                return 0
            return of.GetFieldAtIndex(0).GetOffsetInBytes() if of.GetNumberOfFields() else None

        def names(self):
            return [self.type.GetFieldAtIndex(at).GetName() for at in range(self.type.GetNumberOfFields())]

        def has(self, name):
            return name in self.names()

        def part(self, name):
            return Value(self.value.GetChildMemberWithName(name))

        def parts(self):
            return [(name, Value(self.value.GetChildAtIndex(at))) for at, name in enumerate(self.names())]

        def item(self, at):
            is_row = self.type.IsArrayType()
            of = self.type.GetArrayElementType() if is_row else self.type.GetPointeeType()
            start = self.value.GetLoadAddress() if is_row else self.address()
            return Value(self.value.CreateValueFromAddress("item", start + at * of.GetByteSize(), of))

        def number(self):
            return self.value.GetValueAsUnsigned() if self.type.GetBasicType() == lldb.eBasicTypeBool else self.bytes_as_number()

        def bytes_as_number(self):
            size = self.type.GetByteSize()
            is_signed = bool(self.type.GetTypeFlags() & lldb.eTypeIsSigned)
            return int.from_bytes(self.read(self.value.GetLoadAddress(), size), "little", signed=is_signed)

        def read(self, at, size):
            why = lldb.SBError()
            read = self.value.GetProcess().ReadMemory(at, size, why) if size else b""
            if why.Fail():
                raise ValueError(why.GetCString())
            return read

        def word(self):
            return self.value.GetValue() or ""

        def letters(self, size):
            return self.read(self.value.GetLoadAddress(), size)

        def letters_to_end(self):
            return self.value.GetProcess().ReadCStringFromMemory(self.address(), MOST, lldb.SBError())

    def summary(value, _):
        try:
            return shown(Value(value))
        except ValueError as why:
            return "<not to be read: {}>".format(why)

    def is_shown_type(of, _):
        class Typed(Value):
            def __init__(self):
                self.type = of.GetCanonicalType()

        return is_shown(Typed())

    class Opened:
        def __init__(self, value, _):
            self.value = value
            # LLDB asks whether there is anything inside before it has this updated.
            self.update()

        def update(self):
            try:
                self.inside = opened(Value(self.value))
            except ValueError:
                self.inside = []
            return False

        def has_children(self):
            return bool(self.inside)

        def num_children(self):
            return len(self.inside)

        def get_child_index(self, name):
            return next((at for at, (own, _) in enumerate(self.inside) if own == name), -1)

        def get_child_at_index(self, at):
            if not 0 <= at < len(self.inside):
                return None
            name, part = self.inside[at]
            made = self.value.CreateValueFromAddress(name, part.value.GetLoadAddress(), part.value.GetType())
            # What comes of a value that was read without its parts is without them too.
            made.SetPreferSyntheticValue(True)
            return made

    globals().update(lidra_summary=summary, lidra_is_shown=is_shown_type, LidraOpened=Opened)
    own = __name__
    if OPENS:
        debugger.HandleCommand("type synthetic add -w lidra -l {0}.LidraOpened --recognizer-function {0}.lidra_is_shown".format(own))
    debugger.HandleCommand("type summary add -e -w lidra -F {0}.lidra_summary --recognizer-function {0}.lidra_is_shown".format(own))
    debugger.HandleCommand("type category enable lidra")


def __lldb_init_module(debugger, _):
    import lldb

    in_lldb(lldb, debugger)


try:
    import gdb
except ImportError:
    pass
else:
    in_gdb(gdb)
