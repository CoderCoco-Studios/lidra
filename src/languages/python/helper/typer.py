"""Reads the types of a Python package and says what it offers in Lidra's words, one
thing to a line, with tabs between its parts:

    none                                 the package has no such module
    module   name                        where the functions are, if the name does not say
    modules  name...                     what to choose from, where nothing was asked for
    by       package                     what the types come from, if not from the package
    several  name  module...             where a name is that is not with the others
    lacks    name  name...               nothing has this name, and what there is
    held     Name                        a type that stays in the library
    freed    Name  function              what is called when its last holder lets go
    record   Name  /  field  name  kind  a type of plain values
    cases    Name  case...               a type that is one of these
    shape    Type  name  theirs          a function, on a held type or on nothing. After
                                         a type of its own stands a dot: `Image.`
    guessed                              nobody wrote down the types of this one
    input    name  theirs  how  kind...  how: needed, named, open, each (a list), option, or
                                         either: an option that may stand without a name
    gives    kind                        what comes back, if anything does
    generics name...                     types that each call says anew

Where several kinds are named, any of them will do."""

# @spec PY-001, PY-002, PY-003, PY-004
import os
import re
import site
import sys

tools, community, package, asked_module, is_said, wanted, called, taken, words, guess, *folders = sys.argv[1:]
# What the machine itself has installed is not what the program gets.
site.getsitepackages = lambda *_: []
site.ENABLE_USER_SITE = False
STANDARD = [folder for folder in sys.path if folder != os.path.dirname(os.path.abspath(__file__))]
sys.path[:] = [*STANDARD, *([community] if community else []), *folders, tools]

from mypy import build, modulefinder, nodes, options, types  # noqa: E402
from mypy.expandtype import expand_type  # noqa: E402
from mypy.maptype import map_instance_to_supertype  # noqa: E402

wanted = [name for name in wanted.split(',') if name]
called = {name.replace('_', '').lower() for name in called.split(',') if name}
RESERVED = set(words.split(','))
TAKEN = set(taken.split(','))
lines = []


def say(*parts):
    lines.append('\t'.join(parts))


def done():
    sys.stdout.write('\n'.join(lines) + '\n')
    sys.stdout.flush()
    os._exit(0)


# ---- Reading ----


def read(modules):
    how = options.Options()
    how.incremental = False
    how.cache_dir = os.devnull
    how.python_executable = sys.executable
    how.python_version = sys.version_info[:2]
    how.follow_untyped_imports = True
    how.ignore_missing_imports = True
    how.ignore_errors = True
    how.preserve_asts = True
    how.semantic_analysis_only = False
    text = '\n'.join(f'import {name}' for name in modules)
    return build.build([modulefinder.BuildSource(None, 'lidra_probe', text)], how).files


def plain(name):
    return re.sub(r'[-_.]+', '-', name).lower()


def files_of():
    """The files of the package's own, as it lists them, and the module that each is."""
    for folder in folders:
        for entry in os.listdir(folder):
            if entry.endswith('.dist-info') and plain(entry.removesuffix('.dist-info').rsplit('-', 1)[0]) == plain(package):
                with open(os.path.join(folder, entry, 'RECORD'), encoding='utf-8') as file:
                    paths = [line.split(',')[0] for line in file]
                for path in paths:
                    found = re.fullmatch(r'((?:\w+/)*\w+)(\.pyi?|\.[\w-]+\.so|\.so|\.pyd|\.cp\w+-\w+\.pyd)', path)
                    if found:
                        yield found[1].removesuffix('/__init__').replace('/', '.'), os.path.join(folder, path)


def has(files, module, name):
    """What a module has under a name, or under the name that Lidra writes for it."""
    names = files[module].names if module in files else {}
    if name in names:
        return name, names[name]
    return next(((other, it) for other, it in names.items() if name in (snake(other), pascal(other))), None)


def is_public(module):
    return not any(part.startswith('_') or part in ('tests', 'test', 'testing', 'conftest') for part in module.split('.'))


def is_own(it, module):
    """Whether a name was made in this module, and not only imported there."""
    return getattr(it.node, 'fullname', '').rsplit('.', 1)[0] == module


# @spec PY-003
def choose():
    """The module that has what is wanted, and everything that was read."""
    all_ = dict(files_of())
    tops = [name for name in all_ if '.' not in name and is_public(name)] or [name for name in all_ if '.' not in name]
    if is_said == '1' or not tops or asked_module in tops and not wanted:
        return asked_module, read([asked_module])
    tops.sort(key=lambda name: plain(name) != plain(package))
    files = read(tops)
    for top in tops:
        if wanted and all(has(files, top, name) for name in wanted):
            return top, files
    inside = [name for name in all_ if is_public(name)]
    if not wanted:
        offers = [top for top in tops if any(is_own(it, top) or it.module_public for name, it in files[top].names.items() if not name.startswith('__'))] if tops[0] in files else []
        if not offers or not names_of(files, tops[0]):
            say('modules', *sorted(inside))
            done()
        return tops[0], files

    # Reading every module takes long, so only those whose text has a name count.
    def names_in(module):
        try:
            with open(all_[module], encoding='utf-8', errors='replace') as file:
                text = file.read()
        except OSError:
            return []
        return [name for name in wanted if re.search(rf'\b{re.escape(name)}\b', text)] if all_[module].endswith(('.py', '.pyi')) else []

    likely = [module for module in inside if names_in(module)]
    files = read([*tops, *likely])
    where = {name: [module for module in [*tops, *likely] if has(files, module, name) and is_own(has(files, module, name)[1], module)] or [module for module in [*tops, *likely] if has(files, module, name)] for name in wanted}
    whole = [module for module in dict.fromkeys(sum(where.values(), [])) if all(has(files, module, name) for name in wanted)]
    first = [module for module in whole if all(module in where[name] for name in wanted)] or whole
    if len(first) == 1:
        return first[0], files
    if all(where.values()):
        for name in wanted:
            say('several', name, *(first or where[name]))
        done()
    return max(tops, key=lambda top: len(names_of(files, top))), files


def names_of(files, module):
    """The names that a module offers to others."""
    if module not in files:
        return []
    tree = files[module]
    return [name for name, it in tree.names.items() if not name.startswith('_') and it.module_public and not isinstance(it.node, nodes.MypyFile) and (is_own(it, module) or it.module_public and (tree.is_stub or not is_foreign(it)))]


def is_foreign(it):
    return getattr(it.node, 'fullname', '').split('.')[0] in sys.stdlib_module_names


# ---- Names ----


def snake(name):
    made = re.sub(r'([a-z0-9])([A-Z])', r'\1_\2', name)
    made = re.sub(r'([A-Z])([A-Z][a-z])', r'\1_\2', made).lower().strip('_')
    return f'py_{made}' if made in RESERVED or not made or made[0].isdigit() else made


def pascal(name):
    parts = [part for part in re.split(r'[^A-Za-z0-9]+', name) if part]
    return ''.join(part[0].upper() + part[1:] for part in parts).lstrip('0123456789') or 'Value'


def cased(name):
    parts = [part for part in name.split('_') if part]
    return ''.join(part[:1].upper() + (part[1:].lower() if part.isupper() else part[1:]) for part in parts)


names = {}
used = set(TAKEN)
waiting = []
reached = set()


def name_of(key, own):
    if key in names:
        return names[key]
    base = pascal(own)
    name, number = base, 2
    if own in wanted:
        name = own
    while name in used and name not in wanted or name in names.values():
        name = f'Py{base}{"" if number == 2 else number - 1}' if base in TAKEN else f'{base}{number}'
        number += 1
    used.add(name)
    names[key] = name
    return name


def reach(key, own, it):
    name = name_of(key, own)
    if name not in reached:
        reached.add(name)
        waiting.append((name, it))
    return name


# ---- Kinds ----

TEXTS = {'builtins.str', 'pathlib.Path', 'pathlib.PurePath', 'os.PathLike', 'uuid.UUID', 'pathlib.PosixPath'}
BYTES = {'builtins.bytes', 'builtins.bytearray', 'builtins.memoryview', 'typing_extensions.Buffer', 'collections.abc.Buffer', '_collections_abc.Buffer'}
LISTS = {'builtins.list', 'typing.Sequence', 'typing.Iterable', 'typing.Collection', 'typing.MutableSequence', 'collections.deque', 'typing.Iterator', 'typing.Generator', 'typing.Reversible', 'typing.Container', 'typing.KeysView', 'typing.ValuesView', 'builtins.range', '_typeshed.SupportsNext', '_typeshed.SupportsIter'}
MAPS = {'builtins.dict', 'typing.Mapping', 'typing.MutableMapping', '_typeshed.SupportsKeysAndGetItem', '_typeshed.SupportsItems'}
SETS = {'builtins.set', 'builtins.frozenset', 'typing.AbstractSet', 'typing.MutableSet'}
WHOLE = {'typing.SupportsIndex', 'typing.SupportsInt', '_typeshed.SupportsTrunc'}
FLOATS = {'typing.SupportsFloat', '_typeshed.ConvertibleToFloat', 'numbers.Real', 'numbers.Number'}
PLAIN = {'datetime.date': 'Date', 'datetime.time': 'TimeOfDay', 'datetime.timedelta': 'Duration', 'decimal.Decimal': 'Decimal'}
READS = {'typing.IO', 'typing.BinaryIO', 'typing.TextIO', 'io.BytesIO', 'io.BufferedIOBase', 'io.RawIOBase', 'io.StringIO', 'io.TextIOBase', '_typeshed.SupportsRead', '_typeshed.SupportsReadline', '_typeshed.SupportsNoArgReadline'}
WAITS = {'typing.Awaitable', 'typing.Coroutine', '_asyncio.Future', '_asyncio.Task', 'asyncio.futures.Future', 'asyncio.tasks.Task'}
KEYS = {'Text', 'Int', 'Bool', 'Date', 'Time'}

generics = {}
in_shape = False
in_given = False
# Whether the function that is read now is written in a stub, so that Python itself
# does not know what it takes when it runs.
only_stub = False


def generic_of(it):
    if it.id in generics:
        return generics[it.id]
    base = pascal(it.name)
    name, number = ('T' if base in used else base), 2
    while name in used or name in generics.values():
        name, number = f'T{number}', number + 1
    generics[it.id] = name
    return name


def unique(kinds):
    return list(dict.fromkeys(kinds))


def wrap(outer, kinds):
    return [f'{outer}<{kind}>' for kind in kinds]


def open_(deep, into):
    return ['Any']


def kinds(it, into, hint, deep=0):
    """The kinds of value that fit a type: those a program may give, or the one that
    comes back."""
    it = types.get_proper_type(it)
    if deep > 5 or it is None or isinstance(it, (types.AnyType, types.UnboundType)):
        return open_(deep, into)
    if isinstance(it, (types.NoneType, types.UninhabitedType)):
        return []
    if isinstance(it, types.LiteralType):
        return [quoted(it.value)] if into and not deep and isinstance(it.value, str) and it.value.isprintable() else kinds(it.fallback, into, hint, deep)
    if isinstance(it, types.UnionType):
        return of_union(it, into, hint, deep)
    if isinstance(it, types.TypeVarType):
        if it.values:
            return kinds(it.values[0], into, hint, deep)
        above = types.get_proper_type(it.upper_bound)
        if isinstance(above, types.Instance) and above.type.fullname != 'builtins.object':
            return kinds(above, into, hint, deep)
        return [generic_of(it)] if in_shape and it.id.raw_id < 0 or it.id in generics else open_(deep, into)
    if isinstance(it, types.TupleType):
        return of_tuple(it, into, hint, deep)
    if isinstance(it, types.TypedDictType):
        own = it.fallback.type
        name = own.name if own.fullname not in ('typing._TypedDict', 'typing_extensions._TypedDict') else hint
        return [reach(own.fullname + '|' + ','.join(it.items), name, it)]
    if isinstance(it, types.CallableType):
        return of_function(it, hint) if into else open_(deep, into)
    if isinstance(it, types.Overloaded):
        return kinds(it.items[0], into, hint, deep)
    if isinstance(it, types.Instance):
        return of_instance(it, into, hint, deep)
    return open_(deep, into)


def quoted(text):
    return '"' + text.replace('\\', '\\\\').replace('"', '\\"').replace('{', '\\{') + '"'


def above(it, fullname):
    """The arguments of a type as one that it comes from, such as `list`, has them."""
    base = next(one for one in it.type.mro if one.fullname == fullname)
    return map_instance_to_supertype(it, base).args


def of_instance(it, into, hint, deep):
    info, name = it.type, it.type.fullname
    lineage = [one.fullname for one in info.mro]
    inside = lambda at: kinds(it.args[at], into, hint, deep + 1) if at < len(it.args) else ['Any']
    if name == 'builtins.bool' or name in ('numpy.bool', 'numpy.bool_'):
        return ['Bool']
    if info.is_enum:
        if 'builtins.str' in lineage:
            return ['Text']
        if 'builtins.int' in lineage or 'enum.Flag' in lineage:
            return ['Int']
        return [reach(name, info.name, it)]
    if name == 'builtins.int' or name in WHOLE or 'numpy.integer' in lineage:
        return ['Int']
    if name == 'builtins.float' or name in FLOATS or 'numpy.floating' in lineage:
        return ['Float', 'Int'] if into and not deep else ['Float']
    if name in TEXTS or 'builtins.str' in lineage and not (info.name in wanted and into):
        return [] if into and name == 'uuid.UUID' else ['Text']
    if name in BYTES or 'builtins.bytes' in lineage:
        return ['Bytes']
    if name == 'datetime.datetime':
        return ['Time', 'LocalTime'] if into else ['Time']
    if name in PLAIN:
        return [PLAIN[name]]
    if name in WAITS:
        return kinds(it.args[-1], into, hint, deep) if it.args else ['Any']
    if name in READS and into:
        text = name in ('typing.TextIO', 'io.StringIO', 'io.TextIOBase') or it.args and kinds(it.args[0], False, hint, 1) == ['Text']
        # What only a stub says, Python cannot turn a value into when it runs.
        return [] if only_stub else ['Text', 'Bytes'] if text else ['Bytes']
    if name == 'builtins.tuple':
        return wrap('List', inside(0))
    if name in ('builtins.object', 'builtins.type', 'builtins.function', 'types.ModuleType', 'typing.Hashable', 'types.FunctionType'):
        return open_(deep, into)
    if name in SETS:
        return [kind for kind in wrap('Set', inside(0)) if kind[4:-1] in KEYS] or wrap('List', inside(0))
    if name in LISTS:
        return wrap('List', inside(0))
    if name in MAPS:
        return of_map(it.args, into, hint, deep)
    if info.name not in wanted:
        for base in ('builtins.list', 'builtins.dict', 'typing.MutableMapping', 'typing.Mapping'):
            if base in lineage:
                args = above(it, base)
                return wrap('List', kinds(args[0], into, hint, deep + 1)) if base == 'builtins.list' else of_map(args, into, hint, deep)
    if record_of(it):
        return [reach(name, info.name, it)] if not (into and only_stub and 'dataclass' in info.metadata) else []
    if info.is_protocol and into:
        return []
    return [reach(name, info.name, it)]


def of_map(args, into, hint, deep):
    if len(args) < 2:
        return ['Map<Text, Any>']
    keys = [kind for kind in kinds(args[0], into, hint, deep + 1) if kind in KEYS] or ['Text']
    return [f'Map<{key}, {value}>' for key in keys for value in kinds(args[1], into, hint, deep + 1)]


def of_tuple(it, into, hint, deep):
    if it.partial_fallback.type.is_named_tuple:
        info = it.partial_fallback.type
        return [reach(info.fullname, info.name, it)]
    if not it.items or any(isinstance(one, types.UnpackType) for one in it.items):
        return ['List<Any>']
    each = [kinds(one, into, hint, deep + 1) for one in it.items]
    shared = [kind for kind in each[0] if all(kind in one for one in each)]
    if shared:
        return wrap('List', shared)
    return [reach(str(it), hint, it)] if len(it.items) <= len(PLACES) else ['List<Any>']


PLACES = ['first', 'second', 'third', 'fourth', 'fifth', 'sixth', 'seventh', 'eighth']


def of_union(it, into, hint, deep):
    real = [one for one in map(types.get_proper_type, it.items) if not isinstance(one, types.NoneType)]
    empty = len(real) < len(it.items)
    if real and all(isinstance(one, types.LiteralType) and isinstance(one.value, str) for one in real):
        found = [' or '.join(quoted(one.value) for one in real)] if into and not deep and len(real) < 13 and all(one.value.isprintable() for one in real) else ['Text']
    else:
        found = unique(kind for one in real for kind in kinds(one, into, hint, deep))
        if 'Text' in found:
            found.sort(key=lambda kind: kind != 'Text')
        if not into and set(found) == {'Int', 'Float'}:
            found = ['Float']
        if not into and set(found) == {'Bool', 'Int'}:
            found = ['Int']
        # One kind has to come back.
        if not into and len(found) > 1:
            found = open_(deep, into)
    if not empty or not found or found[0] == 'Any':
        return found
    maybe = wrap('Option', ['Text' if kind.startswith('"') else kind for kind in found])
    return [*found, *maybe] if into and not deep else maybe


def of_function(it, hint):
    """The functions of the program that a library may be given."""
    global in_given
    outer, in_given = in_given, True
    given = [(kinds(one, False, name or hint, 1) or ['Any'])[0] for one, name, kind in zip(it.arg_types, it.arg_names, it.arg_kinds) if kind.is_positional()]
    said = [snake(name) if name else f'value_{at + 1}' for at, name in enumerate(it.arg_names)]
    if it.is_ellipsis_args:
        given, said = ['Any'] * 4, [f'value_{at + 1}' for at in range(4)]
    in_given = outer
    back = kinds(it.ret_type, True, hint, 1)
    gives = [f' -> {kind}' for kind in back] or ['']
    if back[:1] == ['Any']:
        gives.append('')
    counts = range(len(given), -1, -1) if it.is_ellipsis_args else [len(given)]
    listed = lambda count: ', '.join(f'{said[at]}: {given[at]}' if count > 1 else given[at] for at in range(count))
    return [f'fn({listed(count)}){kind}' for count in counts for kind in gives]


# ---- Records ----


def record_of(it):
    """The fields of a type of plain values, each with its type and whether it has to be
    there, or nothing."""
    if isinstance(it, types.TypedDictType):
        return [(name, of, name in it.required_keys) for name, of in it.items.items()]
    if isinstance(it, types.TupleType):
        info = it.partial_fallback.type
        if info.is_named_tuple:
            return [(name, of, True) for name, of in zip([own for own, one in info.names.items() if isinstance(one.node, nodes.Var) and not own.startswith('_')], it.items)]
        return [(name, of, True) for name, of in zip(PLACES, it.items)]
    if isinstance(it, types.Instance) and 'dataclass' in it.type.metadata:
        fields = [one['name'] for one in it.type.metadata['dataclass'].get('attributes', []) if one.get('is_in_init', True)]
        found = [(name, it.type.get(name)) for name in fields]
        return [(name, expand(one.node.type, it), True) for name, one in found if one and isinstance(one.node, nodes.Var) and one.node.type]
    return None


def expand(of, it):
    """A type inside a class, with what the class was given for its own."""
    if of is None or not isinstance(it, types.Instance):
        return of
    known = {one.id: value for one, value in zip(it.type.defn.type_vars, it.args)}
    return expand_type(of, known) if known else of


# ---- Shapes ----


def literal(it):
    """What a default says of the type of its input."""
    if isinstance(it, nodes.UnaryExpr):
        return literal(it.expr)
    if isinstance(it, nodes.StrExpr):
        return ['Text']
    if isinstance(it, nodes.BytesExpr):
        return ['Bytes']
    if isinstance(it, nodes.IntExpr):
        return ['Int', 'Float']
    if isinstance(it, nodes.FloatExpr):
        return ['Float', 'Int']
    if isinstance(it, nodes.NameExpr) and it.name in ('True', 'False'):
        return ['Bool']
    return ['Any']


def returns(it):
    """The values that a function gives back, from its code."""
    found = []

    def walk(block):
        for one in block.body:
            if isinstance(one, nodes.ReturnStmt) and one.expr is not None:
                found.append(one.expr)
            for name in ('body', 'else_body', 'finally_body'):
                inner = getattr(one, name, None)
                for each in inner if isinstance(inner, list) else [inner]:
                    if isinstance(each, nodes.Block) and not isinstance(one, (nodes.FuncDef, nodes.ClassDef)):
                        walk(each)
            for each in getattr(one, 'handlers', []):
                walk(each)

    walk(it.body)
    return found


def looks(it):
    """The kind that an expression gives, where its form alone says so."""
    if isinstance(it, nodes.CallExpr):
        known = {'str': 'Text', 'repr': 'Text', 'len': 'Int', 'int': 'Int', 'float': 'Float', 'bool': 'Bool', 'isinstance': 'Bool', 'bytes': 'Bytes'}
        if isinstance(it.callee, nodes.NameExpr):
            return known.get(it.callee.name, 'Any')
        if isinstance(it.callee, nodes.MemberExpr) and isinstance(it.callee.expr, nodes.StrExpr) and it.callee.name in ('join', 'format', 'replace'):
            return 'Text'
        return 'Any'
    if isinstance(it, nodes.ComparisonExpr) or isinstance(it, nodes.UnaryExpr) and it.op == 'not':
        return 'Bool'
    if isinstance(it, nodes.OpExpr) and it.op in ('+', '%') and looks(it.left) == 'Text':
        return 'Text'
    return literal(it)[0]


def guessed(on, name, theirs, it, is_method, gives=None):
    """A function whose types nobody wrote down, from its defaults and what it returns."""
    say('shape', on, name, theirs)
    say('guessed')
    for one in it.arguments[1 if is_method else 0:]:
        own = one.variable.name
        kind = one.kind
        if kind == nodes.ARG_STAR2:
            say('input', snake(own), f'**{own}', 'option', 'Map<Text, Any>')
            continue
        how = 'each' if kind == nodes.ARG_STAR else 'named' if kind == nodes.ARG_NAMED else 'either' if kind == nodes.ARG_OPT else 'option' if kind.is_optional() else 'needed'
        say('input', snake(own), own, how, *(literal(one.initializer) if one.initializer else ['List<Any>'] if how == 'each' else ['Any']))
    if gives:
        say('gives', gives)
        return
    all_ = returns(it)
    found = unique(map(looks, all_))
    say('gives', *(['Any'] if it.is_generator or len(found) > 1 else found))


def variants(it):
    """A function once for each type that one like `AnyStr` stands for."""
    for one in it.variables:
        if isinstance(one, types.TypeVarType) and one.values:
            return [expand_type(it, {one.id: value}) for value in one.values[:2]]
    return [it]


def shape(on, name, theirs, it, is_method, gives=None):
    global in_shape
    for each in variants(it):
        generics.clear()
        in_shape = True
        say('shape', on, name, theirs)
        inputs = list(zip(each.arg_types, each.arg_names, each.arg_kinds))[1 if is_method else 0:]
        # mypy forgets the names that nobody can use, as in `__getitem__`.
        written = getattr(each.definition, 'arg_names', []) if isinstance(each.definition, nodes.FuncDef) else []
        written = written[1:] if is_method else written
        for at, (of, own, kind) in enumerate(inputs):
            if own is None and at < len(written) and written[at]:
                own = f'__{written[at].strip("_")}'
            hidden = own is None or own.startswith('__') and not own.endswith('__')
            own = (own or '').strip('_') if hidden else own
            said = snake(own) if own else f'value_{at + 1}'
            if kind == nodes.ARG_STAR2:
                of = types.get_proper_type(of)
                for option, inner in of.items.items() if isinstance(of, types.TypedDictType) else ():
                    say('input', snake(option), option, 'option', *without(kinds(inner, True, option)))
                if not isinstance(of, types.TypedDictType) and own:
                    say('input', snake(own), f'**{own}', 'option', *wrap('Map', [f'Text, {inner}' for inner in kinds(of, True, own, 1) or ['Any']]))
                continue
            how = 'each' if kind == nodes.ARG_STAR else 'named' if kind == nodes.ARG_NAMED else 'needed' if not kind.is_optional() else 'open' if hidden else 'either' if kind == nodes.ARG_OPT else 'option'
            found = kinds(of, True, own or name)
            say('input', said, own or said, how, *(without(found) if kind.is_optional() else wrap('List', found or ['Any']) if how == 'each' else found))
        say('gives', *([gives] if gives else kinds(each.ret_type, False, f'{theirs.strip("_")}_result')))
        if generics:
            say('generics', *generics.values())
        in_shape = False


def without(found):
    """The kinds of an input that is left out where there is none."""
    return [kind for kind in found if not kind.startswith('Option<') or f'{kind[7:-1]}' not in found and not found[0].startswith('"')]


def functions(on, name, theirs, node, is_method, gives=None, of=None):
    """Every way to call a function. Gives whether there is one."""
    global only_stub
    if isinstance(node, nodes.Decorator):
        inner = types.get_proper_type(node.var.type) or None
        if isinstance(inner, types.AnyType) or inner is None:
            inner = node.func.type
        if inner is None:
            guessed(on, name, theirs, node.func, is_method, gives)
            return True
    elif isinstance(node, nodes.OverloadedFuncDef):
        inner = node.type
        if inner is None:
            return functions(on, name, theirs, node.items[-1] if node.impl is None else node.impl, is_method, gives, of)
    elif isinstance(node, nodes.FuncDef):
        inner = node.type
        if inner is None:
            guessed(on, name, theirs, node, is_method, gives)
            return True
    else:
        inner = types.get_proper_type(getattr(node, 'type', None))
    inner = types.get_proper_type(expand(inner, of))
    if isinstance(inner, types.Instance):
        call = inner.type.get_method('__call__')
        inner, is_method = (types.get_proper_type(call.type), True) if call else (None, False)
    if not isinstance(inner, (types.CallableType, types.Overloaded)):
        return False
    start = len(lines)
    for one in inner.items:
        shape(on, name, theirs, one, is_method, gives)
    if len(inner.items) > 1:
        lines[start:] = joined(lines[start:])
    return True


def joined(all_):
    """Makes one of the ways to call a function that take the same. Python tells them
    apart by what they are called on, which nobody knows before the program runs."""
    ways = {}
    for line in all_:
        if line.startswith('shape\t'):
            way = []
        if line.startswith('gives'):
            ways.setdefault('\n'.join(way), []).append(line[6:])
            continue
        way.append(line)
    made = []
    for way, gives in ways.items():
        gives = unique(gives)
        one = gives[0] if len(gives) == 1 else 'Float' if set(gives) == {'Int', 'Float'} else 'Any'
        made += [*way.split('\n'), f'gives\t{one}']
    return made


# What Python writes with signs, or with functions of its own.
SIGNS = {'__getitem__': 'item', '__setitem__': 'set_item', '__len__': 'count', '__iter__': 'items', '__str__': 'to_text', '__call__': 'call'}


def describe(name, it):
    fields = record_of(it)
    if fields is not None:
        say('record', name)
        for own, of, needed in fields:
            found = kinds(of, False, own, 1)
            if found:
                say('field', snake(own), found[0] if needed or found[0].startswith('Option<') else f'Option<{found[0]}>')
        return
    info = it.type
    if info.is_enum:
        say('cases', name, *(cased(own) for own in info.names if isinstance(info.names[own].node, nodes.Var) and not own.startswith('_') and own in info.enum_members))
        return
    say('held', name)
    if info.get('__exit__') and info.get('close'):
        say('freed', name, 'close')
    members = {}
    for base in info.mro:
        if base.fullname == 'builtins.object':
            continue
        for own, one in base.names.items():
            members.setdefault(own, (base, one))
    ours = {snake(own) for own in members if not own.startswith('_')}
    for own, (base, one) in members.items():
        said = SIGNS.get(own) if own.startswith('_') else snake(own)
        if not said or own in SIGNS and said in ours or wanted_only(said, own):
            continue
        member(name, said, own, base, one.node, it)
    if not wanted_only('to_text', '__str__') and '__str__' not in members and 'to_text' not in ours:
        say('shape', name, 'to_text', '__str__')
        say('gives', 'Text')


def wanted_only(*own):
    return called and not any(name.replace('_', '').lower() in called for name in own)


def member(on, said, own, base, node, it):
    global only_stub
    only_stub = is_stub(base)
    if own == '__str__':
        say('shape', on, said, own)
        return say('gives', 'Text')
    of = map_instance_to_supertype(it, base)
    func = node.func if isinstance(node, nodes.Decorator) else node
    if isinstance(node, nodes.OverloadedFuncDef) and node.items and isinstance(node.items[0], nodes.Decorator) and node.items[0].func.is_property:
        node, func = node.items[0], node.items[0].func
    if isinstance(func, nodes.FuncDef) and func.is_property:
        back = types.get_proper_type(expand(func.type, of))
        say('shape', on, said, own)
        if back is None:
            say('guessed')
        found = kinds(types.get_proper_type(back.ret_type), False, own) if isinstance(back, types.CallableType) else ['Any']
        return say('gives', *found)
    if isinstance(func, (nodes.FuncDef, nodes.OverloadedFuncDef)):
        first = func.items[0] if isinstance(func, nodes.OverloadedFuncDef) else func
        first = first.func if isinstance(first, nodes.Decorator) else first
        still = getattr(first, 'is_static', False)
        alone = still or getattr(first, 'is_class', False)
        return functions(f'{on}.' if alone else on, said, own, node, not still, of=of)
    if isinstance(node, nodes.Var):
        kind = types.get_proper_type(expand(node.type, of))
        if isinstance(kind, (types.CallableType, types.Overloaded)):
            # A second name for a function of the class.
            return functions(on, said, own, node, kind.items[0].arg_names[:1] == ['self'])
        say('shape', on, said, own)
        if kind is None:
            say('guessed')
        say('gives', *kinds(kind, False, own))
    return None


def is_stub(info):
    return info.module_name in files and files[info.module_name].is_stub


def offer(name, theirs, node):
    """One thing that the module has: a function, a class, a value or a type."""
    global only_stub
    if isinstance(node, nodes.TypeAlias):
        kinds(node.target, False, theirs)
        target = types.get_proper_type(node.target)
        if not isinstance(target, types.Instance) or not (theirs in names.values() or target.type.name == theirs):
            return False
        node = target.type
    if isinstance(node, nodes.TypeInfo):
        it = types.fill_typevars_with_any(node) if hasattr(types, 'fill_typevars_with_any') else types.Instance(node, [types.AnyType(types.TypeOfAny.special_form)] * len(node.defn.type_vars))
        it = node.typeddict_type or (node.tuple_type.copy_modified(fallback=it) if node.tuple_type else it)
        own = name_of(node.fullname + ('|' + ','.join(it.items) if isinstance(it, types.TypedDictType) else ''), theirs)
        if own not in reached:
            reached.add(own)
            waiting.append((own, it))
        if record_of(it) is not None or node.is_enum or node.is_protocol:
            return True
        only_stub = is_stub(node)
        for maker in ('__init__', '__new__'):
            one = node.get(maker)
            if one and one.node.info.fullname != 'builtins.object':
                functions('', own, theirs, one.node, True, gives=own, of=map_instance_to_supertype(it, one.node.info))
                return True
        say('shape', '', own, theirs)
        say('gives', own)
        return True
    only_stub = files[chosen].is_stub
    if isinstance(node, (nodes.FuncDef, nodes.OverloadedFuncDef, nodes.Decorator)):
        return functions('', snake(theirs), theirs, node, False)
    if isinstance(node, nodes.Var):
        if functions('', snake(theirs), theirs, node, False):
            return True
        say('shape', '', snake(theirs), theirs)
        if node.type is None:
            say('guessed')
        say('gives', *kinds(node.type, False, theirs))
        return True
    return False


chosen, files = choose()
if chosen not in files:
    say('none')
    done()
if is_said != '1' and chosen != asked_module:
    say('module', chosen)
if community and any(community in files[name].path for name in files if name.split('.')[0] == chosen.split('.')[0]):
    say('by', f'types-{plain(package)}')
offered = names_of(files, chosen)
for name in wanted or offered:
    found = has(files, chosen, name)
    if (not found or not offer(name, found[0], found[1].node)) and wanted:
        say('lacks', name, *(other if other[0].isupper() else snake(other) for other in offered))
at = 0
while at < len(waiting) and at < 300:
    describe(*waiting[at])
    at += 1
done()
