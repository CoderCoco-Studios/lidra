import { total } from "prices";

const order = { lines: [{ name: "Tea", price: "2.50", count: 3 }], code: "TEN" };
const calls = 200000;
for (let i = 0; i < 20000; i++) total(order);
const start = performance.now();
for (let i = 0; i < calls; i++) total(order);
console.log(`${(((performance.now() - start) * 1000) / calls).toFixed(1)} µs a call`);
