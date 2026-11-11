// The only module that calls fetch. URLs are relative, so the page works from any origin that serves the API.

async function request(method, url, body) {
  const res = await fetch(url, {
    method,
    headers: body === undefined ? {} : { 'Content-Type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  if (res.status === 204) return null;
  const data = await res.json().catch(() => ({}));
  if (!res.ok) throw new Error(data.error || `HTTP ${res.status}`);
  return data;
}

const projectUrl = pid => `/api/projects/${pid}`;
const featureUrl = (pid, fid) => `${projectUrl(pid)}/features/${fid}`;
const phaseUrl = (pid, fid, phid) => `${featureUrl(pid, fid)}/phases/${phid}`;

export const listProjects = () => request('GET', '/api/projects');
export const createProject = body => request('POST', '/api/projects', body);
export const updateProject = (pid, body) => request('PATCH', projectUrl(pid), body);
export const deleteProject = pid => request('DELETE', projectUrl(pid));

export const listFeatures = pid => request('GET', `${projectUrl(pid)}/features`);
export const getFeature = (pid, fid) => request('GET', featureUrl(pid, fid));
export const createFeature = (pid, body) => request('POST', `${projectUrl(pid)}/features`, body);
export const updateFeature = (pid, fid, body) => request('PATCH', featureUrl(pid, fid), body);
export const deleteFeature = (pid, fid) => request('DELETE', featureUrl(pid, fid));

export const createPhase = (pid, fid, body) => request('POST', `${featureUrl(pid, fid)}/phases`, body);
export const updatePhase = (pid, fid, phid, body) => request('PATCH', phaseUrl(pid, fid, phid), body);
export const deletePhase = (pid, fid, phid) => request('DELETE', phaseUrl(pid, fid, phid));
