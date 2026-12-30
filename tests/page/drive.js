// Starts a program that Lidra built, opens its page in Chromium, and runs a test on it:
// node drive.js PROGRAM TEST [WORDS...]. The test is the body of a function. A program that is
// a folder is a page of its own, which only a web host gives out.
const { chromium } = require('playwright');
const { spawn } = require('child_process');
const assert = require('assert');
const crypto = require('crypto');
const fs = require('fs');
const http = require('http');
const net = require('net');
const path = require('path');

const [, , program, test, ...words] = process.argv;
const folder = path.dirname(program);
const wait = (ms) => new Promise((go) => setTimeout(go, ms));

/** Asks until it is so, or five seconds have passed. */
async function until(ask, what, most = 5000) {
  const end = Date.now() + most;
  let last;
  for (;;) {
    try {
      last = await ask();
      if (last) return last;
    } catch (why) {
      last = why;
    }
    if (Date.now() > end) throw new Error(`this never came: ${what || ask} (last: ${last})`);
    await wait(15);
  }
}

/** Starts the program, and gives what it says as it says it. A program that Lidra builds
    first has five minutes for that, which a busy machine can need. */
function start(env = {}) {
  const app = { out: '', err: '', code: undefined };
  // The page is what is tried here, also on a machine with a desktop.
  // Windows needs more than a path to start anything.
  const system = process.platform === 'win32' ? { ...process.env, BROWSER: path.join(folder, 'opens.exe') } : { PATH: `${folder}:/nowhere` };
  app.child = spawn(program, words, { cwd: folder, env: { ...system, LIDRA_ON: 'page', ...env }, stdio: ['ignore', 'pipe', 'pipe'] });
  app.child.stdout.on('data', (some) => (app.out += some));
  app.child.stderr.on('data', (some) => (app.err += some));
  app.ended = new Promise((go) => app.child.on('close', (code) => go((app.code = code))));
  app.address = until(() => (app.out.match(/ at (http:\S+)/) || [])[1], 'the address', 300000).catch((why) => {
    throw new Error(`${why.message}\n${app.out}\n${app.err}`);
  });
  app.address.catch(() => {});
  return app;
}

const alone = fs.statSync(program).isDirectory();
const KINDS = { html: 'text/html', js: 'text/javascript', css: 'text/css', wasm: 'application/wasm', png: 'image/png', jpg: 'image/jpeg', wav: 'audio/wav', webm: 'video/webm', ttf: 'font/ttf', vtt: 'text/vtt' };

/** Gives out the files of a page, as any web host would, and what the page says. */
function give() {
  const app = { out: 'Showing it\n', err: '', asked: [] };
  app.host = http.createServer((asks, to) => {
    const file = path.join(program, decodeURI(new URL(asks.url, 'http://x').pathname).replace(/^\/$/, '/index.html'));
    app.asked.push(asks.url);
    if (!fs.existsSync(file)) return to.writeHead(404).end();
    const whole = fs.readFileSync(file), [, from, end] = /bytes=(\d+)-(\d*)/.exec(asks.headers.range || '') || [];
    const last = end ? Math.min(Number(end), whole.length - 1) : whole.length - 1;
    to.writeHead(from ? 206 : 200, { 'content-type': KINDS[path.extname(file).slice(1)], 'accept-ranges': 'bytes', ...(from && { 'content-range': `bytes ${from}-${last}/${whole.length}` }) });
    to.end(from ? whole.subarray(Number(from), last + 1) : whole);
  });
  app.address = new Promise((go) => app.host.listen(0, '127.0.0.1', () => go(`http://127.0.0.1:${app.host.address().port}/#`)));
  app.child = { kill: () => app.host.close(), stdin: null };
  return app;
}

/** What a page shows, as a screen reader would say it. */
const reading = () => {
  const lines = [];
  const said = (label, value) => lines.push(value === '' ? `${label}:` : `${label}: ${value}`);
  const words = (node) => node.textContent.trim();
  const name = (node) => node.getAttribute('aria-label') || words(node);
  const walk = (node) => {
    if (node.nodeType !== 1 || node.matches('[data-own], [data-leaving]')) return;
    const floats = node.matches('[popover]');
    if (!floats && getComputedStyle(node).display === 'none') return;
    const role = node.getAttribute('role');
    if (node.matches('h1, h2, [role=tooltip], [role=alert]')) return void (words(node) && lines.push(words(node)));
    if (role === 'tab') return void lines.push(node.getAttribute('aria-selected') === 'true' ? `${words(node)}: chosen` : words(node));
    if (role === 'switch') return void said(name(node), node.getAttribute('aria-checked') === 'true' ? 'on' : 'off');
    if (node.matches('button')) return void (node.hasAttribute('aria-pressed') ? said(name(node), node.getAttribute('aria-pressed') === 'true' ? 'on' : 'off') : lines.push(name(node)));
    if (node.matches('label')) {
      const label = words(node.querySelector('span')), bar = node.querySelector('progress');
      if (bar) return void lines.push(bar.position < 0 ? label : `${label}: ${Math.round(bar.position * 100)}%`);
      const { type, value } = node.querySelector('input, textarea, select');
      return void said(label, type === 'password' && value ? 'hidden' : value);
    }
    if (node.matches('dl')) return void said(words(node.querySelector('dt')), words(node.querySelector('dd')));
    if (node.matches('.k-Picture')) return void lines.push(node.alt || words(node));
    if (node.matches('li')) return void lines.push(name(node));
    if (node.matches('p')) {
      lines.push(words(node));
      return void node.querySelectorAll('a').forEach((link) => lines.push(words(link)));
    }
    if (node.matches('video')) return void said(name(node), node.paused ? 'stopped' : 'playing');
    if (node.matches('iframe')) return void lines.push(node.title);
    if (node.matches('audio')) return;
    if (node.hasAttribute('aria-label')) lines.push(name(node));
    [...node.children].forEach(walk);
  };
  walk(document.body);
  return lines;
};

/** A line to the program with no browser, that says what it is told to. */
async function raw(address, { key, host, origin } = {}) {
  const to = new URL(address);
  const line = net.connect(to.port, '127.0.0.1');
  const it = { heard: '', head: '', open: true, line };
  let held = Buffer.alloc(0);
  line.on('close', () => (it.open = false));
  line.on('error', () => (it.open = false));
  line.on('data', (some) => {
    held = Buffer.concat([held, some]);
    if (!it.head) {
      const end = held.indexOf('\r\n\r\n');
      if (end < 0) return;
      it.head = held.subarray(0, end).toString();
      held = held.subarray(end + 4);
    }
    while (held.length >= 2) {
      let size = held[1] & 127, from = 2;
      if (size === 126) (size = held.readUInt16BE(2)), (from = 4);
      if (size === 127) (size = Number(held.readBigUInt64BE(2))), (from = 10);
      if (held.length < from + size) return;
      if ((held[0] & 15) === 1) it.heard += held.subarray(from, from + size).toString() + '\n';
      held = held.subarray(from + size);
    }
  });
  it.say = (what) => {
    const data = Buffer.from(typeof what === 'string' ? what : JSON.stringify(what)), mix = crypto.randomBytes(4);
    const head = data.length < 126 ? Buffer.from([129, 128 | data.length]) : Buffer.from([129, 254, data.length >> 8, data.length & 255]);
    line.write(Buffer.concat([head, mix, data.map((one, at) => one ^ mix[at & 3])]));
  };
  line.write(`GET /line HTTP/1.1\r\nHost: ${host || to.host}\r\n${origin === null ? '' : `Origin: ${origin || to.origin}\r\n`}Upgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: ${crypto.randomBytes(16).toString('base64')}\r\n\r\n`);
  await until(() => it.head || !it.open, 'an answer');
  if (it.open && key !== null) it.say(key || to.hash.slice(1).split('/')[0]);
  return it;
}

(async () => {
  const app = alone ? give() : start();
  // The small Chromium for tests has no camera, so a test that says this gets the whole one,
  // with a camera that is made up.
  const whole = fs.readFileSync(test, 'utf8').includes('// needs a camera');
  const browser = await chromium.launch(whole ? { channel: 'chromium', args: ['--use-fake-device-for-media-stream'] } : {});
  /** Opens the program's page, and waits until it shows something. */
  const open = async (address, options) => {
    const page = await (await browser.newContext({ viewport: { width: 800, height: 600 }, ...options })).newPage();
    page.messages = [];
    page.sent = [];
    page.troubles = [];
    page.on('websocket', (line) => {
      line.on('framereceived', ({ payload }) => String(payload).startsWith('[') && page.messages.push(JSON.parse(payload)));
      line.on('framesent', ({ payload }) => String(payload).startsWith('{') && page.sent.push(JSON.parse(payload).what));
    });
    if (alone) {
      page.on('console', (said) => (app[said.type() === 'error' ? 'err' : 'out'] += `${said.text()}\n`));
      await page.exposeFunction('told', (words) => void (words[0] === '[' && page.messages.push(JSON.parse(words))));
      await page.exposeFunction('asked', (words) => void (words[0] !== '!' && page.sent.push(JSON.parse(words).what)));
      await page.addInitScript(() => {
        window.Worker = class extends Worker {
          constructor(...given) {
            super(...given);
            this.addEventListener('message', ({ data }) => data?.show && window.told(data.show));
          }
          postMessage(...words) {
            super.postMessage(...words);
            // A library's own workers may be sent anything.
            if (typeof words[0] === 'string') window.asked(words[0]);
          }
        };
      });
    }
    page.on('pageerror', (why) => page.troubles.push(String(why)));
    await page.goto(address || (await app.address));
    await until(() => page.evaluate(() => document.querySelector('[data-kind], #ended')), 'something on the page');
    page.read = () => page.evaluate(reading);
    /** Waits until the page shows these lines among the others. */
    page.shows = async (...lines) => {
      let last;
      await until(async () => (last = await page.read()) && lines.every((line) => last.includes(line)), 'lines').catch(() => {
        throw new Error(`the page does not show ${JSON.stringify(lines)}, but ${JSON.stringify(last)}`);
      });
    };
    /** Presses what has this name. A drawing's parts come only once its room is known. */
    page.press = async (name) => {
      const press = (sure) => page.evaluate(([name, sure]) => {
        const named = (node) => (node.getAttribute('aria-label') || node.textContent.trim()) === name;
        const found = [...document.querySelectorAll('button, a, [role=switch]')].filter((node) => !node.closest('[data-own], [data-leaving]') && named(node));
        if (found.length !== 1 && sure) throw new Error(`${found.length} things are called ${name}`);
        if (found.length === 1) found[0].click();
        return found.length === 1;
      }, [name, sure]);
      await until(() => press(false), 'what to press').catch(() => press(true));
    };
    /** Asks something of the innermost element with this name or these words. */
    page.of = (name, ask, given) => page.evaluate(([name, ask, given]) => {
      const named = [...document.querySelectorAll('.e')].filter((node) => !node.closest('[data-leaving]') && (node.getAttribute('aria-label') || node.textContent.trim()) === name);
      if (!named.length) throw new Error(`nothing is called ${name}`);
      return new Function('node', 'given', `return (${ask})(node, given)`)(named.at(-1), given);
    }, [name, String(ask), given]);
    page.look = (name, ...names) => page.of(name, (node, names) => {
      const style = getComputedStyle(node);
      return names.length === 1 ? style[names[0]] : names.map((name) => style[name]);
    }, names);
    page.box = (name) => page.of(name, (node) => {
      const { left, top, right, bottom, width, height } = node.getBoundingClientRect();
      return { left, top, right, bottom, width, height };
    });
    page.style = (find, ...names) => page.evaluate(([find, names]) => {
      const style = getComputedStyle(document.querySelector(find));
      return names.length === 1 ? style[names[0]] : names.map((name) => style[name]);
    }, [find, names]);
    return page;
  };
  let code = 0;
  let page;
  try {
    const run = new (async () => {}).constructor('app', 'browser', 'open', 'raw', 'until', 'wait', 'assert', 'fs', 'folder', 'start', 'require', fs.readFileSync(test, 'utf8'));
    page = await run(app, browser, open, raw, until, wait, assert, fs, folder, start, require);
  } catch (why) {
    console.error(why.stack, `\nThe program said: ${app.out}${app.err}`);
    code = 1;
  }
  app.child.kill('SIGKILL');
  await browser.close();
  process.exit(code);
})();
