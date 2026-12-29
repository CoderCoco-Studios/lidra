// Puts the JavaScript libraries of a program into one file that Porffor can compile, and
// starts them once they are compiled: docs/intent/webjs/webjs-design.md
import { spawnSync } from 'node:child_process';
import { appendFileSync, closeSync, openSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import process from 'node:process';
import { pathToFileURL } from 'node:url';
import { WASI } from 'node:wasi';
import { needs } from './needs.mjs';

const [, , job, ...given] = process.argv;

/** What Porffor would bring Node's own code for, though a `.wasm` file has nothing of it, or
    has it from `before.js`. A library that asks for one of these gets an error with its name. */
const away = ['process', 'process.send', 'process.channel', 'process.connected', 'process.disconnect', 'process.stdin', 'Buffer', 'global', 'navigator', 'URL', 'URLSearchParams', 'Headers', 'Request', 'Response', 'FormData', 'fetch', 'CryptoKey', 'MessageChannel', 'CompressionStream', 'DecompressionStream',
  'atob', 'btoa', 'queueMicrotask', 'crypto', 'setTimeout', 'setInterval', 'setImmediate', 'clearTimeout', 'clearInterval', 'clearImmediate'];

const jobs = {
  /** Makes one file of Porffor's compiler, which then runs in any Node that Lidra knows. */
  async compiler(esbuild, from, to) {
    const { build } = await import(pathToFileURL(join(esbuild, 'node_modules/esbuild/lib/main.js')));
    appendFileSync(join(from, 'runtime/node/sources.js'), `\nfor (const name of ${JSON.stringify(away)}) delete globals[name];\n`);
    await build({ entryPoints: [join(from, 'runtime/index.js')], bundle: true, platform: 'node', format: 'esm', minifyWhitespace: true, logLevel: 'silent', outfile: to });
  },

  // @spec WEBJS-040
  /** Puts libraries together in `libraries.mjs`, or says in `lacks.txt` what one needs. */
  async together(esbuild, home, ...names) {
    const { build } = await import(pathToFileURL(join(esbuild, 'node_modules/esbuild/lib/main.js')));
    const loads = names.map((name) => `${JSON.stringify(name)}: () => import(${JSON.stringify(name)}),`);
    try {
      await build({
        stdin: { contents: `const load = {\n${loads.join('\n')}\n};\n${readFileSync('runs.mjs', 'utf8')}`, resolveDir: home, sourcefile: 'packages.mjs' },
        banner: { js: readFileSync('before.js', 'utf8') },
        bundle: true,
        platform: 'browser',
        format: 'esm',
        target: 'esnext',
        charset: 'utf8',
        minifyWhitespace: true,
        // Errors go by the names of their classes.
        keepNames: true,
        define: { 'process.env.NODE_ENV': '"production"', self: 'globalThis', console: 'lidraConsole' },
        logLevel: 'silent',
        outfile: 'libraries.mjs',
      });
    } catch (why) {
      const what = needs(why, 'a .wasm file');
      if (!what) throw why;
      writeFileSync('lacks.txt', what);
    }
  },

  // @spec WEBJS-040
  /** Starts compiled libraries, and says what they say of that in `lacks.txt`. */
  starts() {
    // Into a file, since Node loses some of what such a program prints to a pipe. Without the flag
    // Node 22 now and then ends with a fault of its own, as it collects memory in a quick call.
    const said = openSync('said.txt', 'w');
    const { status, error } = spawnSync(process.execPath, ['--no-warnings', '--no-turbo-fast-api-calls', process.argv[1], 'run'], { stdio: ['ignore', said, 'inherit'], timeout: 20000 });
    closeSync(said);
    const line = readFileSync('said.txt', 'utf8');
    writeFileSync('lacks.txt', status === 0 && line ? line : error?.code === 'ETIMEDOUT' ? 'cannot start in a .wasm file: it does not come to an end' : 'cannot start in a .wasm file: it ends the program');
  },

  async run() {
    const wasi = new WASI({ version: 'preview1', args: ['starts'], returnOnExit: true });
    const { instance } = await WebAssembly.instantiate(readFileSync('starts.wasm'), wasi.getImportObject());
    process.exitCode = wasi.start(instance);
  },
};
await jobs[job](...given);
