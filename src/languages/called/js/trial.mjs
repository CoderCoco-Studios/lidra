// Sends values through a package and back, for `lidra export`.
import { readFileSync } from "node:fs";
import "./node.js";
import { tried, LidraError } from "./library.js";

const [most] = process.argv.slice(2);
let count = 0;
for (const line of readFileSync(most, "utf8").trim().split("\n").filter(Boolean)) {
  const [at, given = ""] = line.split(" ");
  let made;
  try {
    made = Buffer.from(tried[at](Buffer.from(given, "hex"))).toString("hex");
  } catch (why) {
    // A value that breaks a rule of its type has no way through.
    if (why instanceof LidraError) continue;
    made = why.stack;
  }
  if (made !== given) {
    console.log(`${at} ${given}\n${made}`);
    process.exit(1);
  }
  count++;
}
console.log(count);
