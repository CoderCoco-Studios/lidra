// Joins a Lidra program, which runs in `worker.js`, to the page that draws its screen.
// docs/intent/wasm/wasm-design.md

const say = (words) => document.body.replaceChildren(Object.assign(document.createElement('p'), { id: 'ended', textContent: words }));

// @spec WASM-025
if (!('Suspending' in WebAssembly)) {
  say('This page needs a newer browser: Chrome or Edge 137, Firefox 153, Safari 27, or any later one.');
} else {
  document.getElementById('late').remove();
  const program = new Worker(new URL('worker.js', import.meta.url), { type: 'module' });
  let sent = 0;
  // What `page.js` takes for its line to a program elsewhere.
  const line = {
    readyState: 0,
    // The first thing sent is a key, which only a program elsewhere needs.
    send: (words) => void (sent++ && program.postMessage(words)),
    close: () => program.terminate(),
  };
  globalThis.lidra = line;
  const page = import('./page.js');
  program.onmessage = async ({ data }) => {
    await page;
    if (data.open !== undefined) {
      line.readyState = 1;
      sent = 0;
      // @spec WASM-027
      const policy = document.createElement('meta');
      policy.httpEquiv = 'content-security-policy';
      policy.content = `img-src 'self'${data.open}; media-src 'self'${data.open}`;
      document.head.append(policy);
      line.onopen();
    } else if (data.show !== undefined) line.onmessage({ data: data.show });
    else {
      line.readyState = 3;
      line.onclose();
    }
  };
  program.onerror = ({ message }) => say(`This page could not start its program. ${message ?? ''}`);
}
