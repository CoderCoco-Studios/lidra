// Every kind of value, there and back.
import { equal, deepEqual, throws } from "node:assert/strict";
import { same, mail, Email, Span, EmailHasAt, SpanInOrder, start, shapes, ages } from "wide";

const ann = Email("ann@x.org");
const leaf = { name: "leaf", below: [] };
const all = {
  yes: true,
  whole: Number.MIN_SAFE_INTEGER,
  exact: "-0.1234567890123456789012345678901234",
  near: 1 / 3,
  small: { a: -128, b: -32768, c: -(2 ** 31), d: 255, e: 65535, f: 2 ** 32 - 1, g: 2n ** 64n - 1n, h: Math.fround(0.1) },
  words: "\ufeffa\0b 👍",
  raw: Uint8Array.of(0, 255),
  email: ann,
  maybeEmail: ann,
  color: "Blue",
  shape: { kind: "Both", one: { kind: "Circle", at: { x: 0.1, y: -0 }, size: 1e300 }, default: { kind: "Nowhere" } },
  span: { first: -1, last: 1 },
  tree: { name: "root", below: [leaf, leaf], first: leaf },
  days: new Map([["2027-01-05", 1], ["0001-01-01", 2]]),
  colors: new Set(["Green", "Red"]),
  byColor: new Map([["Red", ["", "x"]]]),
  maybe: [5, null, 0],
  at: "2027-01-05T09:30:00.5Z",
  noon: "09:30:00",
  long: "0.5",
  weekday: "Friday",
  page: { items: [ann], next: 5 },
};
const { maybeEmail, span, weekday, ...bare } = all;
deepEqual(same(all), all);
deepEqual(same(bare), bare);
deepEqual(same({ ...all, near: NaN }).near, NaN);
deepEqual(same({ ...all, near: -Infinity }).near, -Infinity);
deepEqual(same({ ...all, shape: { kind: "Path", points: [], kind_: "Red" } }).shape, { kind: "Path", points: [], kind_: "Red" });

const wrong = (change, message, name = "TypeError") => throws(() => same({ ...all, ...change }), { name, message });
wrong({ color: "Pink" }, 'all.color has to be one of "Red", "Green", "Blue", and is "Pink"');
wrong({ shape: { kind: "Square" } }, 'all.shape has to be an object whose kind is one of "Nowhere", "Circle", "Path", "Both", and is "Square"');
wrong({ small: { ...all.small, a: 128 } }, "all.small.a has to be an Int8 from -128 to 127, and is 128", "RangeError");
wrong({ small: { ...all.small, h: 0.1 } }, "all.small.h has to be a number that a Float32 holds exactly, such as Math.fround(0.1), and is 0.1", "RangeError");
wrong({ small: { ...all.small, g: 5 } }, "all.small.g has to be a bigint, such as 5n, and is 5");
wrong({ days: new Map([["yesterday", 1]]) }, "what it was given is not a date such as 2027-01-05");
wrong({ days: { "2027-01-05": 1 } }, "all.days has to be a Map, and is an object");
wrong({ byColor: new Map([["Red", [1]]]) }, 'all.byColor.get("Red")[0] has to be text, and is 1');

throws(() => Email("nobody"), (why) => why instanceof EmailHasAt && why.message === "An address has an @ in it.");
throws(() => mail("nobody"), EmailHasAt);
throws(() => same({ ...all, span: { first: 2, last: 1 } }), SpanInOrder);
deepEqual(Span({ first: 1, last: 2 }), { first: 1, last: 2 });
equal(mail(ann), "ann@x.org");
deepEqual(start, { first: 1, last: 9 });
deepEqual(shapes, [{ kind: "Nowhere" }, { kind: "Circle", at: { x: 0.5, y: -1 }, size: 2 }, { kind: "Path", points: [], kind_: "Blue" }, { kind: "Both", one: { kind: "Nowhere" }, default: { kind: "Nowhere" } }]);
deepEqual(ages, new Map([["Ann", 41], ['Bo"b', null]]));
console.log("all is well");
