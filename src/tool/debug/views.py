"""Shows the values of a Lidra program in GDB and LLDB as Lidra writes them.

`lidra debug` starts the debugger with this file. The types are those that debug.rs tells
the debugger of, which this knows by their names and parts. See docs/intent/llvm.
"""

from decimal import Decimal

MOST = 200  # items of a list or map, and letters of a text times ten
DEEPEST = 8  # values inside values
NO_VALUE = "<no value here: not there yet, or used for the last time above>"
# What the runtime keeps before the first part of a value that stands in memory of its own.
HEAD = 16


def quoted(letters):
    text = letters.decode("utf-8", "backslashreplace")
    for letter, said in (("\\", "\\\\"), ('"', '\\"'), ("\n", "\\n"), ("\t", "\\t"), ("\r", "\\r"), ("{", "\\{")):
        text = text.replace(letter, said)
    return '"' + text + '"'


def decimal(of):
    digits, power, minus = (of.part(name).number() for name in ("digits", "power", "minus"))
    text = format(Decimal(digits).scaleb(power), "f")
    if "." in text:
        text = text.rstrip("0").rstrip(".")
    return "-" + text if minus else text


def row(count, one):
    said = [one(at) for at in range(min(count, MOST))]
    return ", ".join(said) + (", ... and {} more".format(count - MOST) if count > MOST else "")


def fields(name, of, deep):
    parts = [part for part in of.parts() if part[0] != "case"]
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
    if of.is_address():
        name = of.name()
        if not of.address():
            return NO_VALUE
        if name == "":
            return "<something of the runtime's own>"
        if deep > DEEPEST:
            return "..."
        of = of.there()
    name = of.name()
    kind = name.split("<")[0]
    if of.is_union():
        case = of.parts()[0][1].part("case").word()
        return fields(case, of.part(case), deep)
    if not of.is_whole():
        return of.word()
    if name in ("Text", "Bytes") or of.has("letters"):
        size = of.part("size").number()
        said = quoted(of.part("letters").letters(min(size, MOST * 10)))
        return said + ("... and {} more bytes".format(size - MOST * 10) if size > MOST * 10 else "")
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
    if of.has("digits"):
        return decimal(of)
    if of.has("whole") and of.has("from"):
        return "{} to {}".format(of.part("from").number(), of.part("end").number())
    if kind == "Error":
        return of.part("kind").there().part("name").letters_to_end()
    return fields(name, of, deep)


def is_lidra(of):
    """Whether this is one of the types that Lidra tells the debugger of."""
    if not of.is_address():
        return of.is_whole()
    first = of.first_part_at()
    return first is None or first == HEAD


def in_gdb(gdb):
    class Value:
        def __init__(self, value):
            self.value = value
            self.type = value.type.strip_typedefs()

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
            return [(part.name, Value(self.value[part.name])) for part in self.type.fields()]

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

    def find(value):
        value = Value(value)
        return Shown(value) if (value.is_address() or value.is_whole()) and is_lidra(value) else None

    gdb.pretty_printers.append(find)


def in_lldb(lldb, debugger):
    class Value:
        def __init__(self, value):
            self.value = value.GetNonSyntheticValue()
            self.type = value.GetType().GetCanonicalType()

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
            return [(name, self.part(name)) for name in self.names()]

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

    def is_shown(of, _):
        class Typed(Value):
            def __init__(self):
                self.type = of.GetCanonicalType()

        of_it = Typed()
        return (of_it.is_address() or of_it.is_whole()) and is_lidra(of_it)

    globals().update(lidra_summary=summary, lidra_is_shown=is_shown)
    own = __name__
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
