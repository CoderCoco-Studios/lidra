// What stands between JavaScript's values and the bytes that a Lidra library works with.
// The design is in docs/intent/called/called-design.md of Lidra.

/** A fault in the library. The program that called it can go on. */
export class LidraBug extends Error {}
Object.defineProperty(LidraBug.prototype, "name", { value: "LidraBug", configurable: true, writable: true });

/** What every error that the library lists has in common. */
export class LidraError extends Error {}

/** Makes the class of one error. `words` gives its message from its values, and `fields`
 *  has the name and the kind of each. */
export function error(called, words, fields) {
  const Kind = class extends LidraError {
    static fields = fields;
    constructor(values = {}, message = words(values)) {
      super(message);
      for (const [name] of fields) if (values[name] !== undefined) this[name] = values[name];
    }
  };
  Object.defineProperty(Kind, "name", { value: called });
  Object.defineProperty(Kind.prototype, "name", { value: called, configurable: true, writable: true });
  return Kind;
}

// ---- Bytes ----

const encoder = new TextEncoder();
const decoder = new TextDecoder("utf-8", { ignoreBOM: true });
const half = /[\uD800-\uDBFF](?![\uDC00-\uDFFF])|(?<![\uD800-\uDBFF])[\uDC00-\uDFFF]/;

class Out {
  bytes = new Uint8Array(256);
  view = new DataView(this.bytes.buffer);
  size = 0;
  path = [];
  /** What the library can ask, in the order of the inputs. */
  asks = [];

  room(more) {
    const at = this.size;
    if (at + more > this.bytes.length) {
      const larger = new Uint8Array((at + more) * 2);
      larger.set(this.bytes);
      this.bytes = larger;
      this.view = new DataView(larger.buffer);
    }
    this.size = at + more;
    return at;
  }
  byte(it) {
    const at = this.room(1);
    this.bytes[at] = it;
  }
  count(it) {
    const at = this.room(4);
    this.view.setUint32(at, it, true);
  }
  whole(it) {
    const at = this.room(8);
    this.view.setBigInt64(at, BigInt.asIntN(64, it), true);
  }
  float(it) {
    const at = this.room(8);
    this.view.setFloat64(at, it, true);
  }
  text(it) {
    if (half.test(it)) this.unfit("whole text, without half a character", it);
    const at = this.room(4 + it.length * 3);
    const { written } = encoder.encodeInto(it, this.bytes.subarray(at + 4));
    this.view.setUint32(at, written, true);
    this.size = at + 4 + written;
  }
  raw(it) {
    this.count(it.length);
    const at = this.room(it.length);
    this.bytes.set(it, at);
  }
  /** @spec CALLED-032 */
  unfit(wanted, it, How = TypeError) {
    throw new How(`${this.path.join("").replace(/^\./, "")} has to be ${wanted}, and is ${show(it)}`);
  }
  get all() {
    return this.bytes.subarray(0, this.size);
  }
}

function show(it) {
  if (it === undefined) return "missing";
  if (typeof it === "string") return JSON.stringify(it.length > 40 ? `${it.slice(0, 40)}...` : it);
  if (typeof it === "bigint") return `the bigint ${it}n`;
  if (typeof it === "function") return "a function";
  if (typeof it !== "object" || it === null) return String(it);
  const kind = it.constructor?.name;
  return kind && kind !== "Object" ? `of the kind ${kind}` : "an object";
}

class In {
  at = 0;
  constructor(bytes) {
    this.bytes = bytes;
    this.view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  }
  byte() {
    return this.bytes[this.at++];
  }
  count() {
    return this.view.getUint32((this.at += 4) - 4, true);
  }
  whole() {
    return this.view.getBigInt64((this.at += 8) - 8, true);
  }
  float() {
    return this.view.getFloat64((this.at += 8) - 8, true);
  }
  raw() {
    const size = this.count();
    return this.bytes.subarray(this.at, (this.at += size));
  }
  text() {
    return decoder.decode(this.raw());
  }
}

// ---- Kinds of values ----
// Each has `put`, which writes a value, and `take`, which reads one.

const outside = (what, it) => new RangeError(`${what} ${it} does not fit in a JavaScript number`);

export const bool = {
  put(out, it) {
    if (typeof it !== "boolean") out.unfit("true or false", it);
    out.byte(it ? 1 : 0);
  },
  take: (from) => from.byte() === 1,
};

/** A whole number from `least` to `most`.
 *  @spec CALLED-033 */
export const whole = (named, least, most) => ({
  put(out, it) {
    if (typeof it !== "number" || (!Number.isInteger(it) && Number.isFinite(it)) || it !== it) out.unfit("a whole number", it);
    if (!(it >= least && it <= most)) out.unfit(`${named} from ${least} to ${most}`, it, RangeError);
    out.whole(BigInt(it));
  },
  take(from) {
    const it = from.whole();
    if (it < BigInt(least) || it > BigInt(most)) throw outside("the Int", it);
    return Number(it);
  },
});
export const int = whole("an Int that a number can hold,", Number.MIN_SAFE_INTEGER, Number.MAX_SAFE_INTEGER);

export const uint64 = {
  put(out, it) {
    if (typeof it !== "bigint") out.unfit("a bigint, such as 5n", it);
    if (it !== BigInt.asUintN(64, it)) out.unfit("a UInt64, from 0n to 18446744073709551615n", it, RangeError);
    out.whole(it);
  },
  take: (from) => BigInt.asUintN(64, from.whole()),
};

export const float = {
  put(out, it) {
    if (typeof it !== "number") out.unfit("a number", it);
    out.float(it);
  },
  take: (from) => from.float(),
};
export const float32 = {
  put(out, it) {
    if (typeof it !== "number") out.unfit("a number", it);
    if (!Object.is(Math.fround(it), it)) out.unfit(`a number that a Float32 holds exactly, such as Math.fround(${it})`, it, RangeError);
    out.float(it);
  },
  take: (from) => from.float(),
};

export const text = {
  put(out, it) {
    if (typeof it !== "string") out.unfit("text", it);
    out.text(it);
  },
  take: (from) => from.text(),
};
/** What Lidra has a type for and JavaScript gets as text, such as a `Decimal`. */
export const said = (what) => ({
  put(out, it) {
    if (typeof it !== "string") out.unfit(`text with ${what}`, it);
    out.text(it);
  },
  take: (from) => from.text(),
});

export const bytes = {
  put(out, it) {
    if (!(it instanceof Uint8Array)) out.unfit("a Uint8Array", it);
    out.raw(it);
  },
  take: (from) => from.raw().slice(),
};

export const option = (kind) => ({
  isOption: true,
  put(out, it) {
    const has = it !== undefined && it !== null;
    out.byte(has ? 1 : 0);
    if (has) kind.put(out, it);
  },
  take: (from) => (from.byte() ? kind.take(from) : null),
});

export const list = (kind) => ({
  put(out, it) {
    if (!Array.isArray(it)) out.unfit("an array", it);
    out.count(it.length);
    for (let i = 0; i < it.length; i++) {
      out.path.push(`[${i}]`);
      kind.put(out, it[i]);
      out.path.pop();
    }
  },
  take(from) {
    const count = from.count();
    const made = [];
    for (let i = 0; i < count; i++) made.push(kind.take(from));
    return made;
  },
});

export const set = (kind) => ({
  put(out, it) {
    if (!(it instanceof Set)) out.unfit("a Set", it);
    out.count(it.size);
    out.path.push("'s value");
    for (const one of it) kind.put(out, one);
    out.path.pop();
  },
  take(from) {
    const count = from.count();
    const made = new Set();
    for (let i = 0; i < count; i++) made.add(kind.take(from));
    return made;
  },
});

export const map = (key, value) => ({
  put(out, it) {
    if (!(it instanceof Map)) out.unfit("a Map", it);
    out.count(it.size);
    for (const [one, its] of it) {
      out.path.push("'s key");
      key.put(out, one);
      out.path.pop();
      out.path.push(`.get(${typeof one === "object" ? "..." : show(one)})`);
      value.put(out, its);
      out.path.pop();
    }
  },
  take(from) {
    const count = from.count();
    const made = new Map();
    for (let i = 0; i < count; i++) {
      const one = key.take(from);
      made.set(one, value.take(from));
    }
    return made;
  },
});

function putFields(out, it, fields) {
  for (const [name, kind] of fields) {
    out.path.push(`.${name}`);
    kind.put(out, it[name]);
    out.path.pop();
  }
}
function takeFields(from, made, fields) {
  for (const [name, kind] of fields) {
    const it = kind.take(from);
    if (it !== null || !kind.isOption) made[name] = it;
  }
  return made;
}
const isObject = (it) => typeof it === "object" && it !== null && !Array.isArray(it);

/** `fields` is a function, since a record can hold others of its own kind. */
export const record = (named, fields) => {
  let known;
  return {
    put(out, it) {
      if (!isObject(it)) out.unfit(`an object with the fields of ${named}`, it);
      putFields(out, it, (known ??= fields()));
    },
    take: (from) => takeFields(from, {}, (known ??= fields())),
  };
};

/** A type whose cases hold nothing is the name of one. */
export const names = (named, all) => ({
  put(out, it) {
    const at = all.indexOf(it);
    if (at < 0) out.unfit(`one of ${all.map((name) => `"${name}"`).join(", ")}`, it);
    out.count(at);
  },
  take: (from) => all[from.count()],
});

export const cases = (named, all) => {
  let known;
  return {
    put(out, it) {
      known ??= all();
      const at = isObject(it) ? known.findIndex(([name]) => name === it.kind) : -1;
      if (at < 0) out.unfit(`an object whose kind is one of ${known.map(([name]) => `"${name}"`).join(", ")}`, isObject(it) ? it.kind : it);
      out.count(at);
      putFields(out, it, known[at][1]);
    },
    take(from) {
      const [kind, fields] = (known ??= all())[from.count()];
      return takeFields(from, { kind }, fields);
    },
  };
};

/** A type with a name of its own, which looks like what it is made from. */
export const named = (kind) => {
  let known;
  return {
    get isOption() {
      return (known ??= kind()).isOption;
    },
    put: (out, it) => (known ??= kind()).put(out, it),
    take: (from) => (known ??= kind()).take(from),
  };
};

const digits = (it) => it.replace(/[-.]/g, "").replace(/^0+|0+$/g, "");
/** A number without the e of 1e-7, which a Decimal does not know. */
function plain(it) {
  const [front, power = "0"] = String(it).split("e");
  const minus = front.startsWith("-") ? "-" : "";
  const [before, after = ""] = front.replace("-", "").split(".");
  const by = Number(power);
  if (by === 0) return front;
  if (by < 0) return `${minus}0.${"0".repeat(-by - before.length)}${before}${after}`;
  return minus + before + after.padEnd(by, "0");
}
/** What JSON can hold, as JavaScript has it. */
export const json = {
  put(out, it) {
    if (it === null || it === undefined) return out.count(0);
    if (typeof it === "boolean") return out.count(1), out.byte(it ? 1 : 0);
    if (typeof it === "number" && Number.isFinite(it)) return out.count(2), out.text(plain(it));
    if (typeof it === "string") return out.count(3), out.text(it);
    if (Array.isArray(it)) return out.count(4), list(json).put(out, it);
    if (!isObject(it) || ![Object.prototype, null].includes(Object.getPrototypeOf(it))) out.unfit("what JSON can hold", it);
    out.count(5);
    map(text, json).put(out, new Map(Object.entries(it).filter(([, value]) => value !== undefined)));
  },
  take(from) {
    switch (from.count()) {
      case 0: return null;
      case 1: return bool.take(from);
      case 2: {
        const said = from.text();
        if (digits(said) !== digits(plain(Number(said)))) throw outside("the number", said);
        return Number(said);
      }
      case 3: return from.text();
      case 4: return list(json).take(from);
      default: return Object.fromEntries(map(text, json).take(from));
    }
  },
};

/** A function of the caller's, which the library can ask while the call lasts.
 *  @spec CALLED-060, CALLED-061 */
export const given = (inputs, result, errors = []) => ({
  put(out, it) {
    if (typeof it !== "function") out.unfit("a function", it);
    const named = out.path.join("").slice(1);
    out.count(out.asks.length);
    out.asks.push((bytes) => {
      const from = new In(bytes);
      const values = inputs.map((kind) => kind.take(from));
      const made = new Out();
      made.path.push(`what ${named} gives`);
      try {
        const it_ = it(...values);
        if (result) result.put(made, it_);
        else if (typeof it_?.then === "function") made.unfit("nothing, since the library cannot wait for it", it_);
        return [0, made.all];
      } catch (why) {
        const at = errors.findIndex(([, Kind]) => why instanceof Kind);
        if (at < 0) throw why;
        const said = new Out();
        said.path.push(named);
        said.count(errors[at][0]);
        putFields(said, why, errors[at][1].fields);
        return [1, said.all];
      }
    });
  },
});

// ---- Access ----

const steps = new WeakMap();

/** Makes the class of a kind of access, such as `Files`, which a caller hands over whole or
 *  with limits. `limits` has the names of what narrows it.
 *  @spec CALLED-050 */
export function access(called, limits) {
  const made = (all) => {
    const it = Object.create(Kind.prototype);
    steps.set(it, all);
    return Object.freeze(it);
  };
  const Kind = class {
    constructor() {
      throw new TypeError(`${called} is not made with new. Hand over ${called}.all${limits.map((name) => ` or ${called}.${name}(...)`).join("")}`);
    }
  };
  Object.defineProperty(Kind, "name", { value: called });
  Kind.all = made([]);
  limits.forEach((name, at) => {
    Kind.prototype[name] = function (what) {
      if (typeof what !== "string") throw new TypeError(`${called}.${name} takes a text, and was given ${show(what)}`);
      return made([...steps.get(this), [at + 2, what]]);
    };
    Kind[name] = (what) => Kind.all[name](what);
  });
  return Object.freeze(Kind);
}

/** An input for which access is handed over. */
export const handed = (Kind) => ({
  put(out, it) {
    if (!(it instanceof Kind)) out.unfit(`${Kind.name}, such as ${Kind.name}.all`, it);
    const all = steps.get(it);
    out.count(all.length);
    for (const [how, what] of all) {
      out.byte(how);
      out.text(what);
    }
  },
});

// ---- Calls ----

/** Works through the library in `host`. `errors` has the class of each error that it lists. */
export function library(errors) {
  let host;

  /** @spec CALLED-040, CALLED-042 */
  const call = (what, out, result) => ended(host(what, out.all, out.asks), result);
  /** @spec CALLED-051 */
  const later = async (what, out, result) => ended(await host.later(what, out.all, out.asks), result);

  function ended([how, bytes], result) {
    if (how === 0) return result?.take(new In(bytes));
    if (how === 1) {
      const from = new In(bytes);
      const Kind = errors[from.count()];
      const words = from.text();
      throw new Kind(takeFields(from, {}, Kind.fields), words);
    }
    const words = decoder.decode(bytes);
    if (how === 4) throw new TypeError(`what it was given is not ${words}`);
    throw new LidraBug(words);
  }

  const functions = (call) => ({
    /** A function that takes one value or none. */
    one(what, name, kind, result, start = false) {
      return (it) => {
        const out = new Out();
        if (start) out.byte(it === undefined ? 0 : 1);
        if (kind && !(start && it === undefined)) {
          out.path.push(`.${name}`);
          kind.put(out, it);
          out.path.pop();
        }
        return call(what, out, result);
      };
    },

    /** A function that takes its inputs by name. Those that can be left out have a third part.
     *  @spec CALLED-021, CALLED-025 */
    many(what, name, inputs, result) {
      return (all) => {
        const out = new Out();
        if (!isObject(all)) throw new TypeError(`${name} takes an object with ${inputs.map(([name]) => name).join(", ")}, and was given ${show(all)}`);
        for (const key of Object.keys(all)) {
          if (!inputs.some(([name]) => name === key)) throw new TypeError(`${name} has no input ${key}. It has ${inputs.map(([name]) => name).join(", ")}`);
        }
        for (const [name, kind, start] of inputs) {
          const it = all[name];
          if (start) {
            out.byte(it === undefined ? 0 : 1);
            if (it === undefined) continue;
          }
          out.path.push(`.${name}`);
          kind.put(out, it);
          out.path.pop();
        }
        return call(what, out, result);
      };
    },
  });
  // What is wrong with the inputs is told by the promise too.
  const promised = (make) => (...how) => {
    const run = make(...how);
    return async (it) => run(it);
  };
  const waiting = functions(later);

  return {
    ...functions(call),
    /** The same for functions that give a promise, since they may have to wait. */
    later: { one: promised(waiting.one), many: promised(waiting.many) },

    /** Says which host does the work. */
    begin(it) {
      host = it;
    },

    /** Takes a value as bytes, sends it through the library, and gives it as bytes again. */
    tried(what, kind) {
      return (bytes) => {
        const [out, again] = [new Out(), new Out()];
        kind.put(out, kind.take(new In(bytes)));
        kind.put(again, call(what, out, kind));
        return again.all;
      };
    },
  };
}
