import { Email, EmailHasAt, mail, farthest, origin, most } from "shapes";

console.log(mail(Email("ann@example.com")));

try {
  Email("nobody");
} catch (error) {
  console.log(error instanceof EmailHasAt, "|", error.message);
}

try {
  mail("nobody");
} catch (error) {
  console.log(error.name, "|", error.message);
}

console.log(farthest({ points: [{ x: 1, y: 2 }, { x: 3, y: 4 }] }));
console.log(farthest({ points: [] }));
console.log(origin, most);
