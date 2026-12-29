// Puts the JavaScript libraries of a program into one file for a web page, and finds out
// which do not fit one: docs/intent/webjs/webjs-design.md
import { spawnSync } from 'node:child_process';
import { readFileSync, realpathSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import process from 'node:process';
import { pathToFileURL } from 'node:url';
import { needs } from './needs.mjs';

const [, , folder, home, access, ...libraries] = process.argv;
const lacks = {};
/** Whether they run on the page itself, which is not here to try them. */
const onPage = access === '["Browser"]';

/** Whether each library starts where only what a page's worker has is there. */
async function tried() {
  (await import('./as_page.mjs')).asPage(false);
  const { loading, why } = await import('./libraries.js');
  for (const library of JSON.parse(access)) {
    if (!(await loading(library))) lacks[library] = why(library);
    else lacks[library] = '';
    writeFileSync(1, `${JSON.stringify([library, lacks[library]])}\n`);
  }
  process.exit();
}

/** What esbuild calls to keep a name that it changed, written where it is called: a library
    may hand the text of a function to a worker, which has nothing else of this file. */
const NAMED = '((it,name)=>Object.defineProperty(it,"name",{value:name,configurable:true}))(';

async function together(names, write) {
  const { build } = await import(pathToFileURL(join(folder, 'node_modules/esbuild/lib/main.js')));
  const loads = names.map((name) => `${JSON.stringify(name)}: () => import(${JSON.stringify(name)}),`);
  const { outputFiles: [made] } = await build({
    // Named as a module of Node's, so that names come out of a package as they do there.
    stdin: { contents: `export const access = ${access};\nexport const load = {\n${loads.join('\n')}\n};\n`, resolveDir: home, sourcefile: 'packages.mjs' },
    bundle: true,
    platform: 'browser',
    format: 'esm',
    target: 'esnext',
    charset: 'utf8',
    minifyWhitespace: true,
    minifySyntax: true,
    // Errors go by the names of their classes.
    keepNames: true,
    define: { 'process.env.NODE_ENV': '"production"' },
    logLevel: 'silent',
    write: false,
    outfile: 'packages.js',
  });
  if (write) writeFileSync('packages.js', made.text.replace(/\b__name\(/g, () => NAMED));
}

// @spec WEBJS-001, WEBJS-003
async function made() {
  await Promise.all(libraries.map(async (library) => {
    try {
      await together([library], false);
    } catch (why) {
      lacks[library] = needs(why, 'a page');
      if (!lacks[library]) throw why;
    }
  }));
  for (;;) {
    const fits = libraries.filter((library) => !lacks[library]);
    await together(fits, true);
    if (onPage) break;
    // What a library does as it starts is held back as in a program.
    const flag = ['--permission', '--experimental-permission'].find((name) => process.allowedNodeEnvironmentFlags.has(name));
    const here = realpathSync('.');
    const { stdout, error } = spawnSync(process.execPath, ['--no-warnings', ...(flag ? [flag, `--allow-fs-read=${here}/*`] : []), join(here, 'fits.mjs'), here, '--load', JSON.stringify(fits)], { encoding: 'utf8', timeout: 20000, maxBuffer: 1 << 28 });
    const said = new Map(stdout.split('\n').flatMap((line) => {
      try {
        const [library, why] = JSON.parse(line);
        return [[library, why]];
      } catch {
        return [];
      }
    }));
    const troubled = fits.filter((library) => said.get(library) !== '');
    if (!troubled.length) break;
    // One that never ends its start keeps those after it from theirs.
    const stuck = troubled.find((library) => !said.has(library));
    for (const library of troubled) {
      if (said.has(library)) lacks[library] = said.get(library);
      else if (library === stuck) lacks[library] = error?.code === 'ETIMEDOUT' ? 'cannot start in a page: it does not come to an end' : 'cannot start in a page: it ends the program';
    }
  }
  writeFileSync('lacks.txt', Object.entries(lacks).map(([library, what]) => `${library}\t${what}\n`).join(''));
}

if (home === '--load') await tried();
else await made();
