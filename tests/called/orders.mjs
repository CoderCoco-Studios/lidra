// Hands access to a library, from Node.
import { deepEqual, equal, ok, rejects, throws } from "node:assert/strict";
import { mkdirSync, readFileSync } from "node:fs";
import { createServer } from "node:http";
import { Worker } from "node:worker_threads";
import { AsyncLocalStorage } from "node:async_hooks";
import * as orders from "orders";
const { save, load, waitFor, greet, countWords, fetch, setting, dice, plain, Files, Clock, Network, Programs, Settings, Random, Terminal } = orders;

mkdirSync("shop", { recursive: true });
const files = Files.inside("shop");
equal(await save({ name: "one.txt", lines: ["Tea", "Milk"], files }), undefined);
equal(readFileSync("shop/one.txt", "utf8"), "Tea\nMilk");
deepEqual(await load({ name: "shop/one.txt", files: Files.all }), ["Tea", "Milk"]);
deepEqual(await load({ name: "one.txt", files: Files.all.inside(".").inside("shop") }), ["Tea", "Milk"]);
await rejects(load({ name: "../main.mjs", files }), (it) => it instanceof orders.FileError && it.why === "it is outside the folder shop" && it.name === "FileError" && it.name_ === "../main.mjs");
await rejects(load({ name: "two.txt", files }), (it) => it instanceof orders.Missing && it.message === "There is no order two.txt.");

// What is wrong with the inputs is told by the promise too.
await rejects(load({ name: "one.txt", files: "shop" }), /^TypeError: files has to be Files, such as Files.all, and is "shop"$/);
await rejects(load({ name: "one.txt", files: Clock.all }), /^TypeError: files has to be Files/);
await rejects(load({ name: "one.txt" }), /and is missing$/);
throws(() => new Files(), /is not made with new. Hand over Files.all or Files.inside\(...\) or Files.ofApp\(...\)$/);
throws(() => Files.inside(1), TypeError);

// Node goes on while calls wait, however many there are.
let turns = 0;
const timer = setInterval(() => turns++, 5);
const start = performance.now();
const store = new AsyncLocalStorage();
let asked = 0;
const waits = store.run("mine", () => Array.from({ length: 20 }, () => waitFor({ time: "0.05", clock: Clock.all, tell: (done) => (asked++, equal(store.getStore(), "mine"), done < 4) })));
deepEqual(new Set(await Promise.all(waits)), new Set([4]));
clearInterval(timer);
equal(asked, 100);
ok(turns > 10 && performance.now() - start < 2000, `${turns} turns in ${performance.now() - start} ms`);

// What a function throws comes out as it is, and it can call the library too.
const mine = new Error("mine");
await rejects(waitFor({ time: "0", clock: Clock.all, tell() { throw mine; } }), (it) => it === mine);
equal(await waitFor({ time: "0", clock: Clock.all, tell: (done) => plain(done) < 3 }), 2);
await rejects(waitFor({ time: "0", clock: Clock.all, tell: async () => true }), TypeError);

// This program answers what the library asks for.
const server = createServer((_, answer) => answer.end("hello")).listen(0, "127.0.0.1");
await new Promise((ready) => server.on("listening", ready));
const address = `http://127.0.0.1:${server.address().port}/`;
equal(await fetch({ address, network: Network.only(address) }), "hello");
await rejects(fetch({ address, network: Network.only("http://127.0.0.2/") }), orders.NetworkError);
server.close();
server.closeAllConnections();

equal(await countWords({ text: "a b c", programs: Programs.only("wc") }), "3");
await rejects(countWords({ text: "a", programs: Programs.only("ls") }), orders.ProgramError);
process.env.SHOP = "corner";
equal(await setting({ name: "SHOP", settings: Settings.all }), "corner 0");
equal(await dice(Random.all), true);
equal(plain(1), 2);
equal(await greet(Terminal.all), "Ann");

// A worker that is ended in the middle of a call takes nothing with it.
for (const waits of [0, 30, 60]) {
  const worker = new Worker('import("orders").then(({ waitFor, Clock }) => { waitFor({ time: "0.001", clock: Clock.all, tell: () => true }); postMessage(1); })'.replace("postMessage", 'require("node:worker_threads").parentPort.postMessage'), { eval: true });
  await new Promise((ready) => worker.once("message", ready));
  await new Promise((ready) => setTimeout(ready, waits));
  await worker.terminate();
}
equal(plain(1), 2);
console.log("all is well");
