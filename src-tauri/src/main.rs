//! Slipway desktop app: a thin layer of Tauri commands over `slipway-core`.

// No console window next to the app on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod phone;
mod terminal;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use slipway_core::{
    DEFAULT_INSTRUCTIONS, Feature, Project, Watcher, add_agents, add_instructions, check_instructions, meta_text, replace_instructions, scan,
    scan_project, valid_name, write_atomic,
};
use tauri::ipc::{Channel, InvokeResponseBody};
use tauri::{AppHandle, Manager, RunEvent};

#[derive(Default, Serialize, Deserialize)]
struct Config {
    #[serde(skip_serializing_if = "Option::is_none")]
    repo_dir: Option<PathBuf>,
    /// Project name to the command its terminal runs.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    terminal_commands: BTreeMap<String, String>,
    /// The `CLAUDE.md` backlog instructions, when they differ from the default.
    #[serde(skip_serializing_if = "Option::is_none")]
    instructions: Option<String>,
    /// The project the app opens on start.
    #[serde(skip_serializing_if = "Option::is_none")]
    last_project: Option<String>,
    /// Project name to what its Backlog tab last showed.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    views: BTreeMap<String, View>,
    /// Paired phones.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    devices: Vec<phone::Device>,
    /// An own `iroh-relay` instead of n0's.
    #[serde(skip_serializing_if = "Option::is_none")]
    relay_url: Option<String>,
    /// Keeps the system from idle sleep while the app runs.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    keep_awake: bool,
}

#[derive(Default, Serialize, Deserialize)]
struct View {
    /// The open feature the project opens on.
    #[serde(skip_serializing_if = "Option::is_none")]
    feature: Option<String>,
    /// Open feature name to the file of its open phase.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    phases: BTreeMap<String, String>,
    /// Open feature names whose description is expanded.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    expanded: BTreeSet<String>,
}

impl View {
    fn is_empty(&self) -> bool {
        self.feature.is_none() && self.phases.is_empty() && self.expanded.is_empty()
    }
}

fn config_path(app: &AppHandle) -> Result<PathBuf, String> {
    Ok(app.path().app_config_dir().map_err(|e| e.to_string())?.join("config.json"))
}

/// Read on every call, so a hand edit of the config file applies without a restart.
fn read_config(app: &AppHandle) -> Result<Config, String> {
    let path = config_path(app)?;
    match fs::read(&path) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Config::default()),
        Err(e) => Err(format!("{}: {e}", path.display())),
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", path.display())),
    }
}

fn write_config(app: &AppHandle, config: &Config) -> Result<(), String> {
    let json = serde_json::to_vec_pretty(config).map_err(|e| e.to_string())?;
    let file = config_path(app)?;
    fs::create_dir_all(file.parent().unwrap()).map_err(|e| e.to_string())?;
    write_atomic(&file, &json).map_err(|e| e.to_string())
}

/// Serializes config read-modify-writes, so two quick updates do not lose one.
static CONFIG_LOCK: Mutex<()> = Mutex::new(());

/// Holds the config lock; a panic in another holder does not stop later writes.
fn config_lock() -> std::sync::MutexGuard<'static, ()> {
    CONFIG_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn update_config(app: &AppHandle, f: impl FnOnce(&mut Config)) -> Result<(), String> {
    let _lock = config_lock();
    let mut config = read_config(app)?;
    f(&mut config);
    write_config(app, &config)
}

/// The watcher on the repos folder it watches.
#[derive(Default)]
struct Watching(Mutex<Option<(PathBuf, Watcher)>>);

/// Watches `dir`, replacing a watcher on another folder. Called whenever the config is read, so the
/// watcher follows hand edits too. A failed watch is retried on the next call.
fn watch(app: &AppHandle, dir: &Path) {
    let state = app.state::<Watching>();
    let mut watching = state.0.lock().unwrap();
    if watching.as_ref().is_some_and(|(d, _)| d == dir) {
        return;
    }
    *watching = None;
    let handle = app.clone();
    match slipway_core::watch(dir, move |project| {
        phone::emit(&handle, "change", json!({ "project": project }));
    }) {
        Ok(w) => *watching = Some((dir.to_path_buf(), w)),
        Err(e) => eprintln!("watching {}: {e}", dir.display()),
    }
}

/// The power assertion while Keep awake is on; dropping it releases it.
#[derive(Default)]
struct Awake(Mutex<Option<keepawake::KeepAwake>>);

fn awake_on(app: &AppHandle) -> Result<(), String> {
    let state = app.state::<Awake>();
    let mut awake = state.0.lock().unwrap();
    if awake.is_none() {
        let held = keepawake::Builder::default()
            .idle(true)
            .reason("Slipway keeps agents running")
            .app_name("Slipway")
            .app_reverse_domain("com.modestowicz.slipway")
            .create()
            .map_err(|e| format!("keeping the system awake failed: {e}"))?;
        *awake = Some(held);
    }
    Ok(())
}

// Sync commands run on the main thread: Windows ties `SetThreadExecutionState` to the thread that set it.
#[tauri::command]
fn get_keep_awake(app: AppHandle) -> bool {
    app.state::<Awake>().0.lock().unwrap().is_some()
}

#[tauri::command]
fn set_keep_awake(app: AppHandle, enabled: bool) -> Result<(), String> {
    let release = || app.state::<Awake>().0.lock().unwrap().take();
    if !enabled {
        // Saved first: a release that was not saved comes back on the next start.
        update_config(&app, |c| c.keep_awake = false)?;
        release();
        return Ok(());
    }
    let was_on = get_keep_awake(app.clone());
    awake_on(&app)?;
    // An unsaved setting leaves the switch off, so the assertion goes too.
    update_config(&app, |c| c.keep_awake = true).inspect_err(|_| {
        if !was_on {
            release();
        }
    })
}

fn instructions(app: &AppHandle) -> Result<String, String> {
    Ok(read_config(app)?.instructions.unwrap_or_else(|| DEFAULT_INSTRUCTIONS.to_string()))
}

fn repo_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = read_config(app)?.repo_dir.ok_or_else(|| "no repos folder set".to_string())?;
    watch(app, &dir);
    Ok(dir)
}

fn project(app: &AppHandle, name: &str) -> Result<Project, String> {
    if !valid_name(name) {
        return Err(format!("invalid project name: {name}"));
    }
    scan_project(&repo_dir(app)?, name).map_err(|e| e.to_string())?.ok_or_else(|| format!("project not found: {name}"))
}

#[tauri::command(async)]
fn get_repo_dir(app: AppHandle) -> Result<Option<PathBuf>, String> {
    let dir = read_config(&app)?.repo_dir;
    if let Some(dir) = &dir {
        watch(&app, dir);
    }
    Ok(dir)
}

#[tauri::command(async)]
fn set_repo_dir(app: AppHandle, path: PathBuf) -> Result<(), String> {
    if !path.is_absolute() || !path.is_dir() {
        return Err(format!("not an absolute path to a folder: {}", path.display()));
    }
    {
        let _lock = config_lock();
        // A broken config file is replaced, so picking a folder always recovers.
        let mut config = read_config(&app).unwrap_or_default();
        config.repo_dir = Some(path.clone());
        write_config(&app, &config)?;
    }
    watch(&app, &path);
    Ok(())
}

#[tauri::command(async)]
fn list_projects(app: AppHandle) -> Result<Vec<Value>, String> {
    let projects = scan(&repo_dir(&app)?).map_err(|e| e.to_string())?;
    let mut config = read_config(&app)?;
    Ok(projects
        .into_iter()
        .map(|p| {
            let mut v = json!({"name": p.name, "description": p.description});
            if let Some(c) = config.terminal_commands.remove(&p.name) {
                v["terminal_command"] = c.into();
            }
            if let Some(f) = config.views.get_mut(&p.name).and_then(|v| v.feature.take()) {
                v["last_feature"] = f.into();
            }
            if config.last_project.as_ref() == Some(&p.name) {
                v["last"] = true.into();
            }
            v
        })
        .collect())
}

#[tauri::command(async)]
fn set_terminal_command(app: AppHandle, project: String, command: String) -> Result<(), String> {
    if !valid_name(&project) {
        return Err(format!("invalid project name: {project}"));
    }
    update_config(&app, |config| {
        match command.trim() {
            "" => config.terminal_commands.remove(&project),
            c => config.terminal_commands.insert(project, c.to_string()),
        };
    })
}

#[tauri::command(async)]
fn set_last_project(app: AppHandle, project: String) -> Result<(), String> {
    if !valid_name(&project) {
        return Err(format!("invalid project name: {project}"));
    }
    update_config(&app, |c| c.last_project = Some(project))
}

#[tauri::command(async)]
fn set_last_feature(app: AppHandle, project: String, feature: String) -> Result<(), String> {
    if !valid_name(&project) || !valid_name(&feature) {
        return Err(format!("invalid name: {project}/{feature}"));
    }
    update_config(&app, |c| c.views.entry(project).or_default().feature = Some(feature))
}

/// `None` closes the feature's phase.
#[tauri::command(async)]
fn set_open_phase(app: AppHandle, project: String, feature: String, phase: Option<String>) -> Result<(), String> {
    if !valid_name(&project) || !valid_name(&feature) || phase.as_deref().is_some_and(|p| !valid_name(p)) {
        return Err(format!("invalid name: {project}/{feature}/{}", phase.unwrap_or_default()));
    }
    update_config(&app, |c| {
        let view = c.views.entry(project.clone()).or_default();
        match phase {
            Some(p) => view.phases.insert(feature, p),
            None => view.phases.remove(&feature),
        };
        if view.is_empty() {
            c.views.remove(&project);
        }
    })
}

#[tauri::command(async)]
fn set_description_expanded(app: AppHandle, project: String, feature: String, expanded: bool) -> Result<(), String> {
    if !valid_name(&project) || !valid_name(&feature) {
        return Err(format!("invalid name: {project}/{feature}"));
    }
    update_config(&app, |c| {
        let view = c.views.entry(project.clone()).or_default();
        if expanded {
            view.expanded.insert(feature);
        } else {
            view.expanded.remove(&feature);
        }
        if view.is_empty() {
            c.views.remove(&project);
        }
    })
}

#[tauri::command(async)]
fn terminal_open(
    app: AppHandle,
    project: String,
    feature: String,
    cols: u16,
    rows: u16,
    on_data: Channel,
) -> Result<u64, String> {
    // Never reported gone: the UI does not reattach while its process runs, so a failed send must not drop it.
    let send = move |data| {
        let _ = on_data.send(InvokeResponseBody::Raw(data));
        true
    };
    terminal::attach(&app, project, feature, terminal::DESKTOP, cols, rows, Box::new(send))
}

#[tauri::command(async)]
fn list_features(app: AppHandle, project: String) -> Result<Vec<Value>, String> {
    let features = self::project(&app, &project)?.features;
    forget_closed_features(&app, &project, &features);
    Ok(features
        .into_iter()
        .map(|f| {
            // Phase statuses only, for the sidebar's status dot.
            let phases: Vec<Value> = f.phases.iter().map(|p| json!({"status": p.status, "error": p.error})).collect();
            let mut v = json!({"name": f.name, "title": f.title, "description": f.description, "path": f.path, "phases": phases});
            if let Some(e) = f.error {
                v["error"] = e.into();
            }
            v
        })
        .collect())
}

#[tauri::command(async)]
fn get_feature(app: AppHandle, project: String, feature: String) -> Result<Value, String> {
    let mut v = serde_json::to_value(find_feature(&app, &project, &feature)?).unwrap();
    if let Some(view) = read_config(&app)?.views.get(&project) {
        if let Some(p) = view.phases.get(&feature) {
            v["open_phase"] = p.as_str().into();
        }
        if view.expanded.contains(&feature) {
            v["description_expanded"] = true.into();
        }
    }
    Ok(v)
}

fn find_feature(app: &AppHandle, project: &str, feature: &str) -> Result<Feature, String> {
    self::project(app, project)?
        .features
        .into_iter()
        .find(|f| f.name == feature)
        .ok_or_else(|| format!("feature not found: {feature}"))
}

/// Drops the stored view of features that are no longer open: merged into the archive, or removed.
/// A broken config is left alone, so it does not fail the feature list.
fn forget_closed_features(app: &AppHandle, project: &str, features: &[Feature]) {
    let _lock = config_lock();
    let Ok(mut config) = read_config(app) else { return };
    let Some(view) = config.views.get_mut(project) else { return };
    let open = |name: &String| features.iter().any(|f| &f.name == name);
    let (phases, expanded) = (view.phases.len(), view.expanded.len());
    let dropped = view.feature.take_if(|f| !open(f)).is_some();
    view.phases.retain(|f, _| open(f));
    view.expanded.retain(|f| open(f));
    if !dropped && view.phases.len() == phases && view.expanded.len() == expanded {
        return;
    }
    if view.is_empty() {
        config.views.remove(project);
    }
    let _ = write_config(app, &config);
}

#[tauri::command(async)]
fn set_feature_description(app: AppHandle, project: String, feature: String, description: String) -> Result<(), String> {
    if description.trim().is_empty() {
        return Err("a feature needs a description".to_string());
    }
    let f = find_feature(&app, &project, &feature)?;
    let path = f.path;
    write_atomic(&path.join("backlog").join(&feature).join("meta.md"), meta_text(&f.title, &description).as_bytes())
        .map_err(|e| e.to_string())?;
    // The description is saved by now, so a failure here must not report the save as failed.
    if let Err(e) = instructions(&app).and_then(|text| add_instructions(&path, &text)).and_then(|_| add_agents(&path)) {
        eprintln!("adding instructions and agents: {e}");
    }
    Ok(())
}

#[tauri::command(async)]
fn get_archive(app: AppHandle, project: String) -> Result<Value, String> {
    let mut project = self::project(&app, &project)?;
    match slipway_core::archive_dates(&project.path) {
        Ok(dates) => slipway_core::sort_archive(&mut project.archive, &dates),
        Err(e) => eprintln!("dating the archive: {e}"),
    }
    let mut archive = serde_json::to_value(project.archive).unwrap();
    // Merged features are done as a whole: their phase statuses are not shown.
    for feature in archive.as_array_mut().unwrap() {
        for phase in feature["phases"].as_array_mut().unwrap() {
            phase.as_object_mut().unwrap().remove("status");
        }
    }
    Ok(archive)
}

#[tauri::command(async)]
fn terminal_write(app: AppHandle, project: String, feature: String, data: Vec<u8>) -> Result<(), String> {
    terminal::write(&app, project, feature, terminal::DESKTOP, &data)
}

#[tauri::command(async)]
fn terminal_resize(app: AppHandle, project: String, feature: String, cols: u16, rows: u16) -> Result<(), String> {
    terminal::resize(&app, project, feature, terminal::DESKTOP, cols, rows)
}

#[tauri::command(async)]
fn create_project(app: AppHandle, name: String, description: String) -> Result<PathBuf, String> {
    slipway_core::create_project(&repo_dir(&app)?, &name, &description)
}

#[tauri::command(async)]
fn create_feature(app: AppHandle, project: String, name: String, title: String, description: String) -> Result<PathBuf, String> {
    slipway_core::create_feature(&repo_dir(&app)?, &project, &name, &title, &description, &instructions(&app)?)
}

#[tauri::command(async)]
fn get_instructions(app: AppHandle) -> Result<String, String> {
    instructions(&app)
}

/// Saves the instructions for new blocks and, with `apply`, replaces the block in every open feature of every project.
#[tauri::command(async)]
fn set_instructions(app: AppHandle, text: String, apply: bool) -> Result<Value, String> {
    check_instructions(&text)?;
    // Default text is not stored, so a later default reaches it.
    update_config(&app, |config| config.instructions = (text.trim_end() != DEFAULT_INSTRUCTIONS.trim_end()).then(|| text.clone()))?;
    let (mut updated, mut errors) = (0, Vec::new());
    if apply {
        let projects = repo_dir(&app).and_then(|dir| scan(&dir).map_err(|e| e.to_string()));
        for project in projects.map_err(|e| format!("Saved, but the features could not be listed: {e}"))? {
            for feature in project.features {
                match replace_instructions(&feature.path, &text).and_then(|_| add_agents(&feature.path)) {
                    Ok(()) => updated += 1,
                    Err(e) => errors.push(format!("{}/{}: {e}", project.name, feature.name)),
                }
            }
        }
    }
    Ok(json!({"updated": updated, "errors": errors}))
}

#[tauri::command(async)]
fn merge_feature(app: AppHandle, project: String, feature: String) -> Result<(), String> {
    let repos = repo_dir(&app)?;
    slipway_core::merge_feature(&repos, &project, &feature)?;
    // The terminal's process has the worktree as its working folder.
    // A process still exiting may write to the worktree or hold it open, which fails the remove.
    terminal::stop(&app, project.clone(), feature.clone());
    slipway_core::remove_feature(&repos, &project, &feature, false).map_err(|e| format!("merged, but {e}"))
}

/// Discards an open feature: its worktree, with uncommitted changes, and its branch. Nothing is merged.
#[tauri::command(async)]
fn remove_feature(app: AppHandle, project: String, feature: String) -> Result<(), String> {
    let repos = repo_dir(&app)?;
    find_feature(&app, &project, &feature)?;
    terminal::stop(&app, project.clone(), feature.clone());
    slipway_core::remove_feature(&repos, &project, &feature, true).map_err(|e| {
        // A failed worktree remove keeps the feature; a failed branch delete left it gone.
        if e.starts_with("the branch was not deleted") { format!("removed, but {e}") } else { e }
    })
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .manage(Watching::default())
        .manage(terminal::Terminals::default())
        .manage(phone::Phone::default())
        .manage(Awake::default())
        .setup(|app| {
            if read_config(app.handle()).is_ok_and(|c| c.keep_awake)
                && let Err(e) = awake_on(app.handle())
            {
                eprintln!("keep awake: {e}");
            }
            // Paired phones reach the desktop without opening the Phone dialog first.
            if read_config(app.handle()).is_ok_and(|c| !c.devices.is_empty()) {
                let handle = app.handle().clone();
                tauri::async_runtime::spawn(async move {
                    if let Err(e) = phone::start(&handle).await {
                        eprintln!("phone: {e}");
                    }
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_repo_dir,
            set_repo_dir,
            list_projects,
            set_terminal_command,
            set_last_project,
            set_last_feature,
            set_open_phase,
            set_description_expanded,
            terminal_open,
            terminal_write,
            terminal_resize,
            create_project,
            list_features,
            create_feature,
            get_feature,
            set_feature_description,
            get_archive,
            get_instructions,
            set_instructions,
            merge_feature,
            remove_feature,
            get_keep_awake,
            set_keep_awake,
            phone::phone_pair,
            phone::list_devices,
            phone::unpair_device
        ])
        .build(tauri::generate_context!())
        .expect("error while running Slipway")
        .run(|app, event| {
            if let RunEvent::Exit = event {
                terminal::kill_all(app);
            }
        });
}
