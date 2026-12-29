// A trial for docs/intent/brought: a library's own view in a closed frame. It shows that the
// browser itself holds the frame to the devices it was given, and lets it reach nothing else.
// node frame.js   (Playwright's whole Chromium, with a made-up camera and software drawing)
const { chromium } = require('playwright');
const http = require('http');

// What a package would bring: one function that gets a place, and gives back what changes it.
const PARTS = `
const LIBRARY = \`
export function view(place) {
  const film = document.createElement('video');
  film.muted = film.playsInline = true;
  place.node.append(film);
  const tries = async (name, act) => place.tell({ name, came: await act().catch((why) => why.name + ': ' + why.message) });
  tries('camera', async () => { film.srcObject = await navigator.mediaDevices.getUserMedia({ video: true }); await film.play(); return film.videoWidth > 0; });
  tries('microphone', async () => { await navigator.mediaDevices.getUserMedia({ audio: true }); return true; });
  tries('card', async () => { const card = await navigator.gpu.requestAdapter(); return !!(await card.requestDevice()); });
  tries('network', async () => { await fetch('http://127.0.0.1:' + place.port + '/secret'); return true; });
  tries('page', async () => parent.document.title);
  tries('kept', async () => { localStorage.x = 1; return true; });
  return { show(given) { place.tell({ name: 'shown', came: given.list instanceof Float32Array && given.list.length }); } };
}\`;
const frame = ([allow, own]) => {
  const node = document.createElement('iframe');
  node.sandbox = own ? 'allow-scripts allow-same-origin' : 'allow-scripts';
  node.allow = allow;
  node.srcdoc = '<!doctype html><meta http-equiv="Content-Security-Policy" content="default-src \\'none\\'; script-src \\'unsafe-inline\\' blob:; style-src \\'unsafe-inline\\'; img-src data: blob:; media-src blob:"><style>body{margin:0;background:transparent}</style><body><script>addEventListener("message", async ({ data, ports: [line] }) => { const { view } = await import(URL.createObjectURL(new Blob([data.code], { type: "text/javascript" }))); const it = view({ node: document.body, port: data.port, tell: (what) => line.postMessage(what) }); line.onmessage = ({ data }) => it.show(data); line.start(); }, { once: true })<\\/script>';
  document.body.append(node);
  return new Promise((go) => (node.onload = () => {
    const { port1, port2 } = new MessageChannel(), heard = {};
    port1.onmessage = ({ data }) => (heard[data.name] = data.came);
    node.contentWindow.postMessage({ code: LIBRARY, port: location.port }, '*', [port2]);
    const list = new Float32Array(1e6);
    port1.postMessage({ list }, [list.buffer]);
    setTimeout(() => go(heard), 3000);
  }));
};
`;
(async () => {
  const asked = [];
  const host = http.createServer((asks, to) => {
    asked.push(asks.url);
    to.writeHead(200, { 'content-type': 'text/html', 'access-control-allow-origin': '*' });
    to.end(`<title>the page</title><script>${PARTS}</script>`);
  });
  await new Promise((go) => host.listen(0, '127.0.0.1', go));
  const browser = await chromium.launch({ channel: 'chromium', args: ['--use-fake-device-for-media-stream', '--use-fake-ui-for-media-stream', '--enable-unsafe-webgpu', '--use-webgpu-adapter=swiftshader', '--use-gl=angle', '--use-angle=swiftshader', '--enable-features=Vulkan', '--use-vulkan=swiftshader'] });
  const page = await (await browser.newContext()).newPage();
  await page.goto(`http://127.0.0.1:${host.address().port}/`);
  // A frame with an origin of its own that is none at all gets no camera, whatever `allow` says.
  const NONE = "microphone 'none'; geolocation 'none'";
  for (const how of [['', false], ['camera *', false], [`camera 'none'; ${NONE}`, true], [`camera; ${NONE}`, true]]) console.log(how, await page.evaluate((how) => frame(how), how));
  console.log('the network was reached:', asked.includes('/secret'));
  await browser.close();
  host.close();
})();
