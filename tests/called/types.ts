import { load, waitFor, Clock, Files } from "orders";
import { total, twice, keepThose, checkAll, oldest, NoSuchCode, Spoiled, samples, type Line } from "prices";
import { same, mail, Email, Span, start, shapes, ages, type Shape, type All } from "wide";
const line: Line = { name: "a", price: "1", count: 1 };
const s: string = total({ lines: [line] });
const kept: Line[] = keepThose({ lines: samples, pick: (l) => l.count > 1 });
checkAll({ lines: [], look() {} });
const o: Line | null = oldest({});
twice({ n: 1 });
try { total({ lines: [] }); } catch (e) { if (e instanceof NoSuchCode) e.code.length; if (e instanceof Spoiled) e.days + 1; }
// @ts-expect-error
mail("a@b");
mail(Email("a@b"));
const area = (s: Shape): number => { switch (s.kind) { case "Circle": return s.size; case "Path": return s.points.length; case "Both": return area(s.one); case "Nowhere": return 0; } };
// @ts-expect-error
twice({ m: 1 });
new Spoiled({ line, days: 1 });

const loaded: Promise<string[]> = load({ name: "one.txt", files: Files.inside("shop").ofApp("shop") });
const time: Promise<number> = waitFor({ time: "1", clock: Clock.all, tell: (done) => done < 3 });
// @ts-expect-error: access to one thing is none to another.
load({ name: "one.txt", files: Clock.all });
// @ts-expect-error: nobody makes access out of nothing.
new Files();
