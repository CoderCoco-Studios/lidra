// Calls libraries and the browser's own functions, which run on the page, from a worker that waits for each answer.
// node page.mjs <a folder with canvas-confetti and jquery in node_modules> <esbuild>
import { execFileSync } from 'node:child_process';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import process from 'node:process';

const [folder, esbuild] = process.argv.slice(2);
const { chromium } = createRequire(import.meta.url)('playwright');

const onPage = `
import confetti from 'canvas-confetti'
import jquery from 'jquery'
const roots = { confetti: { confetti }, jquery: { jquery }, browser: window }
const held = []
const worker = new Worker('/worker.js')
document.querySelector('button').onclick = () => worker.postMessage({ press: true })
worker.onmessage = async ({ data: { at, root, path, inputs, on } }) => {
  if (at === undefined) return void (window.done = root)
  try {
    const names = path.split('.')
    let of = on === undefined ? roots[root] : held[on]
    for (const name of names.slice(0, -1)) of = of[name]
    const last = names.at(-1)
    const got = await (typeof of[last] === 'function' ? of[last](...inputs) : of[last])
    const plain = got === null || typeof got !== 'object'
    worker.postMessage({ at, value: plain ? got : { held: held.push(got) - 1 } })
  } catch (error) { worker.postMessage({ at, error: String(error) }) }
}`;
const worker = `
const waiting = []
const call = (root, path, inputs = [], on) => new Promise((go) => postMessage({ at: waiting.push(go) - 1, root, path, inputs, on }))
onmessage = async ({ data }) => {
  if (!data.press) return waiting[data.at](data.error ?? data.value)
  const seen = {}
  seen.copy = await call('browser', 'navigator.clipboard.writeText', ['from Lidra'])
  seen.read = await call('browser', 'navigator.clipboard.readText')
  seen.full = await call('browser', 'document.documentElement.requestFullscreen')
  seen.stored = await call('browser', 'localStorage.setItem', ['a', 'b']) ?? await call('browser', 'localStorage.getItem', ['a'])
  const found = await call('jquery', 'jquery', ['h1'])
  seen.words = await call('', 'text', [], found.held)
  seen.confetti = typeof (await Promise.race([call('confetti', 'confetti', [{ particleCount: 40 }]), new Promise((go) => setTimeout(go, 300, 'still falling'))]))
  seen.missing = await call('browser', 'navigator.nothing.here')
  const from = performance.now()
  for (let i = 0; i < 2000; i++) await call('browser', 'document.title')
  seen.each = Math.round((performance.now() - from) / 2) + ' µs'
  postMessage({ root: seen })
}`;
const code = execFileSync(esbuild, ['--bundle', '--minify', '--format=iife'], { cwd: folder, input: onPage });
const parts = {
  '/': ['text/html', '<!doctype html><title>t</title><h1>Orders</h1><button>Go</button><script src="/page.js"></script>'],
  '/page.js': ['text/javascript', code],
  '/worker.js': ['text/javascript', worker],
};
const server = createServer((ask, reply) => {
  const [kind, body] = parts[ask.url] ?? ['text/plain', ''];
  reply.setHeader('content-type', kind).end(body);
}).listen(0);
const browser = await chromium.launch();
const context = await browser.newContext({ permissions: ['clipboard-read', 'clipboard-write'] });
const page = await context.newPage();
await page.goto(`http://localhost:${server.address().port}/`);
await page.click('button');
await page.waitForFunction('window.done', null, { timeout: 20000 });
console.log(await page.evaluate('window.done'), 'canvases on the page:', await page.locator('canvas').count());
await browser.close();
server.close();
