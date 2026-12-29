// Runs a library that is built as WebAssembly.
// @spec CALLED-003

const absent = 52;

/** Gives what `library` in lidra.js calls. The library itself starts at the first call. */
export function host(module) {
  let live;

  function begun() {
    const it = { asks: [], over: undefined };
    const view = () => new DataView(it.exports.memory.buffer);
    const bytes = (at, size) => new Uint8Array(it.exports.memory.buffer, at, size);
    const system = {
      clock_time_get(which, _, to) {
        view().setBigInt64(to, BigInt(Math.round((which === 0 ? Date.now() : performance.now()) * 1000)) * 1000n, true);
        return 0;
      },
      random_get(at, size) {
        for (let i = 0; i < size; i += 65536) crypto.getRandomValues(bytes(at + i, Math.min(65536, size - i)));
        return 0;
      },
      proc_exit(code) {
        throw new Error(`it ended with ${code}`);
      },
    };
    const ask = (which, at, size, to) => {
      const [how, made] = it.asks[which](bytes(at, size).slice());
      // What was called in between may have left this library in the middle of its work.
      if (it.over) throw it.over;
      const place = it.exports.malloc(made.length + 1);
      if (!place) throw new Error("this library ran out of memory");
      bytes(place, made.length).set(made);
      view().setUint32(to, place, true);
      view().setUint32(to + 4, made.length, true);
      return how;
    };
    // A library that is given no access can reach nothing here either.
    const nothing = { get: (known, name) => known[name] ?? (() => absent) };
    const instance = new WebAssembly.Instance(module, { wasi_snapshot_preview1: new Proxy(system, nothing), lidra: { ask: (...all) => asked(it, () => ask(...all)) } });
    it.exports = instance.exports;
    it.exports._initialize?.();
    return it;
  }

  // What a function of the caller's throws goes around the library, which ends its call.
  function asked(it, ask) {
    try {
      return ask();
    } catch (why) {
      if (it.over) throw why;
      it.thrown = { why };
      return 3;
    }
  }

  return (what, given, asks) => {
    const it = (live ??= begun());
    const { exports } = it;
    const before = it.asks;
    it.asks = asks;
    try {
      const place = exports.malloc(given.length + 16);
      if (!place) return [2, new TextEncoder().encode("this library ran out of memory")];
      const end = (place + given.length + 7) & ~7;
      new Uint8Array(exports.memory.buffer, place, given.length).set(given);
      const how = exports.call(what, place, given.length, end);
      const view = new DataView(exports.memory.buffer);
      const [at, size] = [view.getUint32(end, true), view.getUint32(end + 4, true)];
      const made = new Uint8Array(exports.memory.buffer, at, size).slice();
      exports.free(at);
      exports.free(place);
      if (how !== 3) return [how, made];
    } catch (why) {
      // Its memory is in no order that anything could go on from.
      live = live === it ? undefined : live;
      it.over = why;
      const deep = why instanceof RangeError;
      return [2, new TextEncoder().encode(deep ? "calls went deeper than this JavaScript engine has room for" : `the library broke off: ${why.message}`)];
    } finally {
      it.asks = before;
    }
    const { why } = it.thrown;
    it.thrown = undefined;
    throw why;
  };
}
