//! Shared fixture: a temp repos folder with real git repos and worktrees.
#![allow(dead_code)] // each test binary uses only part of the fixture

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct Repos {
    dir: tempfile::TempDir,
}

impl Repos {
    pub fn new() -> Repos {
        Repos { dir: tempfile::tempdir().unwrap() }
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    pub fn git(&self, args: &[&str]) {
        let out = Command::new("git")
            .args(args)
            .current_dir(self.path())
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_AUTHOR_NAME", "Test")
            .env("GIT_AUTHOR_EMAIL", "test@example.com")
            .env("GIT_COMMITTER_NAME", "Test")
            .env("GIT_COMMITTER_EMAIL", "test@example.com")
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    }

    /// Writes a file relative to the repos folder, creating its parents.
    pub fn write(&self, rel: &str, content: &str) -> PathBuf {
        let path = self.path().join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content).unwrap();
        path
    }

    /// `git init -b main`, `backlog/meta.md` and the empty initial commit.
    pub fn project(&self, name: &str, description: &str) {
        self.git(&["init", "-q", "-b", "main", name]);
        self.write(&format!("{name}/backlog/meta.md"), description);
        self.git(&["-C", name, "commit", "-q", "--allow-empty", "-m", &format!("Initialize {name}")]);
    }

    /// Worktree `<project>-<name>` on branch `<name>`, with `backlog/<name>/meta.md`.
    pub fn feature(&self, project: &str, name: &str, description: &str) {
        let folder = format!("{project}-{name}");
        self.git(&["-C", project, "worktree", "add", "-q", "-b", name, &format!("../{folder}"), "main"]);
        self.write(&format!("{folder}/backlog/{name}/meta.md"), description);
    }
}
