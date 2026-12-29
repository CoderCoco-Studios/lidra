// Runs JavaScript libraries that are compiled into a `.wasm` file. This follows
// `../library/shared.mjs`, `bytes.js` and the libraries' `load`. `compiled.c` has the C beside it.
// docs/intent/webjs/webjs-design.md

const born = 1;

// ---- Functions of the program ----

/** The functions of the program that no library has any more. */
const gone = [];
const lent = new FinalizationRegistry((number) => gone.push(number));

function lend(number, given) {
  let back;
  Porffor.c`{ struct lidra_js_value got = lidra_js_lend(porf_jv_val(${number}), porf_jv_val(${given}), porf_jv_type(${given})); ${back} = porf_box(got.value, got.type); }`;
  return back;
}

/** A function that has the program run one of its own at once. */
function calling([number, takes]) {
  const it = (...args) => {
    const { value, lost, said } = read(lend(number, [...takes].map((take, at) => written(take === 'h' ? hold(args[at]) : args[at])).join('\t')));
    if (lost) throw Object.assign(new LidraError(said), { lost });
    return value;
  };
  lent.register(it, number);
  return Object.defineProperty(it, 'length', { value: takes.length });
}

// ---- What is not there ----

// @spec WEBJS-004, WEBJS-040
/** What an error says is missing here, if that is why. */
function lacks(error) {
  const said = String(error?.message ?? error);
  const module = /^Dynamic require of "(?:node:)?(.+)" is not supported$/.exec(said)?.[1];
  if (module) return `Node's ${module}`;
  return error instanceof ReferenceError ? /^([\w$]+) is not defined$/.exec(said)?.[1] : undefined;
}

// ---- Libraries ----

const modules = new Map();
const failures = new Map();

/** Why a library does not start, in a few words that follow its name. */
function why(error) {
  const what = lacks(error);
  return what ? `needs ${what}` : `cannot start in a .wasm file: ${String(error?.message ?? error).split('\n')[0] || 'it throws an error'}`;
}

/** Starts every library, and says of each what stops it, if anything. */
async function start() {
  const said = [];
  for (const library of Object.keys(load)) {
    try {
      modules.set(library, await load[library]());
    } catch (error) {
      failures.set(library, error);
    }
    said.push(`${library}\t${failures.has(library) ? why(failures.get(library)) : ''}\n`);
  }
  say(WELL, said.join(''));
}

// ---- Calls ----

// How a call went, as `far_ask` in `../runtime/compiled.c` reads it.
const [WELL, NOWHERE, BADLY, OWN] = [0, 2, 3, 4];

function say(how, line) {
  Porffor.c`lidra_js_said(porf_jv_val(${how}), porf_jv_val(${line}), porf_jv_type(${line}));`;
}

function badly(error, library) {
  const made = fault(error, library);
  const what = lacks(error);
  if (what) made.said = `${library} needs ${what}, which a .wasm file does not have`;
  say(error instanceof LidraError && error.lost ? OWN + error.lost : BADLY, JSON.stringify(made));
}

function well(how, answer, library) {
  let line;
  try {
    line = written(how === 'call' || how === 'read' ? answer : hold(answer, how === 'any'));
  } catch (error) {
    return badly(error, library);
  }
  say(WELL, line);
}

// @spec WEBJS-010, WEBJS-013
/** Does what a line of the program's asks for. It is over once something is said. */
function lidraTake(line) {
  let library = '';
  try {
    const { inside, lib, name, how, exact, on, args } = read(line);
    library = lib;
    if (how === 'read') return well(how, on, lib);
    if (!Object.hasOwn(load, lib)) return say(NOWHERE, '');
    if (failures.has(lib)) throw failures.get(lib);
    const answer = doing({ lib, name, how, exact, on, args }, on === null ? modules.get(lib) : null);
    if (typeof answer?.then !== 'function') return well(how, answer, lib);
    if (inside) throw later(name);
    Promise.resolve(answer).then((it) => well(how, it, lib), (error) => badly(error, lib));
  } catch (error) {
    badly(error, library);
  }
}

function lidraDrop(number, free) {
  letGo({ drop: number, free });
}

/** The number of a function that no library has any more, or 0. */
function lidraGone() {
  const number = gone.pop() ?? 0;
  Porffor.c`lidra_js_number = porf_jv_val(${number});`;
}

/** Goes on with what waits for a time. Gives nothing to do as less than 0. */
function lidraTurn() {
  const wait = lidraTimers.turn();
  Porffor.c`lidra_js_number = porf_jv_val(${wait});`;
}

// They are called from C alone, which Porffor cannot see.
globalThis.lidraKeep = [lidraTake, lidraDrop, lidraGone, lidraTurn];
start();
