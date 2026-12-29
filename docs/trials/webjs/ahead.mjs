// Compiles JavaScript packages to WebAssembly ahead of time, with no engine, and compares many calls of each with Node.
// Needs Node 24: Node 22 itself now and then crashes as it runs these files.
// Run `porf native` once first: it fetches a header for web addresses that the C needs.
// node ahead.mjs <a folder with the packages and porffor 0.0.0-alpha.29 in node_modules> <esbuild> [names]
import { execFile, execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync, statSync } from 'node:fs';
import { homedir, tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import process from 'node:process';
import { fileURLToPath } from 'node:url';
import { promisify } from 'node:util';
import { gzipSync } from 'node:zlib';

const [folder, esbuild] = process.argv.slice(2);
const wasm = join(dirname(fileURLToPath(import.meta.url)), '../../../src/wasm');
const work = mkdtempSync(join(tmpdir(), 'ahead-'));

// What is called of each package, as `it`.
const calls = {
  slugify: ["it('Hello World ä',{lower:true})","it('a b c','_')","it('Ünïcode & more!',{strict:true})","it('x*y',{remove:/[*]/g})","it('  trim  me ')","it('ŁÓDŹ')","it('a.b',{replacement:'-'})","it('Привет')"],
  dayjs: ["it('2026-01-31').add(1,'month').format('YYYY-MM-DD')","it('2026-01-31').subtract(3,'day').format('YYYY-MM-DD')","it('2026-01-15').startOf('month').format()","it('2026-03-15').diff('2026-01-15','day')","it('2026-01-15').isBefore('2026-02-01')","it('2026-01-15').year()","it('2026-02-01').daysInMonth()","it('2026-01-15').set('hour',5).format('HH:mm')","it('x').isValid()"],
  lodash: ["it.chunk([1,2,3,4,5],2)","it.groupBy([1.2,1.8,2.1],Math.floor)","it.sortBy([{a:2},{a:1}],['a'])","it.merge({a:{b:1}},{a:{c:2}})","it.camelCase('foo bar-baz')","it.cloneDeep({a:[1,{b:2}]})","it.isEqual({a:[1]},{a:[1]})","it.get({a:{b:[5]}},'a.b[0]')","it.template('hi <%= n %>')({n:1})","it.uniqBy([{x:1},{x:1}],'x')","it([1,2,3]).map(x=>x*2).filter(x=>x>2).value()","it.orderBy([{a:1,b:2},{a:1,b:3}],['a','b'],['asc','desc'])","it.padStart('5',3,'0')","it.range(0,10,3)"],
  marked: ["it.parse('# hi\\n\\n- a\\n- b')","it.parse('**b** _i_ `c`')","it.parse('|a|b|\\n|-|-|\\n|1|2|')","it.parse('[x](http://a.b \"t\")')","it.parse('```js\\nlet a=1<2\\n```')","it.parse('1. a\\n   - b\\n\\n> q')","it.parse('a  \\nb\\n\\n---\\n![i](u)')","it.parse('<b>raw</b> &amp; http://x.y')","it.parseInline('a *b*')"],
  zod: ["it.z.object({a:it.z.string(),b:it.z.number().int()}).parse({a:'x',b:2})","it.z.string().email().safeParse('bad').success","it.z.string().email().safeParse('a@b.co').success","it.z.array(it.z.number()).min(2).safeParse([1]).error.issues","it.z.union([it.z.string(),it.z.number()]).parse(5)","it.z.enum(['a','b']).safeParse('c').success","it.z.object({a:it.z.string().default('d')}).parse({})","it.z.coerce.number().parse('42')","it.z.string().transform(s=>s.length).parse('abcd')","it.z.object({a:it.z.number().optional()}).strict().safeParse({z:1}).error.issues"],
  'decimal.js': ["new it.Decimal('0.1').plus('0.2').toString()","new it.Decimal(2).sqrt().toString()","new it.Decimal('123.456').toFixed(1)","new it.Decimal(10).pow(30).toString()","new it.Decimal(1).div(3).toString()","new it.Decimal('1e-7').toNumber()","it.Decimal.max(1,3,2).toString()","new it.Decimal('2.5').ln().toString()","new it.Decimal(5).cmp(6)"],
  'date-fns': ["it.format(new Date(2026,0,31),'yyyy-MM-dd EEEE')","it.addMonths(new Date(2026,0,31),1).toISOString()","it.differenceInDays(new Date(2026,2,1),new Date(2026,0,1))","it.parse('31/01/2026','dd/MM/yyyy',new Date(0)).toISOString()","it.formatDistance(new Date(2026,0,1),new Date(2026,0,4))","it.isWeekend(new Date(2026,0,31))","it.startOfWeek(new Date(2026,0,31)).toISOString()","it.parseISO('2026-02-03').toISOString()","it.eachDayOfInterval({start:new Date(2026,0,1),end:new Date(2026,0,3)}).length"],
  validator: ["it.isEmail('a@b.co')","it.isEmail('bad@')","it.isURL('https://x.y/z?a=1')","it.isUUID('123e4567-e89b-12d3-a456-426614174000')","it.isCreditCard('4111111111111111')","it.escape('<a>')","it.isIBAN('GB82WEST12345698765432')","it.isStrongPassword('aB3$efgh')","it.isIP('::1')","it.trim('  a ')","it.isISO8601('2026-02-30',{strict:true})","it.normalizeEmail('A.B@gmail.com')"],
  yaml: ["it.parse('a: [1, 2]\\nb: {c: yes}')","it.stringify({a:[1,{b:2}],c:'x: y'})","it.parse('- &x 1\\n- *x')","it.parse('a: |\\n  l1\\n  l2\\n')","it.parse('d: 2026-01-01\\nn: null\\nf: 1.5')","it.parseAllDocuments('a: 1\\n---\\nb: 2').length","(()=>{const d=it.parseDocument('a: 1 # c\\nb: 2');d.set('b',3);return String(d)})()","it.parse('a: [')"],
  papaparse: ["it.parse('a,b\\n1,2\\n3,4',{header:true}).data","it.parse('\"x,1\",2').data","it.unparse([{a:1,b:'x,y'}])","it.parse('a;b\\n1;2').meta.delimiter","it.parse('a\\n1.5',{header:true,dynamicTyping:true}).data","it.parse('a,b\\n1').errors.length","it.unparse([[1,2],[3,4]],{delimiter:';'})"],
  uuid: ["it.validate('123e4567-e89b-12d3-a456-426614174000')","it.v5('hello','6ba7b810-9dad-11d1-80b4-00c04fd430c8')","it.v3('hello','6ba7b810-9dad-11d1-80b4-00c04fd430c8')","it.version('123e4567-e89b-12d3-a456-426614174000')","it.v4().length","it.parse('123e4567-e89b-12d3-a456-426614174000').length"],
  'highlight.js': ["it.highlight('let a = 1 // x',{language:'javascript'}).value","it.highlight('def f(x): return \"a\"',{language:'python'}).value","it.highlight('<a href=\"x\">y</a>',{language:'xml'}).value","it.highlightAuto('SELECT * FROM t WHERE a=1',['sql','css']).language","it.highlight('.a{color:red}',{language:'css'}).value","it.listLanguages().length"],
  katex: ["it.renderToString('x^2')","it.renderToString('\\\\frac{a}{b}').length","it.renderToString('\\\\sqrt{x+1}',{displayMode:true})","it.renderToString('\\\\sum_{i=0}^n i')","it.renderToString('\\\\bad',{throwOnError:false})"],
  mathjs: ["it.evaluate('2+3*4')","it.evaluate('sqrt(16) + 2^3')","it.derivative('x^2+3x','x').toString()","it.simplify('2x+3x').toString()","it.inv([[1,2],[3,4]])","it.evaluate('5 cm to mm').toString()","it.det([[1,2],[3,4]])","it.format(it.bignumber('0.1').plus('0.2'))"],
  'crypto-js': ["it.SHA256('a').toString()","it.MD5('a').toString()","it.HmacSHA1('a','k').toString()","it.enc.Base64.stringify(it.enc.Utf8.parse('hello'))","it.AES.decrypt(it.AES.encrypt('msg','pw').toString(),'pw').toString(it.enc.Utf8)","it.SHA512('abc').toString()"],
  d3: ["it.scaleLinear([0,10],[0,100])(5)","it.extent([3,1,2])","it.line()([[0,0],[1,2]])","it.format(',.2f')(1234.5)","it.csvParse('a,b\\n1,2')","it.interpolateRgb('red','blue')(0.5)","it.scaleTime([new Date(2026,0,1),new Date(2026,0,11)],[0,10])(new Date(2026,0,6))","it.bin()([1,2,2,3]).length","it.hierarchy({n:1,children:[{n:2}]}).sum(d=>d.n).value"],
};
const whole = { slugify: 1, dayjs: 1, lodash: 1, validator: 1, papaparse: 1, 'highlight.js': 1, katex: 1, 'crypto-js': 1 };
const programs = {
  loop: `let sum = 0; for (let i = 0; i < 20000000; i++) sum = (sum + i * 7) % 1000003; console.log(sum)`,
  // Memory is given back only between the 200 calls of `turn` made below. Without that, 64 MB are full after a few.
  memory: `const keep = []; globalThis.turn = turn; function turn() { const all = []; for (let i = 0; i < 20000; i++) all.push({ n: i, t: 'x' + i }); keep.push(all.filter((it) => it.n % 5000 === 0)); if (keep.length === 200) console.log(keep.length, keep.flat().map((it) => it.t).join('').length) } turn()`,
};
for (const [name, each] of Object.entries(calls)) {
  const from = name === 'marked' ? '{ marked as it }' : whole[name] ? 'it' : '* as it';
  programs[name] = `import ${from} from '${name}'; const say = (at, call) => { let got; try { got = JSON.stringify(call()) } catch { got = 'an error' } console.log(at + ' ' + got) };
${each.map((call, at) => `say(${at}, () => ${call})`).join(';\n')}`;
}

writeFileSync(join(work, 'setjmp.h'), '#include "host.h"\n');
// What Porffor's C takes for granted, and WASI does not have.
writeFileSync(join(work, 'wasi.h'), `
#include <sys/mman.h>
#include "host.h"
#define _setjmp setjmp
#define _longjmp longjmp
#define tzset() ((void)0)
#define EHOSTDOWN 1001
#define ENODATA 1002
#define ESHUTDOWN 1003
#define ESOCKTNOSUPPORT 1004
struct winsize { unsigned short ws_row, ws_col, ws_xpixel, ws_ypixel; };
#define TIOCGWINSZ 1
#define getppid() 1
#define getuid() 0
#define getgid() 0
#define geteuid() 0
#define getegid() 0
#define madvise(...) 0
#undef MAP_NORESERVE
#define umask(...) 0
static int lidra_between;
`);
writeFileSync(join(work, 'run.mjs'), `
import { WASI } from 'node:wasi'; import { readFileSync } from 'node:fs';
const wasi = new WASI({ version: 'preview1', args: ['x'], env: {} });
const program = await WebAssembly.compile(readFileSync(process.argv[2]));
const env = {};
for (const { module, name } of WebAssembly.Module.imports(program)) if (module === 'env') env[name] = () => { throw new Error('missing ' + name); };
wasi.start(await WebAssembly.instantiate(program, { env, wasi_snapshot_preview1: wasi.wasiImport }));
`);
const flags = ['--target=wasm32-wasi', '-w', '-Oz', `-I${work}`, `-I${wasm}`, `-I${homedir()}/.cache/porffor/deps/ada-4.0.0`, '-DLIDRA_ALONE', '-mexception-handling', '-mllvm', '-wasm-enable-sjlj',
  ...['SIGNAL', 'MMAN', 'PROCESS_CLOCKS', 'GETPID'].map((it) => `-D_WASI_EMULATED_${it}`)];
const jump = join(work, 'setjmp.o');
execFileSync('clang', [...flags, '-O0', '-c', join(wasm, 'setjmp.c'), '-o', jump]);

const run = promisify(execFile);
// Into a file, since Node loses some of what a WASI program prints to a pipe.
const said = async (to, ...given) => {
  await run('sh', ['-c', '"$@" > "$0"', to, process.execPath, '--no-warnings', ...given], { env: { ...process.env, TZ: 'UTC' } }).catch(() => {});
  return readFileSync(to, 'utf8').trim().split('\n');
};
// Porffor brings Node's own parts along, sockets included, where a library names one of these.
const standIn = `var lidraCrypto = { getRandomValues(to) { for (let at = 0; at < to.length; at++) to[at] = Math.random() * 256; return to } };`;
const instead = ['crypto', 'globalThis.crypto', 'global.crypto', 'self.crypto', 'window.crypto'].map((it) => `--define:${it}=lidraCrypto`);

async function one(name) {
  const at = (kind) => join(work, `${name}.${kind}`);
  writeFileSync(at('in.js'), programs[name]);
  if (name === 'memory') writeFileSync(at('js'), programs[name]);
  else await run(esbuild, [at('in.js'), '--bundle', '--format=iife', `--banner:js=${standIn}`, ...instead, `--outfile=${at('js')}`], { env: { ...process.env, NODE_PATH: join(folder, 'node_modules') } });
  await run(join(folder, 'node_modules/.bin/porf'), ['c', at('js'), '-o', at('c')], { maxBuffer: 1e9 });
  let c = readFileSync(at('c'), 'utf8').replace('static void porf_gc_collect(int minor) {', '$& if (!lidra_between) return;');
  const turn = name === 'memory' && /^PORF_CC jsval (p_main_turn)\(jsval, jsval\);/m.exec(c)[1];
  const last = c.lastIndexOf('  porf_start();') + '  porf_start();'.length;
  if (turn) c = `${c.slice(0, last)}
  for (int k = 1; k < 200; k++) { ${turn}((jsval){0, 0}, (jsval){0, 0}); if (k % 4 == 0) { lidra_between = 1; porf_gc_collect(0); lidra_between = 0; } }${c.slice(last)}`;
  writeFileSync(at('c'), c);
  await run('clang', [...flags, '-include', join(work, 'wasi.h'), '-c', at('c'), '-o', at('o')]);
  await run('clang', ['--target=wasm32-wasi', at('o'), jump, '-o', at('wasm'), '-lm',
    '-Wl,-z,stack-size=8388608,--stack-first,--strip-debug,--gc-sections,--allow-undefined',
    ...['signal', 'mman', 'process-clocks', 'getpid'].map((it) => `-lwasi-emulated-${it}`)]);
  const got = await said(at('got'), join(work, 'run.mjs'), at('wasm'));
  const wanted = turn ? ['200 3800'] : await said(at('wanted'), at('js'));
  const wrong = wanted.filter((line, on) => line !== got[on]).map((line) => `${line.slice(0, 40)} but got ${got.find((other) => other.split(' ')[0] === line.split(' ')[0])?.slice(0, 40)}`);
  const size = (bytes) => `${(bytes / 1e6).toFixed(1)} MB`;
  console.log(name, `${wanted.length - wrong.length} of ${wanted.length} right,`, size(statSync(at('wasm')).size), `(${size(gzipSync(readFileSync(at('wasm'))).length)} compressed)`, ...wrong);
}

const left = process.argv.length > 4 ? process.argv.slice(4) : Object.keys(programs);
await Promise.all(Array.from({ length: 4 }, async () => {
  for (let name; (name = left.shift()); ) await one(name).catch((error) => console.log(name, 'not built:', String(error.stderr || error).slice(0, 300)));
}));
