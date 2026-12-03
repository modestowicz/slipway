// Pure helpers, without the DOM or the WASM, so `node --test` covers them (tests/phone/route.test.js).

// The screen for a hash, like the desktop's: `#/projects/<p>` (backlog), `/archive`, `/new`, `/features/<f>` and
// `/archive/<f>`, each with `/phases/<file>` (encoded) or, for an open feature, `/terminal`, `/edit`, `/merge` or `/remove`.
// Anything else lists projects.
export function parseRoute(hash) {
  const m = /^#\/projects\/([^/]+)(?:\/(new)|\/(archive|features)(?:\/([^/]+)(?:\/(terminal|edit|merge|remove)|\/phases\/([^/]+))?)?)?$/.exec(hash);
  if (!m) return { view: 'projects' };
  const [, project, isNew, kind, feature, action, phase] = m;
  const archived = kind === 'archive';
  if (isNew) return { view: 'new', project };
  if (!feature) return { view: 'features', project, archived };
  if (action && !archived) return { view: action, project, feature };
  if (phase) return { view: 'phase', project, archived, feature, phase: decode(phase) };
  return { view: 'feature', project, archived, feature };
}

// A hand-edited hash may hold a stray `%`.
const decode = text => { try { return decodeURIComponent(text); } catch { return text; } };

// Valid project and feature names need no URL encoding: [A-Za-z0-9._-] only.
export const projectHash = (project, archived = false) => `#/projects/${project}${archived ? '/archive' : ''}`;
export const featureHash = (project, feature, archived = false) => `#/projects/${project}/${archived ? 'archive' : 'features'}/${feature}`;
export const phaseHash = (project, feature, archived, file) => `${featureHash(project, feature, archived)}/phases/${encodeURIComponent(file)}`;

// The ticket of a pairing URL (`…#pair=<ticket>`), or null.
export function pairTicket(text) {
  const i = text.indexOf('#pair=');
  return (i >= 0 && text.slice(i + 6).trim()) || null;
}

// The device name the pairing form starts with.
export const defaultName = userAgent => (/iPhone|iPad|iPod/.test(userAgent) ? 'iPhone' : /Android/.test(userAgent) ? 'Android' : '');
