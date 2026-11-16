use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::Serialize;

use crate::phase::{Phase, parse_phase, sort_phases};

#[derive(Debug, Clone, Serialize)]
pub struct Project {
    pub name: String,
    pub description: String,
    pub path: PathBuf,
    /// Features with a worktree and no folder in main's `backlog/`, by name.
    pub features: Vec<Feature>,
    /// Features with a folder in main's `backlog/`, by name.
    pub archive: Vec<Feature>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Feature {
    pub name: String,
    pub description: String,
    /// The worktree that holds `backlog/<name>/`: the feature worktree, or main for merged features.
    pub path: PathBuf,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub phases: Vec<Phase>,
}

/// All projects in the repos folder, by name.
pub fn scan(repos: &Path) -> io::Result<Vec<Project>> {
    let dirs = list_dirs(repos)?;
    let mut projects = Vec::new();
    for (name, _) in &dirs {
        if let Some(p) = read_project(repos, name, &dirs)? {
            projects.push(p);
        }
    }
    Ok(projects)
}

/// One project, or `None` if `name` is not a Slipway project in the repos folder.
pub fn scan_project(repos: &Path, name: &str) -> io::Result<Option<Project>> {
    read_project(repos, name, &list_dirs(repos)?)
}

/// Errors in a backlog folder as `(file, error)`: each subfolder is checked as a feature.
pub fn check(backlog: &Path) -> io::Result<Vec<(PathBuf, String)>> {
    let mut errors = Vec::new();
    for (name, dir) in list_dirs(backlog)? {
        let feature = read_feature(&name, backlog, &dir)?;
        if let Some(e) = feature.error {
            errors.push((dir.join("meta.md"), e));
        }
        for phase in feature.phases {
            if let Some(e) = phase.error {
                errors.push((dir.join(phase.file), e));
            }
        }
    }
    Ok(errors)
}

/// Subfolders with UTF-8 names, sorted by name.
pub(crate) fn list_dirs(dir: &Path) -> io::Result<Vec<(String, PathBuf)>> {
    let mut dirs = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if let Ok(name) = entry.file_name().into_string()
            && entry.path().is_dir()
        {
            dirs.push((name, entry.path()));
        }
    }
    dirs.sort();
    Ok(dirs)
}

fn read_project(repos: &Path, name: &str, dirs: &[(String, PathBuf)]) -> io::Result<Option<Project>> {
    let root = repos.join(name);
    let meta = root.join("backlog").join("meta.md");
    if !root.join(".git").is_dir() || !meta.is_file() {
        return Ok(None);
    }
    let description = String::from_utf8_lossy(&fs::read(&meta)?).replace("\r\n", "\n").trim().to_string();

    let backlog = root.join("backlog");
    let mut archive = Vec::new();
    for (feature, dir) in list_dirs(&backlog)? {
        archive.push(read_feature(&feature, &root, &dir)?);
    }

    let mut features = Vec::new();
    for (folder, path) in dirs {
        let Some(feature) = folder.strip_prefix(name).and_then(|r| r.strip_prefix('-')) else { continue };
        if feature.is_empty()
            || worktree_project(path).as_deref() != Some(name)
            || archive.iter().any(|f| f.name == feature)
        {
            continue;
        }
        features.push(read_feature(feature, path, &path.join("backlog").join(feature))?);
    }

    Ok(Some(Project { name: name.to_string(), description, path: root, features, archive }))
}

/// The project a linked worktree belongs to, from the `gitdir:` line of its `.git` file.
/// Matches path segments only: the path may come from another machine.
pub(crate) fn worktree_project(worktree: &Path) -> Option<String> {
    let git = fs::read_to_string(worktree.join(".git")).ok()?;
    let gitdir = git.lines().find_map(|l| l.strip_prefix("gitdir:"))?.trim();
    let segs: Vec<&str> = gitdir.split(['/', '\\']).filter(|s| !s.is_empty()).collect();
    match segs.as_slice() {
        [.., project, ".git", "worktrees", _] => Some(project.to_string()),
        _ => None,
    }
}

fn read_feature(name: &str, worktree: &Path, dir: &Path) -> io::Result<Feature> {
    let mut feature = Feature {
        name: name.to_string(),
        description: String::new(),
        path: worktree.to_path_buf(),
        error: None,
        phases: Vec::new(),
    };

    match fs::read(dir.join("meta.md")) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => feature.error = Some("meta.md missing".to_string()),
        Err(e) => return Err(e),
        Ok(bytes) => match String::from_utf8(bytes) {
            Err(_) => feature.error = Some("meta.md is not UTF-8".to_string()),
            Ok(text) => {
                feature.description = text.replace("\r\n", "\n").trim().to_string();
                if feature.description.is_empty() {
                    feature.error = Some("meta.md is empty".to_string());
                }
            }
        },
    }

    let entries = match fs::read_dir(dir) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(feature),
        r => r?,
    };
    for entry in entries {
        let entry = entry?;
        let Ok(file) = entry.file_name().into_string() else { continue };
        if !file.ends_with(".md") || file == "meta.md" || !entry.path().is_file() {
            continue;
        }
        let bytes = fs::read(entry.path())?;
        let mut phase = parse_phase(&file, &String::from_utf8_lossy(&bytes));
        if String::from_utf8(bytes).is_err() {
            phase.error = Some(match phase.error {
                Some(e) => format!("not UTF-8; {e}"),
                None => "not UTF-8".to_string(),
            });
        }
        phase.updated_at = entry.metadata()?.modified()?.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        feature.phases.push(phase);
    }
    sort_phases(&mut feature.phases);
    Ok(feature)
}
