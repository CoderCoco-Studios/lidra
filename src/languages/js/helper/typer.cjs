// Reads the TypeScript types of a library and says what it offers in Lidra's words,
// one thing to a line, with tabs between its parts:
//   none                                       the library has no types
//   lacks   name                               it has nothing of this name
//   held    Name                               a type that stays in the library
//   record  Name  /  field  name  kind...      a type of plain values
//   shape   Type  name  theirs                 a function, on a held type or on nothing
//   input   name  theirs  how  kind...         how: needed, open, each or option
//   gives   kind                               what comes back, if anything does
//   generics name...                           types that each call says anew
// Where several kinds are named, any of them will do.
// @spec JS-001, JS-002
const [, , typescript, from, library, wanted, called, taken, words, guess] = process.argv;
const ts = require(typescript);
const fs = require('fs');
const path = require('path');
const F = ts.TypeFlags;

/** What the browser itself has under this name, where that is asked for. */
// @spec WEBJS-031
const browsers = library.startsWith('browser:') ? library.slice('browser:'.length) : '';
// TypeScript names every file with `/`, on Windows too.
const probe = path.join(from, 'lidra-probe.mts').split(path.sep).join('/');
let program, checker, at, module_;

/** Reads the library, or its plain JavaScript with `over` in place of some files. */
function read(js, over = new Map()) {
  const options = { module: 199, moduleResolution: 99, target: 99, strict: true, esModuleInterop: true, types: ['node'], typeRoots: [path.resolve(typescript, '../@types')], skipLibCheck: true, noEmit: true };
  if (browsers) options.types = [];
  if (js) Object.assign(options, { allowJs: true, checkJs: true, maxNodeModuleJsDepth: 3 });
  over.set(probe, browsers ? `export declare const lib: typeof ${/^[\w$.]+$/.test(browsers) ? browsers : 'undefined'};` : `import * as lib from ${JSON.stringify(library)}; export { lib };`);
  const host = ts.createCompilerHost(options);
  const [source, exists] = [host.getSourceFile, host.fileExists];
  host.getSourceFile = (file, ...more) => (over.has(file) ? ts.createSourceFile(file, over.get(file), 99, true) : source(file, ...more));
  host.fileExists = (file) => over.has(file) || exists(file);
  program = ts.createProgram([probe], options, host);
  checker = program.getTypeChecker();
  at = program.getSourceFile(probe);
  module_ = browsers ? checker.getSymbolAtLocation(at.statements[0].declarationList.declarations[0].name) : checker.getSymbolAtLocation(at.statements[0].moduleSpecifier);
  return options;
}
const typed = () => browsers || module_ && module_.declarations?.some((it) => /\.d\.[cm]?ts$/.test(it.getSourceFile().fileName));

/** The library's own files with the types that TypeScript works out from how each input is used. */
// @spec TYPING-004
function inferred(options) {
  // A file beside the program is with others of its own, above the packages.
  const beside = /^\.\.?\//.test(library);
  const own = `/node_modules/${library.split('/').slice(0, library[0] === '@' ? 2 : 1).join('/')}/`;
  const isOwn = (file) => (beside ? !file.includes('/node_modules/') : file.includes(own));
  // TypeScript mends nothing inside node_modules, so the files go by another name.
  const [real, other] = [(file) => file.replace('/LIDRA/', '/node_modules/'), (file) => file.replace('/node_modules/', '/LIDRA/')];
  const files = program.getSourceFiles().map((it) => it.fileName).filter((it) => /\.[cm]?js$/.test(it) && isOwn(it)).slice(0, 60).map(other);
  const sys = ts.sys;
  const text = (file) => sys.readFile(real(file));
  const service = ts.createLanguageService({
    getScriptFileNames: () => files,
    getScriptVersion: () => '1',
    getScriptSnapshot: (file) => (text(file) === undefined ? undefined : ts.ScriptSnapshot.fromString(text(file))),
    getCurrentDirectory: () => from,
    getCompilationSettings: () => ({ ...options, noImplicitAny: true }),
    getDefaultLibFileName: (it) => ts.getDefaultLibFilePath(it),
    fileExists: (file) => sys.fileExists(real(file)),
    readFile: text,
    directoryExists: (folder) => sys.directoryExists(real(folder)),
  });
  const over = new Map();
  for (const file of files) {
    let changes = [];
    try {
      changes = service.getCombinedCodeFix({ type: 'file', fileName: file }, 'inferFromUsage', {}, {}).changes;
    } catch {
      // It stays as it is.
    }
    for (const change of changes) {
      let made = text(change.fileName);
      for (const { span, newText } of [...change.textChanges].sort((a, b) => b.span.start - a.span.start)) made = made.slice(0, span.start) + newText + made.slice(span.start + span.length);
      over.set(real(change.fileName), made);
    }
  }
  return over;
}

/** What the library has once it is loaded, by itself in a Node that may only read files:
    each function's name and how many inputs it takes. */
// @spec TYPING-003
function loaded() {
  const code = `const all = await import(${JSON.stringify(library)});
    const itself = all.default;
    const found = new Map();
    for (const from of [all, itself]) if (from) for (const name of Object.getOwnPropertyNames(from)) if (typeof from[name] === 'function' && !(name in Function.prototype) && name !== 'default') found.set(name, from[name].length);
    if (typeof itself === 'function') found.set('', itself.length);
    process.stdout.write('\\n' + JSON.stringify([...found]) + '\\n');
    process.exit();`;
  try {
    const said = require('child_process').execFileSync(process.execPath, ['--permission', '--allow-fs-read=*', '--no-warnings', '--input-type=module', '-e', code], { cwd: from, encoding: 'utf8', timeout: 10000, stdio: ['ignore', 'pipe', 'ignore'] });
    return new Map(JSON.parse(said.trimEnd().split('\n').at(-1)));
  } catch {
    return new Map();
  }
}

read(false);
const guessing = !typed() && guess === 'guess';
if (guessing) read(true, inferred(read(true)));

const lines = [];
const say = (...parts) => lines.push(parts.join('\t'));
const reserved = new Set(words.split(','));
const plain = (name) => name.replaceAll('_', '').toLowerCase();
const snake = (name) => name.replace(/([a-z0-9])([A-Z])/g, '$1_$2').replace(/([A-Z])([A-Z][a-z])/g, '$1_$2').replace(/[^A-Za-z0-9_]/g, '_').toLowerCase().replace(/^.*$/, (it) => (reserved.has(it) || /^[0-9_]/.test(it) ? `js_${it.replace(/^_+/, '')}` : it));
const pascal = (name) => name.replace(/(^|[^A-Za-z0-9]+)([A-Za-z0-9])/g, (_, _2, first) => first.toUpperCase()).replace(/^[0-9]+/, '');
const isName = (name) => /^[A-Za-z][A-Za-z0-9_]*$/.test(name);
const symbolType = (symbol) => checker.getTypeOfSymbolAtLocation(symbol, at);

// ---- Kinds ----

const names = new Map(); // What each type is called in Lidra.
const used = new Set(taken.split(','));
const taken_ = new Set(used);
const waiting = []; // Types that were named and not described yet.
const reached = new Set();

function nameOf(type, hint) {
  const known = names.get(type.target ?? type);
  if (known) return known;
  const own = (type.aliasSymbol ?? type.symbol)?.name ?? '';
  const ownFile = (type.aliasSymbol ?? type.symbol)?.declarations?.[0]?.getSourceFile();
  const good = isName(own) && !own.startsWith('__') && (browsers || !(ownFile && program.isSourceFileDefaultLibrary(ownFile)));
  const base = pascal(good ? own : hint) || 'Value';
  let name = base;
  for (let number = 2; used.has(name); number++) name = taken_.has(base) ? `Js${base}${number === 2 ? '' : number - 1}` : `${base}${number}`;
  used.add(name);
  names.set(type.target ?? type, name);
  return name;
}

function reach(type, name) {
  if (!reached.has(name)) waiting.push([type, name]);
  reached.add(name);
  return name;
}

const isNothing = (type) => type.flags & (F.Undefined | F.Null | F.Void);
const members = (type) => checker.getPropertiesOfType(type).filter((it) => !it.name.startsWith('__@') && !it.name.startsWith('#') && !(ts.getCombinedModifierFlags(it.valueDeclaration ?? it.declarations?.[0] ?? {}) & (ts.ModifierFlags.Private | ts.ModifierFlags.Protected)));
const without = (type) => checker.getNonNullableType(type);

/** Whether an object is only its values, so that it can be copied. */
function isPlain(type) {
  if (type.symbol && type.symbol.flags & ts.SymbolFlags.Class) return false;
  if (type.getCallSignatures().length || type.getConstructSignatures().length) return false;
  return members(type).every((it) => !without(symbolType(it)).getCallSignatures().length);
}

// Something that each call says anew, inside a function's inputs, or something unknown.
let inShape = false;
let inGiven = false;
const open = (deep, into) => (into || inGiven || !deep ? ['Any'] : ['Json']);
const generics = new Map();
/** What a type parameter of the function that is described now is called. */
function genericOf(type) {
  if (generics.has(type)) return generics.get(type);
  const base = pascal(type.symbol?.name ?? 'T') || 'T';
  let name = used.has(base) ? 'T' : base;
  for (let number = 2; used.has(name) || [...generics.values()].includes(name); number++) name = `T${number}`;
  generics.set(type, name);
  return name;
}
const each = (kinds, make) => kinds.map(make);

/** The kinds of value that fit a type: those a program may give, or the one that comes back. */
function kinds(type, into, hint, deep = 0) {
  if (deep > 5) return open(true, into);
  if (type.flags & F.TypeParameter) {
    const limit = checker.getDefaultFromTypeParameter(type) ?? checker.getBaseConstraintOfType(type);
    if (limit && limit !== type && !(limit.flags & (F.Unknown | F.Any | F.NonPrimitive))) return kinds(limit, into, hint, deep);
    return inShape ? [genericOf(type)] : open(deep, into);
  }
  if (type.flags & F.Substitution) return kinds(type.baseType, into, hint, deep);
  if (type.flags & (F.Conditional | F.IndexedAccess)) {
    const limit = checker.getBaseConstraintOfType(type);
    return limit && limit !== type ? kinds(limit, into, hint, deep + 1) : open(deep, into);
  }
  if (type.flags & (F.Any | F.Unknown)) return open(deep, into);
  if (type.isUnion()) return ofUnion(type, into, hint, deep);
  if (type.flags & F.StringLike) return ['Text'];
  if (type.flags & F.NumberLike) return into && !deep ? ['Int', 'Float'] : ['Float'];
  if (type.flags & F.BooleanLike) return ['Bool'];
  if (type.flags & F.BigIntLike) return ['Int'];
  if (isNothing(type) || type.flags & (F.Never | F.ESSymbolLike)) return [];
  if (checker.isArrayType(type) || checker.isTupleType(type)) {
    const inside = checker.getTypeArguments(type);
    const same = inside.length ? new Set(inside.map((it) => kinds(it, into, hint, deep + 1).join())) : new Set();
    return same.size === 1 ? each(kinds(inside[0], into, hint, deep + 1), (it) => `List<${it}>`) : ['List<Json>'];
  }
  const own = type.symbol?.name;
  const inside = () => checker.getTypeArguments(type);
  const isLibrarys = type.symbol?.declarations?.some((it) => program.isSourceFileDefaultLibrary(it.getSourceFile()) || it.getSourceFile().fileName.includes('/@types/node/'));
  if (isLibrarys) {
    if (own === 'Promise' || own === 'PromiseLike') return kinds(inside()[0], into, hint, deep);
    if (['Uint8Array', 'Buffer', 'ArrayBuffer', 'ArrayBufferView', 'NodeJS.ArrayBufferView'].includes(own)) return ['Bytes'];
    if (own === 'Date') return ['Time'];
    if (own === 'String' || own === 'Number' || own === 'Boolean') return [{ String: 'Text', Number: 'Float', Boolean: 'Bool' }[own]];
    if (own === 'Set' || own === 'ReadonlySet') return into ? [] : each(kinds(inside()[0], into, hint, deep + 1), (it) => `List<${it}>`);
    if (own === 'Map' || own === 'ReadonlyMap') return into || !(inside()[0].flags & F.StringLike) ? [] : each(kinds(inside()[1], into, hint, deep + 1), (it) => `Map<Text, ${it}>`);
    if (own === 'Object' || own === 'Function') return open(deep, into);
    // The program has no way to make one.
    if (into && !browsers && !type.getCallSignatures().length && !isPlain(type)) return [];
  }
  const calls = type.getCallSignatures();
  if (calls.length) return into ? ofFunction(calls[0], hint) : [reach(type, nameOf(type, hint))];
  const inner = checker.getIndexTypeOfType(type, ts.IndexKind.String);
  if (inner && !members(type).length) return each(kinds(inner, into, hint, deep + 1), (it) => `Map<Text, ${it}>`);
  if (!members(type).length) return open(deep, into);
  const item = checker.getIndexTypeOfType(type, ts.IndexKind.Number);
  if (item && members(type).every((it) => it.name === 'length')) return each(kinds(item, into, hint, deep + 1), (it) => `List<${it}>`);
  // What an object holds is too much to guess.
  if (guessing && (isPlain(type) || (into && own === '__type'))) return open(deep, into);
  const more = into && browsers ? [...names].filter(([other]) => other !== type && checker.isTypeAssignableTo(other, type)).map(([, name]) => name) : [];
  return elementFirst([reach(type, nameOf(type, hint)), ...more]);
}

/** An element is what a program most often has where the page takes a node or a text. */
const elementFirst = (kinds) => (browsers && kinds.includes('HTMLElement') ? ['HTMLElement', ...kinds.filter((it) => it !== 'HTMLElement')] : kinds);

/** What all of these are, such as an event of any kind, if they are the browser's objects. */
function shared(types) {
  const above = types[0]?.flags & F.Object ? [types[0]] : [];
  for (let at = 0; at < above.length; at++) if (above[at].isClassOrInterface()) above.push(...checker.getBaseTypes(above[at]));
  return above.find((it) => !isPlain(it) && !it.getCallSignatures().length && types.every((other) => checker.isTypeAssignableTo(other, it)));
}

function ofUnion(type, into, hint, deep) {
  const real = type.types.filter((it) => !isNothing(it));
  const all = browsers && !into && real.length > 1 && shared(real);
  if (all) return kinds(all, into, hint, deep).map((it) => (real.length < type.types.length ? `Option<${it}>` : it));
  const empty = real.length < type.types.length;
  let found;
  if (real.every((it) => it.isStringLiteral())) {
    const texts = real.map((it) => JSON.stringify(it.value));
    found = into && !deep && texts.length < 13 ? [texts.join(' or ')] : ['Text'];
  } else {
    found = elementFirst([...new Set(real.flatMap((it) => kinds(it, into, hint, deep)))]);
    // A whole number that may be a big one.
    if (!into && found.length === 2 && found.includes('Int') && found.includes('Float')) found = ['Int'];
    // One kind has to come back.
    if (!into && found.length > 1) found = open(deep, into);
  }
  if (!empty || !found.length || found[0] === 'Any') return found;
  const maybe = found.map((it) => `Option<${it.startsWith('"') ? 'Text' : it}>`);
  return into && !deep ? [...found, ...maybe] : maybe;
}

function ofFunction(signature, hint) {
  const outer = inGiven;
  inGiven = true;
  const names = signature.parameters.map((it) => it.name);
  const given = signature.parameters.map((it) => kinds(symbolType(it), false, it.name, 1)[0]);
  inGiven = outer;
  const last = signature.parameters.at(-1)?.valueDeclaration;
  if (last && ts.isParameter(last) && last.dotDotDotToken) {
    // As many as the program's function takes.
    const inside = (given.pop() ?? 'Any').replace(/^List<(.*)>$/, '$1');
    const name = names.pop();
    for (let number = 1; number < 5; number++) given.push(inside === 'Json' ? 'Any' : inside), names.push(`${name}_${number}`);
  }
  // More than one has a name each.
  const listed = (count) => given.slice(0, count).map((kind, at) => (count > 1 ? `${snake(names[at]) || `value_${at + 1}`}: ${kind}` : kind)).join(', ');
  // The page waits for no answer.
  const back = browsers ? [] : kinds(signature.getReturnType(), true, hint, 1);
  const gives = back.length ? back.map((it) => ` -> ${it}`) : [''];
  if (back[0] === 'Any') gives.push('');
  const made = [];
  // A function may leave out the last of what it is given.
  for (let count = given.length; count >= 0; count--) {
    if (given.slice(0, count).every(Boolean)) made.push(...gives.map((it) => `fn(${listed(count)})${it}`));
  }
  return made;
}

// ---- Shapes ----

/** The object in a type whose members are options, if that is what it is. */
function optionsIn(parameter) {
  const type = symbolType(parameter);
  const all = type.isUnion() ? type.types : [type];
  const objects = all.filter((it) => it.flags & F.Object && !checker.isArrayType(it) && !(it.symbol?.flags & ts.SymbolFlags.Class) && !it.getCallSignatures().length && it.symbol?.name !== 'Object' && members(it).length && !checker.getIndexTypeOfType(it, ts.IndexKind.Number));
  const said = /^(opts?|options?|config|configuration|settings)$/i.test(parameter.name);
  return objects.length === 1 && (said || members(objects[0]).every((it) => it.flags & ts.SymbolFlags.Optional)) ? objects[0] : undefined;
}

function shape(on, name, theirs, signature, gives) {
  generics.clear();
  inShape = true;
  say('shape', on, name, theirs);
  const last = signature.parameters.at(-1);
  signature.parameters.forEach((parameter, place) => {
    const declared = parameter.valueDeclaration;
    const options = parameter === last && optionsIn(parameter);
    if (options) {
      for (const it of members(options)) {
        const twice = signature.parameters.some((other) => snake(other.name) === snake(it.name));
        const fits = isName(it.name) && !twice ? kinds(without(symbolType(it)), true, it.name) : [];
        if (fits.length) say('input', snake(it.name), it.name, 'option', ...fits);
      }
      return;
    }
    const repeats = declared && ts.isParameter(declared) && declared.dotDotDotToken;
    const optional = declared && ts.isParameter(declared) && checker.isOptionalParameter(declared);
    const type = optional ? without(symbolType(parameter)) : symbolType(parameter);
    say('input', snake(parameter.name) || 'value', parameter.name, repeats ? 'each' : optional || (guessing && place > 0) ? 'open' : 'needed', ...kinds(type, true, parameter.name));
  });
  const back = gives ? [gives] : kinds(signature.getReturnType(), false, `${name}_result`);
  say('gives', ...back);
  if (generics.size) say('generics', ...generics.values());
  inShape = false;
}

const kept = new Set();
function describe([type, name]) {
  if (isPlain(type)) {
    say('record', name);
    for (const it of members(type)) {
      if (!isName(it.name) || snake(it.name).startsWith('js_')) continue;
      const found = kinds(symbolType(it), false, it.name, 1)[0];
      if (found) say('field', snake(it.name), it.flags & ts.SymbolFlags.Optional && !found.startsWith('Option<') ? `Option<${found}>` : found);
    }
    return;
  }
  say('held', name);
  kept.add(name);
  const asked = called && new Set(called.split(',').map(plain));
  for (const it of members(type)) {
    if (!isName(it.name) || (asked && !asked.has(plain(it.name)) && !asked.has(plain(snake(it.name))))) continue;
    const of = without(symbolType(it));
    const calls = of.getCallSignatures();
    for (const call of calls) shape(name, snake(it.name), it.name, call);
    if (!calls.length) {
      say('shape', name, snake(it.name), it.name);
      say('gives', ...kinds(symbolType(it), false, it.name));
    }
  }
}

/** One thing that the library exports: a function, a class, a value or a type. */
function offer(symbol, name) {
  const real = symbol.flags & ts.SymbolFlags.Alias ? checker.getAliasedSymbol(symbol) : symbol;
  let said = false;
  if (real.flags & ts.SymbolFlags.Value) {
    const type = symbolType(real);
    const makes = type.getConstructSignatures();
    if (makes.length) {
      const made = makes[0].getReturnType();
      const own = pascal(name);
      if (!names.has(made.target ?? made) && made.flags & F.Object) {
        names.set(made.target ?? made, own);
        used.add(own);
      }
      if (names.has(made.target ?? made)) reach(made, names.get(made.target ?? made));
      const called_ = names.get(made.target ?? made);
      for (const make of makes) shape('', called_, theirsFor(name), make, called_);
      return true;
    }
    const calls = type.getCallSignatures();
    for (const call of calls) shape('', snake(name), theirsFor(name), call);
    said = calls.length > 0;
    if (browsers && !said) {
      say('shape', '', snake(name), name);
      say('gives', ...kinds(type, false, name));
      return true;
    }
  }
  if (!said && real.flags & (ts.SymbolFlags.Interface | ts.SymbolFlags.TypeAlias | ts.SymbolFlags.Class)) {
    const found = kinds(checker.getDeclaredTypeOfSymbol(real), false, name);
    said = found[0] === name;
  }
  return said;
}

const baseName = library.split('/').pop().replace(/[^a-zA-Z0-9]+(.)?/g, (_, next) => (next ?? '').toUpperCase());

/** What the library is itself, where only its types give that a name. */
// @spec TYPING-001
const itsOwn = new Set();
const theirsFor = (name) => (itsOwn.has(name) ? 'default' : name);

function exported() {
  const found = new Map();
  if (browsers) {
    for (const it of module_ ? checker.getPropertiesOfType(symbolType(module_)) : []) if (isName(it.name)) found.set(it.name, it);
    return found;
  }
  const add = (name, symbol) => isName(name) && !found.has(name) && found.set(name, symbol);
  const itself = (symbol) => {
    const real = symbol.flags & ts.SymbolFlags.Alias ? checker.getAliasedSymbol(symbol) : symbol;
    const type = symbolType(real);
    const good = isName(real.name) && !['default', 'export='].includes(real.name) && !real.name.startsWith('__');
    if (type.getCallSignatures().length || type.getConstructSignatures().length) {
      const name = good ? real.name : baseName;
      add(name, symbol);
      if (plain(name) !== plain(baseName)) itsOwn.add(name);
    }
    for (const it of checker.getPropertiesOfType(type)) if (!(it.name in Function.prototype) && it.name !== 'default') add(it.name, it);
  };
  for (const name of ['default', 'export=']) {
    const it = module_.exports?.get(name);
    if (it) itself(it);
  }
  for (const it of checker.getExportsOfModule(module_)) if (it.name !== 'default') add(it.name, it);
  return found;
}

if (!typed() && !guessing) {
  say('none');
} else {
  const all = module_ ? exported() : new Map();
  for (const [name, symbol] of all) {
    const real = symbol.flags & ts.SymbolFlags.Alias ? checker.getAliasedSymbol(symbol) : symbol;
    if (!(real.flags & (ts.SymbolFlags.Interface | ts.SymbolFlags.Class | ts.SymbolFlags.TypeAlias)) || !/^[A-Z]/.test(name) || used.has(name)) continue;
    const type = checker.getDeclaredTypeOfSymbol(real);
    if (names.has(type.target ?? type) || !(type.flags & F.Object)) continue;
    names.set(type.target ?? type, name);
    used.add(name);
  }
  const has = guessing ? loaded() : new Map();
  if (has.has('')) has.set(baseName, has.get('')), has.delete('');
  if (guessing) say('guess');
  // What was loaded is all that there is.
  const known = new Set(has.size ? has.keys() : all.keys());
  const asked = wanted ? wanted.split(',') : [...known];
  for (const name of asked) {
    // Lidra writes `at_end` for `atEnd`, and the library may be written that way too.
    const theirs = known.has(name) ? name : [...known].find((it) => plain(it) === plain(name) || snake(it) === name);
    if (theirs && all.has(theirs) && offer(all.get(theirs), theirs)) continue;
    if (theirs && has.has(theirs)) {
      say('shape', '', snake(theirs), theirs);
      for (let number = 1; number <= has.get(theirs); number++) say('input', `value_${number}`, `value_${number}`, number > 1 ? 'open' : 'needed', 'Any');
      say('gives', 'Any');
    } else if (wanted) say('lacks', name, ...[...known].map((it) => (it[0] === it[0].toUpperCase() ? it : snake(it))));
  }
  for (let count = 0; waiting.length && count < 300; count++) describe(waiting.shift());
}
fs.writeSync(1, lines.join('\n') + '\n');
