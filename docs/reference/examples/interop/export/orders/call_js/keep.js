import { mkdirSync } from "node:fs";
import { save, load, count, Files, FileError, Missing } from "shop-orders";

mkdirSync("shop", { recursive: true });
const files = Files.inside("shop");

await save({ name: "one.txt", lines: ["Tea", "Milk"], files });
console.log(await load({ name: "one.txt", files }));
console.log(count(["Tea", "Milk"]));

try {
  await load({ name: "two.txt", files });
} catch (error) {
  if (error instanceof Missing) console.log(error.message);
}

try {
  await load({ name: "../keep.js", files });
} catch (error) {
  if (error instanceof FileError) console.log(error.why);
}
