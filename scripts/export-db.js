// One-off export of the SQLite DB to markdown backlogs, laid out like the repos folder (PLAN.md section 8).
// Usage: node --disable-warning=ExperimentalWarning scripts/export-db.js [db] [out]
import { DatabaseSync } from 'node:sqlite';
import { existsSync, mkdirSync, writeFileSync } from 'node:fs';
import path from 'node:path';

const root = path.join(import.meta.dirname, '..');
const dbPath = path.resolve(process.argv[2] || path.join(root, 'data', 'slipway.db'));
const out = path.resolve(process.argv[3] || path.join(root, 'export'));

// Same rule as valid_name in crates/slipway-core/src/lib.rs.
function validName(name) {
  if (!/^[A-Za-z0-9][A-Za-z0-9._-]*$/.test(name) || name.includes('..') || name.endsWith('.lock') || name.endsWith('.')) return false;
  return !/^(CON|PRN|AUX|NUL|COM[1-9]|LPT[1-9])$/i.test(name.split('.')[0]);
}

const slug = name => name.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '');

// Valid names are kept; others are slugged and reported. `used` holds the taken names in the same folder.
function folderName(kind, name, used) {
  let result = validName(name) ? name : slug(name) || kind;
  if (!validName(result)) result += '-x';
  for (let n = 2; used.has(result.toLowerCase()); n++) result = `${result.replace(/-\d+$/, '')}-${n}`;
  used.add(result.toLowerCase());
  if (result !== name) console.log(`${kind} ${JSON.stringify(name)} -> ${result}`);
  return result;
}

function write(file, content) {
  mkdirSync(path.dirname(file), { recursive: true });
  writeFileSync(file, content);
}

if (!existsSync(dbPath)) {
  console.error(`no DB at ${dbPath}`);
  process.exit(1);
}
if (existsSync(out)) {
  console.error(`${out} exists; remove it first`);
  process.exit(1);
}

const db = new DatabaseSync(dbPath, { readOnly: true });
const features = db.prepare('SELECT id, name, description FROM features WHERE project_id = ? ORDER BY id');
const phases = db.prepare('SELECT name, description, status FROM phases WHERE feature_id = ? ORDER BY position, id');

// Folder names compare case-insensitively: macOS and Windows file systems do.
const topLevel = new Set();
for (const project of db.prepare('SELECT id, name FROM projects ORDER BY id').all()) {
  const projectDir = folderName('project', project.name, topLevel);
  write(path.join(out, projectDir, 'backlog', 'meta.md'), '');
  const featureNames = new Set();
  for (const feature of features.all(project.id)) {
    let name = folderName('feature', feature.name, featureNames);
    // The worktree folder shares the top level with projects; keep it unique there too.
    while (topLevel.has(`${projectDir}-${name}`.toLowerCase())) name = folderName('feature', name, featureNames);
    topLevel.add(`${projectDir}-${name}`.toLowerCase());
    const dir = path.join(out, `${projectDir}-${name}`, 'backlog', name);
    write(path.join(dir, 'meta.md'), feature.description.endsWith('\n') ? feature.description : feature.description + '\n');
    phases.all(feature.id).forEach((phase, i) => {
      const file = `${10 * (i + 1)}-${slug(phase.name) || 'phase'}.md`;
      const heading = phase.name.replace(/\s+/g, ' ').trim();
      const body = phase.description.trim();
      write(path.join(dir, file), `---\nstatus: ${phase.status}\n---\n# ${heading}\n${body ? `\n${body}\n` : ''}`);
    });
  }
}
db.close();
console.log(`exported to ${out}`);
