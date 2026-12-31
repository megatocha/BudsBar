// Takes the frames of ad.html in several Edge processes at once.
//   node promo/ad/shoot.mjs <page.html> <folder> all             every frame, sixty a second
//   node promo/ad/shoot.mjs <page.html> <folder> 1.5 7 20.25     only these moments
import { spawn } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';

const [page, folder, ...times] = process.argv.slice(2);
const FPS = 60, WORKERS = 5;
const edge = join(process.env['ProgramFiles(x86)'], 'Microsoft/Edge/Application/msedge.exe');
const wait = ms => new Promise(r => setTimeout(r, ms));
mkdirSync(folder, { recursive: true });

async function browser() {
  const profile = mkdtempSync(join(tmpdir(), 'budsbar-ad-'));
  const child = spawn(edge, ['--headless', '--hide-scrollbars', '--remote-debugging-port=0', '--allow-file-access-from-files',
    '--force-color-profile=srgb', '--window-size=1080,1920', `--user-data-dir=${profile}`, 'about:blank'], { stdio: 'ignore' });
  let port;
  for (let i = 0; !port; i++) {
    try { port = readFileSync(join(profile, 'DevToolsActivePort'), 'utf8').split('\n')[0]; }
    catch { if (i > 100) throw new Error('Edge did not start'); await wait(100); }
  }
  const [target] = (await (await fetch(`http://127.0.0.1:${port}/json`)).json()).filter(t => t.type === 'page');
  const socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((done, failed) => { socket.onopen = done; socket.onerror = failed; });
  const waiting = new Map();
  let id = 0;
  socket.onmessage = ({ data }) => { const m = JSON.parse(data); waiting.get(m.id)?.(m); waiting.delete(m.id); };
  const send = (method, params = {}) => new Promise((done, failed) => {
    waiting.set(++id, m => m.error ? failed(new Error(m.error.message)) : done(m.result));
    socket.send(JSON.stringify({ id, method, params }));
  });
  const run = async expression => {
    const r = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
    return r.result.value;
  };
  await send('Emulation.setDeviceMetricsOverride', { width: 1080, height: 1920, deviceScaleFactor: 1, mobile: false });
  await send('Page.navigate', { url: pathToFileURL(resolve(page)).href });
  while (!await run('!!window.ready').catch(() => false)) await wait(50);
  await run('ready.then(() => 1)');
  const close = async () => {
    const gone = new Promise(r => child.on('exit', r));
    await send('Browser.close').catch(() => {});
    await Promise.race([gone, wait(3000)]);
    try { rmSync(profile, { recursive: true, force: true, maxRetries: 5 }); } catch { /* Edge still holds a file */ }
  };
  return { run, send, close };
}

const first = await browser();
const all = times[0] === 'all';
const jobs = all
  ? Array.from({ length: Math.round(await first.run('LENGTH') * FPS) }, (_, i) => [i / FPS, String(i).padStart(5, '0')])
  : times.map(t => [+t, `at-${t}`]);
const others = all ? await Promise.all(Array.from({ length: WORKERS - 1 }, browser)) : [];
const crew = [first, ...others];
const share = Math.ceil(jobs.length / crew.length);
await Promise.all(crew.map(async ({ run, send, close }, i) => {
  for (const [t, name] of jobs.slice(i * share, (i + 1) * share)) {
    await run(`seek(${t})`);
    const { data } = await send('Page.captureScreenshot', { format: 'png', optimizeForSpeed: true });
    writeFileSync(join(folder, `${name}.png`), Buffer.from(data, 'base64'));
  }
  await close();
}));
