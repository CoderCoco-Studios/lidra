import { total, inCents, keepThose, NoSuchCode, LidraBug } from "prices";

const tea = { name: "Tea", price: "2.50", count: 3 };
const milk = { name: "Milk", price: "1000.50", count: 1 };

console.log(total({ lines: [tea], code: "TEN" }));
console.log(total({ lines: [tea] }));

try {
  total({ lines: [tea], code: "HALF" });
} catch (error) {
  if (error instanceof NoSuchCode) console.log(error.code, "|", error.message);
}

console.log(inCents({ amount: 9 }), inCents({ amount: 9, rate: 1000 }));

try {
  inCents({ amount: 2 ** 52, rate: 2 ** 20 });
} catch (error) {
  if (error instanceof LidraBug) console.log(error.message);
}

console.log(keepThose({ lines: [tea, milk], pick: (line) => line.count > 1 }));

try {
  total({ lines: [{ name: "Tea", price: 2.5, count: 3 }] });
} catch (error) {
  console.log(error.name, "|", error.message);
}
