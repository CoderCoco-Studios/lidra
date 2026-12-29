const w = new Worker('worker.js?w=' + (new URL(location.href).searchParams.get('w') ?? 'cs.wasm'), { type: 'module' }); let line;
globalThis.WebSocket = class { readyState = 1; sent = 0; constructor() { line = this; } send(t) { if (this.sent++) w.postMessage(t); } close() {} };
w.onmessage = ({ data }) => data ? line.onmessage({ data }) : line.onopen();
await import('./page.js');