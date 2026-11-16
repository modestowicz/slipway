//! Slipway desktop app: a thin layer of Tauri commands over `slipway-core`.

// No console window next to the app on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use slipway_core::{Feature, Project, Watcher, scan, scan_project, valid_name, write_atomic};
use tauri::{AppHandle, Emitter, Manager};

#[derive(Default, Serialize, Deserialize)]
struct Config {
    #[serde(skip_serializing_if = "Option::is_none")]
    repo_dir: Option<PathBuf>,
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
        let _ = handle.emit("change", json!({ "project": project }));
    }) {
        Ok(w) => *watching = Some((dir.to_path_buf(), w)),
        Err(e) => eprintln!("watching {}: {e}", dir.display()),
    }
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
    // A broken config file is replaced, so picking a folder always recovers.
    let mut config = read_config(&app).unwrap_or_default();
    config.repo_dir = Some(path.clone());
    let json = serde_json::to_vec_pretty(&config).map_err(|e| e.to_string())?;
    let file = config_path(&app)?;
    fs::create_dir_all(file.parent().unwrap()).map_err(|e| e.to_string())?;
    write_atomic(&file, &json).map_err(|e| e.to_string())?;
    watch(&app, &path);
    Ok(())
}

#[tauri::command(async)]
fn list_projects(app: AppHandle) -> Result<Vec<Value>, String> {
    let projects = scan(&repo_dir(&app)?).map_err(|e| e.to_string())?;
    Ok(projects.into_iter().map(|p| json!({"name": p.name, "description": p.description})).collect())
}

#[tauri::command(async)]
fn list_features(app: AppHandle, project: String) -> Result<Vec<Value>, String> {
    let features = self::project(&app, &project)?.features;
    Ok(features
        .into_iter()
        .map(|f| {
            let mut v = json!({"name": f.name, "description": f.description, "path": f.path});
            if let Some(e) = f.error {
                v["error"] = e.into();
            }
            v
        })
        .collect())
}

#[tauri::command(async)]
fn get_feature(app: AppHandle, project: String, feature: String) -> Result<Feature, String> {
    self::project(&app, &project)?
        .features
        .into_iter()
        .find(|f| f.name == feature)
        .ok_or_else(|| format!("feature not found: {feature}"))
}

#[tauri::command(async)]
fn get_archive(app: AppHandle, project: String) -> Result<Value, String> {
    let mut archive = serde_json::to_value(self::project(&app, &project)?.archive).unwrap();
    // Merged features are done as a whole: their phase statuses are not shown.
    for feature in archive.as_array_mut().unwrap() {
        for phase in feature["phases"].as_array_mut().unwrap() {
            phase.as_object_mut().unwrap().remove("status");
        }
    }
    Ok(archive)
}

#[tauri::command(async)]
fn create_project(app: AppHandle, name: String, description: String) -> Result<PathBuf, String> {
    slipway_core::create_project(&repo_dir(&app)?, &name, &description)
}

#[tauri::command(async)]
fn create_feature(app: AppHandle, project: String, name: String, description: String) -> Result<PathBuf, String> {
    slipway_core::create_feature(&repo_dir(&app)?, &project, &name, &description)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Watching::default())
        .invoke_handler(tauri::generate_handler![
            get_repo_dir,
            set_repo_dir,
            list_projects,
            create_project,
            list_features,
            create_feature,
            get_feature,
            get_archive
        ])
        .run(tauri::generate_context!())
        .expect("error while running Slipway");
}
