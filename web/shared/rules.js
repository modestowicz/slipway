// Statuses and field validation, shared by the server and the UI forms.

export const STATUSES = ['todo', 'inprogress', 'blocked', 'done'];

const nonEmpty = v => typeof v === 'string' && v.trim() !== '' ? null : 'must be a non-empty string';
const string = v => typeof v === 'string' ? null : 'must be a string';
const object = v => v !== null && typeof v === 'object' && !Array.isArray(v) ? null : 'must be a JSON object';
const integer = v => Number.isSafeInteger(v) ? null : 'must be an integer';
const status = v => STATUSES.includes(v) ? null : `must be one of: ${STATUSES.join(', ')}`;

export const FIELDS = {
  project: { name: nonEmpty, path: nonEmpty, metadata: object },
  feature: { name: nonEmpty, description: nonEmpty, path: nonEmpty, metadata: object },
  phase: { name: nonEmpty, description: string, position: integer, status },
};

const REQUIRED = {
  project: ['name', 'path'],
  feature: ['name', 'path', 'description'],
  phase: ['name'],
};

// Returns an error message, or null when the body is valid.
// partial: true skips the required check (PATCH).
export function validate(kind, body, partial = false) {
  if (object(body)) return 'body must be a JSON object';
  const fields = FIELDS[kind];
  for (const [key, value] of Object.entries(body)) {
    if (!Object.hasOwn(fields, key)) return `unknown field: ${key}`;
    const error = fields[key](value);
    if (error) return `${key} ${error}`;
  }
  if (!partial) {
    const missing = REQUIRED[kind].find(key => !Object.hasOwn(body, key));
    if (missing) return `${missing} is required`;
  }
  return null;
}
