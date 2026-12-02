// Shared by the desktop app and the phone app (`phone/`). `marked` is the global from vendor/marked.

export const STATUSES = ['todo', 'inprogress', 'blocked', 'done'];
export const LABELS = { todo: 'To do', inprogress: 'In progress', blocked: 'Blocked', done: 'Done' };

export function h(tag, props = {}, ...children) {
  const el = document.createElement(tag);
  for (const [key, value] of Object.entries(props)) {
    if (key.startsWith('on')) el.addEventListener(key.slice(2), value);
    else if (key in el) el[key] = value;
    else el.setAttribute(key, value);
  }
  el.append(...children.flat().filter(c => c != null && c !== false));
  return el;
}

// Agent-written markdown must not run script or load anything in a webview that can call the backend:
// raw HTML and images show as text, links have no href (the URL shows on hover). Single newlines stay line breaks.
export const escape = text => text.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const md = new marked.Marked({ breaks: true, renderer: {
  html: ({ text }) => escape(text),
  image: ({ text }) => escape(text),
  link({ href, tokens }) { return `<a title="${escape(href)}">${this.parser.parseInline(tokens)}</a>`; },
} });
export const markdown = (text, cls = '') => h('div', { class: `markdown ${cls}`.trim(), innerHTML: md.parse(text.trim()).trim() });

// A feature's folder and branch name from its title: accents dropped, lowercase, other runs of characters to `-`.
// NFKD does not split letters like ł or ß into a base letter and an accent, so they are mapped first.
export const slugify = title => title.replace(/[łŁßæÆøØđĐœŒ]/g, c => ({ ł: 'l', ß: 'ss', æ: 'ae', ø: 'o', đ: 'd', œ: 'oe' })[c.toLowerCase()])
  .normalize('NFKD').replace(/[\u0300-\u036f]/g, '').toLowerCase()
  .replace(/[^a-z0-9]+/g, '-').replace(/^-+|-+$/g, '');

// Blocked if the feature or any phase is invalid or any phase is blocked, else in progress if any is, done if all are, else to do.
export function featureStatus(f) {
  if (f.error || f.phases.some(p => p.status === 'blocked' || p.error)) return 'blocked';
  if (f.phases.some(p => p.status === 'inprogress')) return 'inprogress';
  return f.phases.length && f.phases.every(p => p.status === 'done') ? 'done' : 'todo';
}

export const statusDot = status => h('span', { class: `dot ${status}`, role: 'img', 'aria-label': LABELS[status], title: LABELS[status] });

// Why the feature cannot be merged yet, or null. The backend checks the same.
export function mergeBlocker(feature) {
  if (!feature.phases.length) return 'The feature has no phases yet';
  if (feature.error || feature.phases.some(p => p.error)) return 'Fix the errors first';
  if (feature.phases.some(p => p.status !== 'done')) return 'All phases must be Done';
  return null;
}

// The description element cut by its `collapsed` class, with a Show more / Show less toggle shown when it is longer.
// `onToggle(expanded)` runs on each click; the caller keeps the state, since each render replaces the element.
export function foldable(body, expanded, onToggle) {
  const label = h('span');
  const toggle = h('button', { type: 'button', class: 'description-toggle', hidden: true,
    onclick() {
      expanded = !expanded;
      update();
      onToggle(expanded);
    } }, label);
  toggle.insertAdjacentHTML('beforeend', '<svg viewBox="0 0 12 12" width="12" height="12"><path d="M2.5 4.5L6 8l3.5-3.5"/></svg>');
  const update = () => {
    body.classList.toggle('collapsed', !expanded);
    label.textContent = expanded ? 'Show less' : 'Show more';
    toggle.setAttribute('aria-expanded', expanded);
    toggle.hidden = !expanded && body.scrollHeight <= body.clientHeight + 1;
  };
  update();
  // Rechecks the overflow when the width changes; each render replaces the element.
  const observer = new ResizeObserver(() => (body.isConnected ? update() : observer.disconnect()));
  observer.observe(body);
  return h('div', { class: 'description-box' }, body, toggle);
}
