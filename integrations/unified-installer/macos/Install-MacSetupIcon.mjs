import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import {execFileSync} from 'node:child_process';

export function installSetupIcon(contents, source) {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'opencc-setup-icon-'));
  try {
    const iconset = path.join(work, 'OpenCC.iconset');
    fs.mkdirSync(iconset);
    const icon = path.join(contents, 'Resources', 'OpenCC.icns');
    for (const size of [16, 32, 128, 256, 512]) {
      for (const scale of [1, 2]) {
        const file = path.join(iconset, `icon_${size}x${size}${scale === 2 ? '@2x' : ''}.png`);
        const pixels = size * scale;
        if (pixels === 64) fs.copyFileSync(source, file);
        else execFileSync('/usr/bin/sips', ['-z', String(pixels), String(pixels), source, '--out', file], {stdio: 'ignore'});
      }
    }
    execFileSync('/usr/bin/iconutil', ['-c', 'icns', iconset, '-o', icon]);
    const info = path.join(contents, 'Info.plist');
    execFileSync('/usr/bin/plutil', ['-insert', 'CFBundleIconFile', '-string', 'OpenCC.icns', info]);
  } finally {
    fs.rmSync(work, {recursive: true, force: true});
  }
}

