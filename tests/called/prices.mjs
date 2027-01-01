// A program that uses the package as a person would.
import { ok, equal, deepEqual, throws } from "node:assert/strict";
import * as prices from "prices";
const { total, twice, deep, keepThose, checkAll, oldest, beside, samples, mostLines, NoSuchCode, Spoiled, LidraBug } = prices;

const tea = { name: "Tea 🍵", price: "2.50", count: 3 };
const milk = { name: "Milk", price: "1000.5", count: 1 };
const bug = (words) => (why) => why instanceof LidraBug && why.name === "LidraBug" && why.message === words;
const wrong = (words) => ({ name: "TypeError", message: words });

deepEqual(Object.keys(prices).sort(), ["LidraBug", "NoSuchCode", "Spoiled", "beside", "checkAll", "deep", "keepThose", "mostLines", "oldest", "samples", "total", "twice", "waitForever"]);
equal(total({ lines: [tea], code: "TEN" }), "6.75");
equal(total({ lines: [tea], code: null }), "7.5");
throws(() => total({ lines: [tea], code: "🍵" }), (why) => why instanceof NoSuchCode && why instanceof Error && why.name === "NoSuchCode" && why.code === "🍵" && why.message === "No offer has the code 🍵.");
equal(twice({ n: 21 }), 42);
equal(twice({ n: 21, times: 3 }), 63);
throws(() => twice({ n: Number.MAX_SAFE_INTEGER, times: 5000 }), bug("prices.lid:42:50: n * times is too big for an Int\n  module Prices: Work out what an order costs."));
throws(() => twice({ n: Number.MAX_SAFE_INTEGER }), { name: "RangeError", message: "the Int 18014398509481982 does not fit in a JavaScript number" });

// What is not of the right kind goes no further.
throws(() => total({ lines: [tea, { ...tea, price: 2.5 }] }), wrong("order.lines[1].price has to be text with a Decimal such as 2.50, and is 2.5"));
throws(() => total({ lines: [{ ...tea, price: "2,50" }] }), wrong("what it was given is not a Decimal such as 2.50, of at most 34 digits"));
throws(() => total({ lines: [{ ...tea, count: 1.5 }] }), wrong("order.lines[0].count has to be a whole number, and is 1.5"));
throws(() => total({ lines: [{ ...tea, count: 2 ** 60 }] }), RangeError);
throws(() => total({ lines: [{ ...tea, name: "\ud83c" }] }), wrong("order.lines[0].name has to be whole text, without half a character, and is \"\\ud83c\""));
throws(() => total(), wrong("order has to be an object with the fields of an Order, and is missing"));
throws(() => twice(21), wrong("twice takes an object with n, times, and was given 21"));
throws(() => twice({ n: 1, time: 3 }), wrong("twice has no input time. It has n, times"));
throws(() => keepThose({ lines: [], pick: true }), wrong("pick has to be a function, and is true"));

// Functions that the library is given.
const seen = [];
deepEqual(keepThose({ lines: [tea, milk], pick: (line) => (seen.push(line), total({ lines: [line] }).length < 5) }), [tea].map((line) => ({ ...line, price: "2.5" })));
deepEqual(seen.map((line) => line.name), ["Tea 🍵", "Milk"]);
throws(() => keepThose({ lines: [tea], pick: async () => true }), wrong("what pick gives has to be true or false, and is of the kind Promise"));
const own = new Error("mine");
throws(() => keepThose({ lines: [tea], pick() { throw own; } }), (why) => why === own);
throws(() => keepThose({ lines: [tea], pick: () => twice({ n: 2 ** 52, times: 2 ** 20 }) > 0 }), LidraBug);
throws(() => keepThose({ lines: [tea], pick() { throw new Spoiled({ line: tea, days: 1 }); } }), Spoiled);
equal(checkAll({ lines: [tea], look() {} }), undefined);
throws(() => checkAll({ lines: [tea, milk], look(line) { if (line.name === "Milk") throw new Spoiled({ line, days: 3 }); } }), (why) => why instanceof Spoiled && why.message === "It is 3 days too old." && why.days === 3 && why.line.name === "Milk");
throws(() => checkAll({ lines: [tea], look() { throw new NoSuchCode({ code: "X" }); } }), (why) => why.message === "No offer has the code X.");
throws(() => checkAll({ lines: [tea], look: async () => {} }), wrong("what look gives has to be nothing, since the library cannot wait for it, and is of the kind Promise"));

deepEqual(beside({ lines: Array(20).fill(tea), price: (line) => line.price }), Array(20).fill("7.5"));
throws(() => beside({ lines: [tea, milk], price() { throw own; } }), (why) => why === own);
throws(() => beside({ lines: [tea, milk], price(line) { throw new Spoiled({ line, days: 1 }); } }), Spoiled);

equal(oldest({}), null);
equal(oldest({ second: milk }).name, "Milk");
equal(mostLines, 100);
deepEqual(samples, [{ name: "Tea", price: "2.5", count: 3 }]);

// The deepest calls end in a bug or work, and the library goes on after them.
equal(deep(5000), 5000);
throws(() => deep(10001), LidraBug);
const call = (depth) => (depth ? call(depth - 1) : total({ lines: [tea] }));
let room = 1000;
try { for (;;) call((room += 100)); } catch {}
for (let i = 0; i < 100; i++) try { call(room - i); } catch (why) { ok(why instanceof RangeError || why instanceof LidraBug, why); }
equal(total({ lines: [tea], code: "TEN" }), "6.75");

// Calls that were cut short leave nothing behind.
const cut = () => {
  try { keepThose({ lines: [tea, milk], pick() { throw own; } }); } catch {}
  try { twice({ n: 2 ** 52, times: 2 ** 20 }); } catch {}
};
for (let i = 0; i < 1000; i++) cut();
const before = process.memoryUsage().arrayBuffers;
for (let i = 0; i < 40000; i++) cut();
globalThis.gc();
ok(process.memoryUsage().arrayBuffers - before < 1 << 20);
console.log("all is well");
