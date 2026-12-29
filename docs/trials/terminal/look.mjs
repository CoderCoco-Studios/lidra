// Runs app.py in two terminals, xterm.js and tmux, narrows and widens the window
// while it runs, and counts what is left. npm i @xterm/headless node-pty
import { execFileSync as run } from 'node:child_process';
import pty from 'node-pty';
import xterm from '@xterm/headless';
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
const SIZES = [[100, 30], [60, 30], [44, 20], [100, 30]];
const told = (lines) => {
  const each = lines.filter((line) => /^row-\d{3}/.test(line)).map((line) => line.slice(0, 7));
  const left = lines.filter((line) => /[─╭╰│]|Answering/.test(line)).length;
  return `finished rows kept ${new Set(each).size} of 30, shown twice ${each.length - new Set(each).size}, stray lines left ${left}`;
};
for (const how of ['above', 'careful', 'whole']) {
  for (const resize of [false, true]) {
    const sizes = resize ? SIZES : [SIZES[0]];
    const term = new xterm.Terminal({ cols: 100, rows: 30, scrollback: 5000, allowProposedApi: true });
    const child = pty.spawn('python3', ['app.py', how], { cols: 100, rows: 30 });
    let bytes = 0;
    child.onData((data) => { bytes += Buffer.byteLength(data); term.write(data); });
    for (const [cols, rows] of sizes) { term.resize(cols, rows); child.resize(cols, rows); await wait(700); }
    await wait(3500);
    const lines = [];
    for (let at = 0; at < term.buffer.active.length; at++) lines.push(term.buffer.active.getLine(at).translateToString(true));
    console.log(`xterm.js  ${how.padEnd(8)} ${resize ? 'resized' : 'still  '}  ${told(lines)}, ${bytes} bytes`);
    run('tmux', ['-L', 'trial', 'new-session', '-d', '-s', 'a', '-x', '100', '-y', '30', `python3 app.py ${how}; sleep 30`]);
    for (const [cols, rows] of sizes) { run('tmux', ['-L', 'trial', 'resize-window', '-t', 'a', '-x', cols, '-y', rows]); await wait(700); }
    await wait(3500);
    const kept = run('tmux', ['-L', 'trial', 'capture-pane', '-p', '-S', '-', '-t', 'a']).toString().split('\n');
    console.log(`tmux 3.4  ${how.padEnd(8)} ${resize ? 'resized' : 'still  '}  ${told(kept)}`);
    run('tmux', ['-L', 'trial', 'kill-server']);
  }
}
process.exit(0);
