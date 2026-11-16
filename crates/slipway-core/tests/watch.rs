mod common;

use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use common::Repos;
use slipway_core::{Watcher, watch};

fn start(r: &Repos) -> (Watcher, Receiver<String>) {
    let (tx, rx) = channel();
    let watcher = watch(r.path(), move |p| tx.send(p.to_string()).unwrap()).unwrap();
    (watcher, rx)
}

/// Waits for a change in `project`, then for the changes to settle.
fn expect_change(rx: &Receiver<String>, project: &str) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        match rx.recv_timeout(left) {
            Ok(p) if p == project => break,
            Ok(_) => {}
            Err(_) => panic!("no change in {project}"),
        }
    }
    while rx.recv_timeout(Duration::from_millis(400)).is_ok() {}
}

#[test]
fn calls_back_after_a_file_edit() {
    let r = Repos::new();
    r.project("Example", "");
    r.feature("Example", "a", "A");
    r.project("Other", "");
    let (_watcher, rx) = start(&r);

    r.write("Example-a/backlog/a/10-x.md", "# X\n");
    expect_change(&rx, "Example");
    r.write("Other/backlog/meta.md", "Other project");
    expect_change(&rx, "Other");
    // Files outside `backlog/` in a worktree with one are not watched.
    r.write("Example-a/src/main.rs", "");
    assert!(rx.recv_timeout(Duration::from_millis(500)).is_err());
}

#[test]
fn calls_back_after_a_new_worktree_folder() {
    let r = Repos::new();
    r.project("Example", "");
    let (_watcher, rx) = start(&r);

    r.feature("Example", "new", "New");
    expect_change(&rx, "Example");
    // The new worktree's backlog is watched too.
    r.write("Example-new/backlog/new/10-x.md", "# X\n");
    expect_change(&rx, "Example");

    r.project("Created", "");
    expect_change(&rx, "Created");
    r.write("Created/backlog/done/meta.md", "Merged");
    expect_change(&rx, "Created");
}

#[test]
fn stops_when_dropped() {
    let r = Repos::new();
    r.project("Example", "");
    let (watcher, rx) = start(&r);
    drop(watcher);
    r.write("Example/backlog/meta.md", "Changed");
    assert!(rx.recv_timeout(Duration::from_millis(500)).is_err());
}
