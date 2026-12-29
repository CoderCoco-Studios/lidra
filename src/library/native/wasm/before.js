// What compiled JavaScript finds in place of what only a system of its own has. The build
// puts `lidraConsole` in place of `console`: docs/intent/webjs/webjs-design.md

// @spec WEBJS-011
/** What waits for a time, the earliest first. */
var lidraTimers = {
  all: [],
  last: 0,
  add(what, after, args, every) {
    var one = { what, args, every, number: ++this.last, at: performance.now() + (after > 0 ? +after : 0) };
    this.put(one);
    return one.number;
  },
  put(one) {
    var at = this.all.length;
    while (at && this.all[at - 1].at > one.at) at--;
    this.all.splice(at, 0, one);
  },
  drop(number) {
    this.all = this.all.filter((one) => one.number !== number);
  },
  /** Runs what is due. Gives how many milliseconds until the next, or -1 if there is none. */
  turn() {
    var one = this.all[0];
    if (!one) return -1;
    var left = one.at - performance.now();
    if (left > 0) return left;
    this.all.shift();
    if (one.every !== undefined) {
      one.at = performance.now() + Math.max(1, +one.every || 1);
      this.put(one);
    }
    try {
      one.what(...one.args);
    } catch (error) {
      console.error(error);
    }
    return 0;
  },
};
globalThis.setTimeout = (what, after, ...args) => lidraTimers.add(what, after, args);
globalThis.setInterval = (what, after, ...args) => lidraTimers.add(what, after, args, after);
globalThis.setImmediate = (what, ...args) => lidraTimers.add(what, 0, args);
globalThis.clearTimeout = globalThis.clearInterval = globalThis.clearImmediate = (number) => lidraTimers.drop(number);
globalThis.queueMicrotask = (what) => void Promise.resolve().then(what);

// What a library prints is not what the program says.
var lidraConsole = {};
for (var lidraName of ['log', 'info', 'debug', 'warn', 'error', 'trace', 'dir']) lidraConsole[lidraName] = (...all) => console.error(...all);
for (var lidraName of ['time', 'timeEnd', 'group', 'groupEnd', 'assert', 'count', 'table']) lidraConsole[lidraName] = () => {};

globalThis.crypto = {
  getRandomValues(to) {
    var bytes = new Uint8Array(to.buffer, to.byteOffset, to.byteLength);
    var byte = 0;
    for (var at = 0; at < bytes.length; at++) {
      Porffor.c`{ unsigned char one; getentropy(&one, 1); ${byte} = one; }`;
      bytes[at] = byte;
    }
    return to;
  },
  randomUUID() {
    var bytes = this.getRandomValues(new Uint8Array(16));
    bytes[6] = (bytes[6] & 15) | 64;
    bytes[8] = (bytes[8] & 63) | 128;
    var text = [...bytes].map((byte) => byte.toString(16).padStart(2, '0')).join('');
    return [text.slice(0, 8), text.slice(8, 12), text.slice(12, 16), text.slice(16, 20), text.slice(20)].join('-');
  },
};

var lidraLetters = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
globalThis.btoa = (text) => {
  var from = String(text);
  var made = [];
  for (var at = 0; at < from.length; at += 3) {
    var bits = 0;
    for (var more = 0; more < 3; more++) {
      var one = at + more < from.length ? from.charCodeAt(at + more) : 0;
      if (one > 255) throw new DOMException('a letter does not fit into a byte', 'InvalidCharacterError');
      bits = (bits << 8) | one;
    }
    var left = from.length - at;
    made.push(lidraLetters[bits >> 18] + lidraLetters[(bits >> 12) & 63] + (left > 1 ? lidraLetters[(bits >> 6) & 63] : '=') + (left > 2 ? lidraLetters[bits & 63] : '='));
  }
  return made.join('');
};
globalThis.atob = (text) => {
  var from = String(text).replace(/[ \t\n\f\r]/g, '');
  if (from.length % 4 === 0) from = from.replace(/==?$/, '');
  if (from.length % 4 === 1 || /[^A-Za-z0-9+/]/.test(from)) throw new DOMException('the text is not base64', 'InvalidCharacterError');
  var made = [];
  var bits = 0;
  for (var at = 0; at < from.length; at++) {
    bits = ((bits << 6) | lidraLetters.indexOf(from[at])) & 0xffffff;
    if (at % 4) made.push(String.fromCharCode((bits >> (6 - 2 * (at % 4))) & 255));
  }
  return made.join('');
};
