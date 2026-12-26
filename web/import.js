// The project import file: its JSON Schema, the prompt that asks an agent to write one, and its checks.
// Pure: no DOM, so tests/web/ runs it under node.

import { STATUSES, slugify } from './shared.js';

const NAME_PATTERN = '^[A-Za-z0-9][A-Za-z0-9._-]*$';

export const SCHEMA = {
  $schema: 'https://json-schema.org/draft/2020-12/schema',
  title: 'Slipway project',
  type: 'object',
  additionalProperties: false,
  required: ['name', 'features'],
  properties: {
    name: { type: 'string', pattern: NAME_PATTERN, description: 'Project folder name: a Latin letter or digit, then letters, digits, ".", "_" or "-". The folder must not exist yet.' },
    description: { type: 'string', description: 'Project description, markdown. Optional.' },
    features: {
      type: 'array',
      description: 'Features, each becomes a git branch and worktree. May be empty.',
      items: {
        type: 'object',
        additionalProperties: false,
        required: ['name', 'description'],
        properties: {
          name: { type: 'string', minLength: 1, maxLength: 100, description: 'Feature name, free text, one line, at most 100 characters, with a Latin letter or digit. Its folder name is the name lowercased, accents dropped, other characters runs to "-", so names must give different folder names.' },
          description: { type: 'string', minLength: 1, description: 'Feature description and plan, markdown, not empty.' },
          phases: {
            type: 'array',
            description: 'Ordered implementation steps. Optional.',
            items: {
              type: 'object',
              additionalProperties: false,
              required: ['name'],
              properties: {
                name: { type: 'string', minLength: 1, maxLength: 100, description: 'Phase name, one line, at most 100 characters, with a Latin letter or digit.' },
                description: { type: 'string', description: 'Phase details, markdown. Optional.' },
                status: { type: 'string', enum: STATUSES, default: 'todo', description: 'todo, inprogress, blocked or done. Optional, todo by default.' },
              },
            },
          },
        },
      },
    },
  },
};

const EXAMPLE = {
  name: 'recipe-box',
  description: 'A small web app to save and search recipes.',
  features: [
    {
      name: 'Recipe storage',
      description: 'Store recipes in SQLite.\n\n- title, ingredients, steps\n- create, edit, delete',
      phases: [
        { name: 'Schema', description: 'Tables and migrations.' },
        { name: 'API', description: 'REST endpoints for recipes.' },
      ],
    },
    { name: 'Search', description: 'Full-text search over titles and ingredients.' },
  ],
};

export const PROMPT = `Write a Slipway project file: one JSON document that describes a new project and its planned features.

- The project is a new git repository. Its "name" is the folder name.
- Each feature becomes a git branch and worktree, where an agent implements it. Its "name" gives the folder and branch name: lowercased, accents dropped, other character runs turned to "-". Every feature name needs a Latin letter or digit, and no two may give the same folder name.
- A feature's "description" is its description and plan, in markdown. It must not be empty.
- "phases" are the feature's ordered implementation steps, each with a one-line "name" (with a Latin letter or digit) and a markdown "description".
- The project folder must not exist yet.

Output only the JSON, with no comments and no code fences, and save it as a .json file.

The file must match this JSON Schema:

${JSON.stringify(SCHEMA, null, 2)}

Example:

${JSON.stringify(EXAMPLE, null, 2)}

Base the project on what I describe next.
`;

const isObject = v => v !== null && typeof v === 'object' && !Array.isArray(v);

// Returns { plan, errors }: `errors` lists `<path>: <problem>` strings; with none, `plan` is what api.importProject takes.
export function parseImport(text) {
  const errors = [];
  let data;
  try {
    data = JSON.parse(text.replace(/^\uFEFF/, ""));
  } catch (e) {
    return { plan: null, errors: [`file: not valid JSON: ${e.message}`] };
  }
  // Checks `obj` has the keys of `spec` ({ key: [type, required] }) and no others; returns whether it is an object.
  const shape = (obj, path, spec) => {
    if (!isObject(obj)) {
      errors.push(`${path}: must be an object`);
      return false;
    }
    const at = key => (path === 'file' ? key : `${path}.${key}`);
    for (const key of Object.keys(obj)) if (!(key in spec)) errors.push(`${at(key)}: unknown key`);
    for (const [key, [type, required]] of Object.entries(spec)) {
      if (!(key in obj)) {
        if (required) errors.push(`${at(key)}: required`);
      } else if (type === 'array' ? !Array.isArray(obj[key]) : typeof obj[key] !== type) {
        errors.push(`${at(key)}: must be ${type === 'array' ? 'an array' : 'a string'}`);
        delete obj[key];
      }
    }
    return true;
  };
  const oneLine = s => !/[\r\n]/.test(s);

  if (!shape(data, 'file', { name: ['string', true], description: ['string'], features: ['array', true] })) return { plan: null, errors };
  if (typeof data.name === 'string' && !new RegExp(NAME_PATTERN).test(data.name)) {
    errors.push('name: must start with a Latin letter or digit and hold only letters, digits, ".", "_" or "-"');
  }
  const slugs = new Map();
  const features = (data.features ?? []).map((f, i) => {
    const path = `features[${i}]`;
    if (!shape(f, path, { name: ['string', true], description: ['string', true], phases: ['array'] })) return null;
    let slug = '';
    if (typeof f.name === 'string') {
      slug = slugify(f.name);
      if (!oneLine(f.name)) errors.push(`${path}.name: must be one line`);
      else if (f.name.length > 100) errors.push(`${path}.name: must be at most 100 characters`);
      else if (!slug) errors.push(`${path}.name: needs a Latin letter or digit`);
      else if (slugs.has(slug)) errors.push(`${path}.name: gives the same folder as features[${slugs.get(slug)}]: ${slug}`);
      else slugs.set(slug, i);
    }
    if (typeof f.description === 'string' && !f.description.trim()) errors.push(`${path}.description: must not be empty`);
    const phases = (f.phases ?? []).map((p, j) => {
      const at = `${path}.phases[${j}]`;
      if (!shape(p, at, { name: ['string', true], description: ['string'], status: ['string'] })) return null;
      if (typeof p.name === 'string') {
        if (!oneLine(p.name)) errors.push(`${at}.name: must be one line`);
        else if (p.name.length > 100) errors.push(`${at}.name: must be at most 100 characters`);
        else if (!slugify(p.name)) errors.push(`${at}.name: needs a Latin letter or digit`);
      }
      if (typeof p.status === 'string' && !STATUSES.includes(p.status)) errors.push(`${at}.status: must be one of ${STATUSES.join(', ')}`);
      return { file: `${(j + 1) * 10}-${slugify(p.name ?? '')}.md`, name: (p.name ?? '').replace(/\s+/g, ' ').trim(), description: p.description ?? '', status: p.status ?? 'todo' };
    });
    return { name: slug, title: (f.name ?? '').replace(/\s+/g, ' ').trim(), description: f.description, phases };
  });
  if (errors.length) return { plan: null, errors };
  return { plan: { name: data.name, description: data.description ?? '', features }, errors };
}
