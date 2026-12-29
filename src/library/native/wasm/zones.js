// What the file of a time zone holds (RFC 9636), made from what the browser knows, since a
// page has no such files.

const [START, END, STEP] = [Date.UTC(1900, 0, 1) / 1000, Date.UTC(2100, 0, 1) / 1000, 86400 * 21];

/** The bytes for a zone such as `Europe/Paris`, or nothing when there is none. */
export function zone(name) {
  let says;
  try {
    says = new Intl.DateTimeFormat('en-US', { timeZone: name, hourCycle: 'h23', era: 'short', year: 'numeric', month: 'numeric', day: 'numeric', hour: 'numeric', minute: 'numeric', second: 'numeric' });
  } catch {
    return undefined;
  }
  const gap = (time) => {
    const at = {};
    for (const { type, value } of says.formatToParts(time * 1000)) at[type] = Number(value);
    return Date.UTC(at.year, at.month - 1, at.day, at.hour, at.minute, at.second) / 1000 - time;
  };
  const gaps = [gap(START)];
  const steps = [];
  for (let from = START, was = gaps[0]; from < END; from += STEP) {
    const is = gap(from + STEP);
    if (is === was) continue;
    let [low, high] = [from, from + STEP];
    while (high - low > 1) {
      const middle = Math.floor((low + high) / 2);
      if (gap(middle) === was) low = middle;
      else high = middle;
    }
    if (!gaps.includes(is)) gaps.push(is);
    steps.push([high, gaps.indexOf(is)]);
    was = is;
  }
  const body = steps.length * 9 + gaps.length * 6 + 1;
  // An empty part with short numbers comes first, and then the one that counts.
  const bytes = new Uint8Array(44 + 7 + 44 + body);
  const view = new DataView(bytes.buffer);
  const head = (at, times, kinds) => {
    bytes.set([84, 90, 105, 102, 50], at);
    [0, 0, 0, times, kinds, 1].forEach((count, i) => view.setUint32(at + 20 + 4 * i, count));
  };
  head(0, 0, 1);
  head(51, steps.length, gaps.length);
  steps.forEach(([time, kind], i) => {
    view.setBigInt64(95 + 8 * i, BigInt(time));
    bytes[95 + 8 * steps.length + i] = kind;
  });
  gaps.forEach((gap, i) => view.setInt32(95 + 9 * steps.length + 6 * i, gap));
  return bytes;
}
