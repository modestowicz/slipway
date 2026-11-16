//! `slipway`: checks backlog files and rewrites phase status for agents.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use slipway_core::{Status, check, set_status};

const USAGE: &str = "usage:
  slipway check [dir]                 check a backlog folder (default ./backlog)
  slipway status <file> <status>      set a phase status: todo, inprogress, blocked or done
  slipway hook                        Claude Code PostToolUse hook: check the backlog of the edited file";

fn main() -> ExitCode {
    let Ok(args) = std::env::args_os().skip(1).map(|a| a.into_string()).collect::<Result<Vec<_>, _>>() else {
        return fail("slipway: arguments must be UTF-8");
    };
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["check"] => run_check(Path::new("backlog")),
        ["check", dir] => run_check(Path::new(dir)),
        ["status", file, status] => match Status::parse(status) {
            None => fail(&format!("unknown status: {status} (todo, inprogress, blocked or done)")),
            Some(s) => match set_status(Path::new(file), s) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => fail(&format!("{file}: {e}")),
            },
        },
        ["hook"] => hook(),
        _ => fail(USAGE),
    }
}

fn fail(msg: &str) -> ExitCode {
    eprintln!("{msg}");
    ExitCode::FAILURE
}

/// `file: error` lines for a backlog folder.
fn errors(backlog: &Path) -> Result<Vec<String>, String> {
    let errors = check(backlog).map_err(|e| format!("{}: {e}", backlog.display()))?;
    Ok(errors.iter().map(|(file, e)| format!("{}: {e}", file.display())).collect())
}

fn run_check(backlog: &Path) -> ExitCode {
    match errors(backlog) {
        Ok(lines) if lines.is_empty() => ExitCode::SUCCESS,
        Ok(lines) => {
            lines.iter().for_each(|l| println!("{l}"));
            ExitCode::FAILURE
        }
        Err(e) => fail(&e),
    }
}

/// Exit 2 sends stderr back to the agent; exit 1 only shows it to the user.
fn hook() -> ExitCode {
    let mut input = String::new();
    let file = std::io::stdin()
        .read_to_string(&mut input)
        .ok()
        .and_then(|_| serde_json::from_str::<serde_json::Value>(&input).ok())
        .and_then(|v| v["tool_input"]["file_path"].as_str().map(PathBuf::from));
    let Some(file) = file else { return fail("slipway hook: no tool_input.file_path on stdin") };
    // Only a worktree's own backlog/, not any folder named backlog (a repos folder, src/backlog).
    let Some(backlog) = file.ancestors().skip(1).find(|dir| {
        dir.file_name() == Some("backlog".as_ref()) && dir.parent().is_some_and(|p| p.join(".git").exists())
    }) else {
        return ExitCode::SUCCESS;
    };
    match errors(backlog) {
        Ok(lines) if lines.is_empty() => ExitCode::SUCCESS,
        Ok(lines) => {
            eprintln!("Backlog errors, fix them:");
            lines.iter().for_each(|l| eprintln!("{l}"));
            ExitCode::from(2)
        }
        Err(e) => fail(&e),
    }
}
