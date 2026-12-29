import { fits, open, broken, endless, words, sizeOf } from "packs";

console.log(words(3), await sizeOf("box.h"));
console.log(fits({ size: 5, asks: (n) => fits({ size: n - 1, asks: (m) => m }) + n }), open());
const mine = () => {
  throw new TypeError("mine");
};
for (const run of [() => fits({ size: 11, asks: (n) => n }), broken, endless, () => fits({ size: 1, asks: mine })]) {
  try {
    console.log(run());
  } catch (error) {
    console.log(error.name, error.message.split("\n")[0], open());
  }
}
