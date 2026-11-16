use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

fn slipway(dir: &Path, args: &[&str], stdin: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_slipway"))
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(stdin.as_bytes()).unwrap();
    child.wait_with_output().unwrap()
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

/// A worktree-like folder with one valid feature.
fn worktree() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join(".git"), "gitdir: /repos/P/.git/worktrees/P-feat\n").unwrap();
    let f = dir.path().join("backlog/feat");
    fs::create_dir_all(&f).unwrap();
    fs::write(f.join("meta.md"), "Plan").unwrap();
    fs::write(f.join("10-a.md"), "---\nstatus: todo\n---\n# A\n\nBody\n").unwrap();
    dir
}

#[test]
fn check_exit_codes_and_output() {
    let dir = worktree();
    let out = slipway(dir.path(), &["check"], "");
    assert_eq!((out.status.code(), text(&out.stdout)), (Some(0), String::new()));

    fs::write(dir.path().join("backlog/feat/20-b.md"), "no heading").unwrap();
    let out = slipway(dir.path(), &["check"], "");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(text(&out.stdout), format!("{}: no # heading\n", Path::new("backlog/feat/20-b.md").display()));

    let out = slipway(dir.path(), &["check", "missing"], "");
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).starts_with("missing: "));
}

#[test]
fn status_rewrites_only_the_status_line() {
    let dir = worktree();
    let out = slipway(dir.path(), &["status", "backlog/feat/10-a.md", "done"], "");
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));
    let content = fs::read_to_string(dir.path().join("backlog/feat/10-a.md")).unwrap();
    assert_eq!(content, "---\nstatus: done\n---\n# A\n\nBody\n");

    let out = slipway(dir.path(), &["status", "backlog/feat/10-a.md", "later"], "");
    assert_eq!(out.status.code(), Some(1));
    assert!(text(&out.stderr).contains("unknown status: later"));

    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStrExt;
        let out = Command::new(env!("CARGO_BIN_EXE_slipway"))
            .args([std::ffi::OsStr::from_bytes(b"status"), std::ffi::OsStr::from_bytes(b"\xff.md"), "done".as_ref()])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(1));
    }

    let out = slipway(dir.path(), &["status", "backlog/feat/meta.md", "done"], "");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(fs::read_to_string(dir.path().join("backlog/feat/meta.md")).unwrap(), "Plan");
}

#[test]
fn hook_reports_backlog_errors_to_the_agent() {
    let dir = worktree();
    let file = dir.path().join("backlog/feat/20-b.md");
    let input = hook_input(&file);

    fs::write(&file, "# B\n").unwrap();
    let out = slipway(dir.path(), &["hook"], &input);
    assert_eq!(out.status.code(), Some(0), "{}", text(&out.stderr));

    fs::write(&file, "---\nstatus: later\n---\n# B\n").unwrap();
    let out = slipway(dir.path(), &["hook"], &input);
    assert_eq!(out.status.code(), Some(2));
    assert!(text(&out.stderr).contains(&format!("{}: unknown status: later", file.display())));

    // Outside backlog/: no check, even though the backlog is broken.
    let out = slipway(dir.path(), &["hook"], &hook_input(&dir.path().join("src/main.rs")));
    assert_eq!(out.status.code(), Some(0));

    // A folder named backlog that is not at a worktree root.
    let out = slipway(dir.path(), &["hook"], &hook_input(&dir.path().join("src/backlog/x/y.md")));
    assert_eq!(out.status.code(), Some(0));

    let out = slipway(dir.path(), &["hook"], "not json");
    assert_eq!(out.status.code(), Some(1));
}

fn hook_input(file: &Path) -> String {
    format!(r#"{{"tool_name":"Write","tool_input":{{"file_path":{:?}}}}}"#, file.to_str().unwrap())
}
