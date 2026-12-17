use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::Serialize;

use crate::phase::{Phase, parse_phase, sort_phases};

#[derive(Debug, Clone, Serialize)]
pub struct Project {
    pub name: String,
    pub description: String,
    pub path: PathBuf,
    /// Features with a worktree and no folder in main's `backlog/`, oldest worktree first, undated last, ties by name.
    pub features: Vec<Feature>,
    /// Features with a folder in main's `backlog/`, by name.
    pub archive: Vec<Feature>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Feature {
    pub name: String,
    /// The `# Name` heading of `meta.md`, or `title_from_name` without one.
    pub title: String,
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
        features.push((created(&root, path), read_feature(feature, path, &path.join("backlog").join(feature))?));
    }
    // Oldest first, undated last. `dirs` is sorted by name and the sort is stable, so ties keep the name order.
    features.sort_by_key(|(created, _)| (created.is_none(), *created));
    let features = features.into_iter().map(|(_, f)| f).collect();

    Ok(Some(Project { name: name.to_string(), description, path: root, features, archive }))
}

/// The project a linked worktree belongs to, from the `gitdir:` line of its `.git` file.
/// Matches path segments only: the path may come from another machine.
pub(crate) fn worktree_project(worktree: &Path) -> Option<String> {
    gitdir_tail(worktree).map(|(project, _)| project)
}

/// The project and admin folder id of a linked worktree: `<project>/.git/worktrees/<id>` in its `.git` file.
fn gitdir_tail(worktree: &Path) -> Option<(String, String)> {
    let git = fs::read_to_string(worktree.join(".git")).ok()?;
    let gitdir = git.lines().find_map(|l| l.strip_prefix("gitdir:"))?.trim();
    let segs: Vec<&str> = gitdir.split(['/', '\\']).filter(|s| !s.is_empty()).collect();
    match segs.as_slice() {
        [.., project, ".git", "worktrees", id] => Some((project.to_string(), id.to_string())),
        _ => None,
    }
}

/// When the worktree was created: the modification time of `commondir` in its admin folder in the project `root`,
/// which `git worktree add` writes once. Resolved locally, since the `.git` file's path may come from another machine.
fn created(root: &Path, worktree: &Path) -> Option<SystemTime> {
    let (_, id) = gitdir_tail(worktree)?;
    fs::metadata(root.join(".git").join("worktrees").join(id).join("commondir")).and_then(|m| m.modified()).ok()
}

/// A feature's title from its folder name: dashes to spaces, first character uppercased (`old-feature` to `Old feature`).
pub fn title_from_name(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect::<String>().replace('-', " "))
}

/// The title and description of a feature's `meta.md`, with `\r\n` already normalized: a `# Name` heading on the
/// first line is the title. Without one, the title comes from `name` and the whole text is the description.
pub fn parse_meta(name: &str, text: &str) -> (String, String) {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let (first, rest) = text.split_once('\n').unwrap_or((text, ""));
    match first.strip_prefix("# ") {
        Some(heading) => {
            let title = heading.trim();
            let title = if title.is_empty() { title_from_name(name) } else { title.to_string() };
            (title, rest.trim().to_string())
        }
        None => (title_from_name(name), text.trim().to_string()),
    }
}

fn read_feature(name: &str, worktree: &Path, dir: &Path) -> io::Result<Feature> {
    let mut feature = Feature {
        name: name.to_string(),
        title: title_from_name(name),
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
                (feature.title, feature.description) = parse_meta(name, &text.replace("\r\n", "\n"));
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

#[cfg(test)]
mod tests {
    use super::{parse_meta, title_from_name};

    #[test]
    fn titles_from_names() {
        assert_eq!(title_from_name("a"), "A");
        assert_eq!(title_from_name("old-feature"), "Old feature");
        assert_eq!(title_from_name("x.y_z"), "X.y_z");
    }

    #[test]
    fn parses_meta() {
        let p = |text| parse_meta("old-feature", text);
        let own = |t: &str, d: &str| (t.to_string(), d.to_string());
        assert_eq!(p("# My Title \n\nPlan\n\nMore\n"), own("My Title", "Plan\n\nMore"));
        assert_eq!(p("Plan\n# Heading\n"), own("Old feature", "Plan\n# Heading"));
        assert_eq!(p("# Only"), own("Only", ""));
        assert_eq!(p("# Only\n\n"), own("Only", ""));
        assert_eq!(p("#Tag\nPlan"), own("Old feature", "#Tag\nPlan"));
        assert_eq!(p("#  \nPlan"), own("Old feature", "Plan"));
        assert_eq!(p("\u{feff}# Bom\nPlan"), own("Bom", "Plan"));
    }
}
