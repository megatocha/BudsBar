// Takes the icons of the Windows settings from the Windows it runs on. They belong to Microsoft, so the repository has none of them.
//   node promo/ad/icons.mjs <folder>
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const wanted = {
  system: 'c18d5b44daf94e14', bluetooth: '241983dffc78d926', network: 'f863d3e04c714154', personal: '7316b2081ae7c219',
  apps: 'e654e7c9d08b6635', accounts: 'e69402f2a9c4f4af', time: '1c011529a105858d', gaming: '05fe61a9778cd5ab',
  access: 'd87a78beeb8ac188', privacy: 'bd361bdbd636e7d0', update: '2290d7966be03882', headset: '39dde82bc5d65bec',
};
const folder = process.argv[2], windows = process.env.SystemRoot;
const settings = join(windows, 'SystemResources/Windows.UI.SettingsAppThreshold');
mkdirSync(folder, { recursive: true });
const data = readFileSync(join(settings, 'Windows.UI.SettingsAppThreshold.pri'));
const names = new Map(Object.entries(wanted).map(([name, hash]) => [hash, name]));
for (let at = 0; names.size && (at = data.indexOf('\x89PNG\r\n\x1a\n', at, 'latin1')) >= 0; ) {
  const end = data.indexOf('IEND', at, 'latin1') + 8, png = data.subarray(at, end);
  const hash = createHash('sha256').update(png).digest('hex').slice(0, 16);
  if (names.has(hash)) writeFileSync(join(folder, `${names.get(hash)}.png`), png);
  names.delete(hash);
  at = end;
}
if (names.size) throw new Error(`This Windows has other icons, not found: ${[...names.values()].join(', ')}`);
copyFileSync(join(settings, 'SystemSettings/Assets/Fonts/SettingsIcons.ttf'), join(folder, 'settings.ttf'));
copyFileSync(join(windows, 'ImmersiveControlPanel/images/logo.targetsize-256.png'), join(folder, 'gear.png'));
copyFileSync(join(windows, 'Web/Wallpaper/Windows/img19.jpg'), join(folder, 'wallpaper.jpg'));
execFileSync('powershell', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', join(import.meta.dirname, 'apps.ps1'), folder], { stdio: 'inherit' });
