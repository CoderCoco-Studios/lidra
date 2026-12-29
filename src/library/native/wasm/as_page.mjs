// Makes this Node look like the worker of a web page, for the libraries that come after.
// docs/intent/webjs/webjs-design.md
// Node makes some of its globals when they are first asked for, out of others.
for (const name of Object.getOwnPropertyNames(globalThis)) {
  try {
    void globalThis[name];
  } catch {
    // It is not there, as in a page.
  }
}
globalThis.self = globalThis;
globalThis.location ??= new URL('http://localhost/');

/** Takes away what is Node's own. Its `fetch` needs some of that as it runs. */
export function asPage(asks) {
  for (const name of ['process', 'Buffer', 'localStorage', 'sessionStorage', 'Storage', ...(asks ? [] : ['global', 'setImmediate', 'clearImmediate'])]) delete globalThis[name];
}
