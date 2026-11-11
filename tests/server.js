import { spawn } from 'node:child_process';
import { mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';

const APP = path.join(import.meta.dirname, '..', 'server', 'app.js');

// Starts the server on a free port with a temp DB and resolves once the ready line is printed.
// env overrides the server's environment, e.g. a fixed PORT.
export async function start(env = {}) {
  const dir = mkdtempSync(path.join(tmpdir(), 'slipway-'));
  const child = spawn(process.execPath, ['--disable-warning=ExperimentalWarning', APP], {
    env: { ...process.env, HOST: '127.0.0.1', PORT: '0', DB_PATH: path.join(dir, 'test.db'), ...env },
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  child.on('exit', () => rmSync(dir, { recursive: true, force: true }));
  const base = await new Promise((resolve, reject) => {
    child.stdout.setEncoding('utf8');
    child.stdout.on('data', text => {
      const match = /SLIPWAY_READY (\S+)/.exec(text);
      if (match) resolve(match[1]);
    });
    child.on('exit', code => reject(new Error(`server exited with ${code}`)));
  });
  return { child, base };
}
