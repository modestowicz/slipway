//! Importing a whole project plan: a new project with its features and phases, checked before anything is written.

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::git::{check_title, create_new_project};
use crate::phase::file_number;
use crate::{Status, create_feature, phase_text, valid_name, write_atomic};

/// A resolved import plan: folder and file names already chosen by the frontend.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Import {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub features: Vec<ImportFeature>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportFeature {
    /// Folder and branch name.
    pub name: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub phases: Vec<ImportPhase>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportPhase {
    pub file: String,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub status: String,
}

/// Checks the whole plan, then creates the project in `<repos>/<name>`, one worktree per feature and its phase
/// files. On a failure after the first write, removes every folder this call made and nothing else.
pub fn import_project(repos: &Path, plan: &Import) -> Result<PathBuf, String> {
    check(repos, plan)?;
    let root = create_new_project(repos, &plan.name, &plan.description)?;
    let mut made = Vec::new();
    for feature in &plan.features {
        let worktree = repos.join(format!("{}-{}", plan.name, feature.name));
        let existed = fs::symlink_metadata(&worktree).is_ok();
        if let Err(e) = add_feature(repos, plan, feature) {
            if !existed && fs::symlink_metadata(&worktree).is_ok() {
                made.push(worktree);
            }
            made.push(root);
            let mut msg = format!("feature \"{}\": {e}; nothing was imported", feature.title.trim());
            for dir in made {
                if let Err(e) = fs::remove_dir_all(&dir) {
                    msg.push_str(&format!("; cleanup failed: {}: {e}", dir.display()));
                }
            }
            return Err(msg);
        }
        made.push(worktree);
    }
    Ok(root)
}

fn add_feature(repos: &Path, plan: &Import, feature: &ImportFeature) -> Result<(), String> {
    let worktree = create_feature(repos, &plan.name, &feature.name, &feature.title, &feature.description)?;
    let dir = worktree.join("backlog").join(&feature.name);
    for phase in &feature.phases {
        let text = phase_text(&phase.status, &phase.name, &phase.description);
        write_atomic(&dir.join(&phase.file), text.as_bytes()).map_err(|e| format!("{}: {e}", phase.file))?;
    }
    Ok(())
}

fn check(repos: &Path, plan: &Import) -> Result<(), String> {
    if !valid_name(&plan.name) {
        return Err(format!("invalid project name: {}", plan.name));
    }
    let root = repos.join(&plan.name);
    if fs::symlink_metadata(&root).is_ok() {
        return Err(format!("folder exists: {}", root.display()));
    }
    let mut names = HashSet::new();
    for feature in &plan.features {
        let err = |e: String| format!("feature \"{}\": {e}", feature.title.trim());
        if !valid_name(&feature.name) {
            return Err(err(format!("invalid feature name: {}", feature.name)));
        }
        if !names.insert(feature.name.to_ascii_lowercase()) {
            return Err(err(format!("duplicate feature name: {}", feature.name)));
        }
        check_title(&feature.title).map_err(err)?;
        if feature.description.trim().is_empty() {
            return Err(err("a feature needs a description".to_string()));
        }
        let mut numbers = HashSet::new();
        for phase in &feature.phases {
            let err = |e: String| err(format!("phase \"{}\": {e}", phase.name.trim()));
            let number = file_number(&phase.file).filter(|_| valid_name(&phase.file));
            let Some(number) = number else {
                return Err(err(format!("file name is not <number>-<slug>.md: {}", phase.file)));
            };
            if !numbers.insert(number) {
                return Err(err(format!("duplicate number: {number}")));
            }
            check_title(&phase.name)
                .map_err(|_| err("phase name must be one line of at most 100 characters".into()))?;
            if Status::parse(&phase.status).is_none() {
                return Err(err(format!("status must be one of todo, inprogress, blocked, done: {}", phase.status)));
            }
        }
    }
    Ok(())
}
