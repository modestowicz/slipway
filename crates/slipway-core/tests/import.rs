mod common;

use std::fs;
use std::process::Command;
use std::sync::Once;

use common::Repos;
use slipway_core::{Import, ImportFeature, ImportPhase, import_project, parse_meta, parse_phase, scan_project};

/// The import runs git with the process environment, so the test identity is set there.
fn git_env() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        for (k, v) in [
            ("GIT_CONFIG_GLOBAL", "/dev/null"),
            ("GIT_CONFIG_NOSYSTEM", "1"),
            ("GIT_AUTHOR_NAME", "Test"),
            ("GIT_AUTHOR_EMAIL", "test@example.com"),
            ("GIT_COMMITTER_NAME", "Test"),
            ("GIT_COMMITTER_EMAIL", "test@example.com"),
        ] {
            // Safety: set once, before any git command in this test binary reads the environment.
            unsafe { std::env::set_var(k, v) };
        }
    });
}

fn git_out(dir: &std::path::Path, args: &[&str]) -> String {
    let out = Command::new("git").arg("-C").arg(dir).args(args).output().unwrap();
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

fn phase(file: &str, name: &str, description: &str, status: &str) -> ImportPhase {
    ImportPhase { file: file.into(), name: name.into(), description: description.into(), status: status.into() }
}

fn feature(name: &str, title: &str, phases: Vec<ImportPhase>) -> ImportFeature {
    ImportFeature { name: name.into(), title: title.into(), description: format!("About {title}"), phases }
}

fn plan(features: Vec<ImportFeature>) -> Import {
    Import { name: "Shop".into(), description: "A shop".into(), features }
}

fn entries(r: &Repos) -> Vec<String> {
    let mut names: Vec<String> =
        fs::read_dir(r.path()).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names
}

#[test]
fn imports_project_features_and_phases() {
    git_env();
    let r = Repos::new();
    let p = plan(vec![
        feature(
            "cart",
            "Cart",
            vec![phase("10-schema.md", "Schema", "Tables", "done"), phase("20-ui.md", "UI", "", "todo")],
        ),
        feature("checkout", "Checkout", vec![]),
    ]);
    let root = import_project(r.path(), &p).unwrap();
    assert_eq!(root, r.path().join("Shop"));
    assert_eq!(git_out(&root, &["log", "--format=%s", "main"]), "Initialize Shop");
    for (name, title) in [("cart", "Cart"), ("checkout", "Checkout")] {
        let wt = r.path().join(format!("Shop-{name}"));
        assert_eq!(git_out(&wt, &["branch", "--show-current"]), name);
        let meta = fs::read_to_string(wt.join(format!("backlog/{name}/meta.md"))).unwrap();
        assert_eq!(parse_meta(name, &meta), (title.to_string(), format!("About {title}")));
    }
    let dir = r.path().join("Shop-cart/backlog/cart");
    for (file, name, description, status) in
        [("10-schema.md", "Schema", "Tables", "done"), ("20-ui.md", "UI", "", "todo")]
    {
        let ph = parse_phase(file, &fs::read_to_string(dir.join(file)).unwrap());
        assert_eq!(ph.error, None);
        assert_eq!((ph.name.as_str(), ph.description.as_str(), ph.status.as_str()), (name, description, status));
    }
    let project = scan_project(r.path(), "Shop").unwrap().unwrap();
    let names: Vec<&str> = project.features.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names.len(), 2);
    assert!(names.contains(&"cart") && names.contains(&"checkout"));
}

#[test]
fn refuses_bad_plans_without_writing() {
    git_env();
    let r = Repos::new();
    r.write("Taken/file.txt", "x");
    let mut taken = plan(vec![]);
    taken.name = "Taken".into();
    let mut bad_name = plan(vec![]);
    bad_name.name = "a b".into();
    let mut empty_description = plan(vec![feature("cart", "Cart", vec![])]);
    empty_description.features[0].description = " ".into();
    let cases = [
        (taken, "folder exists"),
        (bad_name, "invalid project name"),
        (plan(vec![feature("cart", "Cart", vec![]), feature("cart", "Cart 2", vec![])]), "duplicate feature name"),
        (empty_description, "a feature needs a description"),
        (plan(vec![feature("cart", "Cart", vec![phase("10-a.md", "A", "", "started")])]), "status must be one of"),
        (plan(vec![feature("cart", "Cart", vec![phase("a.md", "A", "", "todo")])]), "file name is not"),
        (
            plan(vec![feature("cart", "Cart", vec![phase("10-a.md", "A\nB", "", "todo")])]),
            "phase name must be one line",
        ),
    ];
    let before = entries(&r);
    for (p, msg) in cases {
        let err = import_project(r.path(), &p).unwrap_err();
        assert!(err.contains(msg), "{err}");
        assert_eq!(entries(&r), before);
    }
}

#[test]
fn rolls_back_only_what_it_made() {
    git_env();
    let r = Repos::new();
    r.write("Shop-second/keep.txt", "mine");
    let err =
        import_project(r.path(), &plan(vec![feature("first", "First", vec![]), feature("second", "Second", vec![])]))
            .unwrap_err();
    assert!(err.starts_with("feature \"Second\":"), "{err}");
    assert!(err.ends_with("nothing was imported"), "{err}");
    assert!(!r.path().join("Shop").exists());
    assert!(!r.path().join("Shop-first").exists());
    assert_eq!(fs::read_to_string(r.path().join("Shop-second/keep.txt")).unwrap(), "mine");
}
