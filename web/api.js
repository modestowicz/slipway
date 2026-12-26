// The only module that talks to the backend: Tauri commands and events. Commands reject with an error string.

const { invoke } = window.__TAURI__.core;

export const getRepoDir = () => invoke('get_repo_dir');
export const setRepoDir = path => invoke('set_repo_dir', { path });
// Resolves to the picked folder's path, or null when the user cancels.
export const pickFolder = () => window.__TAURI__.dialog.open({ directory: true });

export const listProjects = () => invoke('list_projects');
export const createProject = (name, description) => invoke('create_project', { name, description });
// Resolves to the picked .json file's path, or null when the user cancels.
export const pickImportFile = () => window.__TAURI__.dialog.open({ filters: [{ name: 'JSON', extensions: ['json'] }] });
// Resolves to the file's text; rejects over 1 MiB or when it is not UTF-8.
export const readImportFile = path => invoke('read_import_file', { path });
// project: the resolved plan {name, description, features: [{name, title, description, phases: [{file, name, description, status}]}]}.
// Resolves to the new project's path.
export const importProject = project => invoke('import_project', { project });
export const listFeatures = project => invoke('list_features', { project });
export const createFeature = (project, name, title, description) => invoke('create_feature', { project, name, title, description });
export const getFeature = (project, feature) => invoke('get_feature', { project, feature });
export const setFeatureDescription = (project, feature, description) => invoke('set_feature_description', { project, feature, description });
export const getArchive = project => invoke('get_archive', { project });
// Resolves to {restored, errors}: the number of open features whose AGENTS.md block was restored and committed, and the failures.
export const restoreWorkflow = project => invoke('restore_workflow', { project });
// Resolves to {url, svg, ttl}: the pairing URL, its QR code as SVG text, and its validity in seconds.
export const phonePair = () => invoke('phone_pair');
// Resolves to [{id, name, paired_at}], paired_at in seconds since the epoch.
export const listDevices = () => invoke('list_devices');
export const unpairDevice = id => invoke('unpair_device', { id });
// Calls back with {id, name} when a phone pairs.
export const onPhonePaired = callback => window.__TAURI__.event.listen('phone_paired', e => callback(e.payload));
// Keeps the system from idle sleep while the app runs; getKeepAwake resolves to whether it does.
export const getKeepAwake = () => invoke('get_keep_awake');
export const setKeepAwake = enabled => invoke('set_keep_awake', { enabled });
export const mergeFeature = (project, feature) => invoke('merge_feature', { project, feature });
export const removeFeature = (project, feature) => invoke('remove_feature', { project, feature });

export const setTerminalCommand = (project, command) => invoke('set_terminal_command', { project, command });
export const setProjectDescription = (project, description) => invoke('set_project_description', { project, description });
// The view the app reopens: the last project, a project's last feature, and a feature's open phase (null when closed).
export const setLastProject = project => invoke('set_last_project', { project });
export const setLastFeature = (project, feature) => invoke('set_last_feature', { project, feature });
export const setOpenPhase = (project, feature, phase) => invoke('set_open_phase', { project, feature, phase });
export const setDescriptionExpanded = (project, feature, expanded) => invoke('set_description_expanded', { project, feature, expanded });
// Starts the feature's process unless it runs, then streams its output to onData as Uint8Array chunks.
// Resolves to the process id that its terminal_exit event carries.
export function terminalOpen(project, feature, cols, rows, onData) {
  const channel = new window.__TAURI__.core.Channel();
  channel.onmessage = data => onData(new Uint8Array(data));
  return invoke('terminal_open', { project, feature, cols, rows, onData: channel });
}
// data: an array of bytes.
export const terminalWrite = (project, feature, data) => invoke('terminal_write', { project, feature, data });
export const terminalResize = (project, feature, cols, rows) => invoke('terminal_resize', { project, feature, cols, rows });
// Calls back with {project, feature, id, code} when a terminal process exits.
export const onTerminalExit = callback => window.__TAURI__.event.listen('terminal_exit', e => callback(e.payload));

// The window buttons in the header (Windows and Linux; macOS draws native ones).
const appWindow = () => window.__TAURI__.window.getCurrentWindow();
export const minimizeWindow = () => appWindow().minimize();
export const toggleMaximizeWindow = () => appWindow().toggleMaximize();
export const closeWindow = () => appWindow().close();
export const isWindowMaximized = () => appWindow().isMaximized();
export const onWindowResized = callback => appWindow().onResized(callback);

// Calls back after a change on disk.
export const onChange = callback => window.__TAURI__.event.listen('change', callback);
