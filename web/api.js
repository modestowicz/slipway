// The only module that talks to the backend: Tauri commands and events. Commands reject with an error string.

const { invoke } = window.__TAURI__.core;

export const getRepoDir = () => invoke('get_repo_dir');
export const setRepoDir = path => invoke('set_repo_dir', { path });
// Resolves to the picked folder's path, or null when the user cancels.
export const pickFolder = () => window.__TAURI__.dialog.open({ directory: true });

export const listProjects = () => invoke('list_projects');
export const createProject = (name, description) => invoke('create_project', { name, description });
export const listFeatures = project => invoke('list_features', { project });
export const createFeature = (project, name, description) => invoke('create_feature', { project, name, description });
export const getFeature = (project, feature) => invoke('get_feature', { project, feature });
export const getArchive = project => invoke('get_archive', { project });

// Calls back after a change on disk.
export const onChange = callback => window.__TAURI__.event.listen('change', callback);
