//! Slipway core: names, phase files, the scan of a repos folder, creating, merging and removing features, and watching for changes.

mod git;
mod import;
mod phase;
mod scan;
mod watch;
mod write;

pub use git::{
    add_workflow, archive_dates, create_feature, create_project, find_git, merge_feature, remove_feature,
    restore_workflow, set_project_description, sort_archive,
};
pub use import::{Import, ImportFeature, ImportPhase, import_project};
pub use phase::{Phase, Status, parse_phase, sort_phases};
pub use scan::{Feature, Project, parse_meta, scan, scan_project, title_from_name};
pub use watch::{Watcher, watch};
pub use write::{INSTRUCTIONS, add_instructions, meta_text, phase_text, replace_instructions, write_atomic};

/// A project or feature name that is a valid folder and branch name on every platform.
pub fn valid_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else { return false };
    if !first.is_ascii_alphanumeric()
        || !chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
        || name.contains("..")
        || name.ends_with(".lock")
        || name.ends_with('.')
    {
        return false;
    }
    let stem = name.split('.').next().unwrap().to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.len() == 4
            && matches!(stem.as_bytes()[3], b'1'..=b'9'));
    !reserved
}

#[cfg(test)]
mod tests {
    use super::valid_name;

    #[test]
    fn names() {
        for ok in ["a", "Example", "new-feature", "v1.2_x", "COM0", "LPT10", "console"] {
            assert!(valid_name(ok), "{ok}");
        }
        for bad in [
            "",
            "-a",
            ".a",
            "_a",
            "a b",
            "a/b",
            "a\\b",
            "a..b",
            "a.lock",
            "a.",
            "ä",
            "con",
            "Nul.txt",
            "com1",
            "LPT9.md",
            "aux.tar.gz",
        ] {
            assert!(!valid_name(bad), "{bad}");
        }
    }
}
