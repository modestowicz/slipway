---
status: done
---
# Core: adopt existing folders and commit meta.md

`slipway-core`: `create_project` creates a new folder or adopts an existing one, and always commits `backlog/meta.md`. See the decisions in `meta.md`.

## Changes

`crates/slipway-core/src/git.rs`, `create_project(repos, name, description)` (signature unchanged):

1. `valid_name` check as now. `root = repos.join(name)`.
2. `fs::create_dir(&root)`:
   - Ok: new folder. `git -C repos init -q -b main <name>`, create `backlog/`, write `backlog/meta.md` with `write_atomic`, `git add -- backlog/meta.md`, `git commit -q -m "Initialize <name>"`. On failure remove the whole folder, as now.
   - `AlreadyExists`: adopt (below). Other errors as now.
3. Adopt an existing path, checks in this order, each refusing with nothing changed:
   - Not a directory (`symlink_metadata`, so a symlink is refused too): `folder exists: <path>` as now.
   - `.git` is a dir and `backlog/meta.md` is a file: `project exists: <name>`.
   - No `.git`: `<path> is not a git repository: run git init -b main and commit first`.
   - `.git` is not a dir: `<path> is a git worktree or submodule, not a repository`.
   - `git symbolic-ref --short -q HEAD` must print `main`, else `the repository must be on branch main` (add `, not <branch>` when it printed one).
   - `git status --porcelain` must be empty, else `the repository has uncommitted or untracked changes`.
   Then create `backlog/` if missing, write `backlog/meta.md`, `git add -- backlog/meta.md`, `git commit -q -m "Add Slipway backlog"`.
   On failure after the checks, roll back only what this call made: `git rm --cached -q --ignore-unmatch -- backlog/meta.md` (ignore its error), remove `backlog/meta.md`, remove `backlog/` if this call created it. Return the original error.
4. Update the doc comment. Keep helpers private and small; split into a helper only if the function gets hard to read.

Also update the line in `CONTRIBUTING.md` that says the first commit is `--allow-empty` ("backlog files go in with the code"): describe the new commits and the adopt rules.

## Tests

`crates/slipway-core/tests/git.rs`:

- `creates_a_project_and_a_feature`: the first commit holds `backlog/meta.md` (`git ls-files` lists it); `git status --porcelain` is empty. Replace the "initial commit is empty" comment.
- `refuses_conflicts_and_bad_input`: `create_project` on `Example` now fails with `project exists`.
- New `adopts_a_clean_git_repo_on_main`: repo with one commit on `main` and an ignored file (`.gitignore`). After `create_project`: last commit `Add Slipway backlog` adds only `backlog/meta.md`; status is clean; `scan_project` finds it with the description. Also an unborn `main` (fresh `git init -b main`, no commits) works and gets the commit.
- New `refuses_folders_it_cannot_adopt`, each leaving the folder unchanged (no `backlog/` created): a plain folder without git (error mentions `git init`); a repo on `master` (error mentions `main`); detached `HEAD`; a staged change; an unstaged change; an untracked file; an untracked `backlog/meta.md` (content unchanged); a folder with a `.git` file; a plain file at the path.
- New `rolls_back_a_failed_adopt`: existing repo on `main` with a `pre-commit` hook that exits 1 (write it in `.git/hooks/`, executable; skip on Windows with `#[cfg(unix)]`). `create_project` fails; `backlog/` is gone, `git status --porcelain` matches the state before, the repo's `.git` is kept.

Run `cargo test`.

## Result

- `create_project` (`crates/slipway-core/src/git.rs`): a new folder now gets `git add -- backlog/meta.md` before the `Initialize <name>` commit (no more `--allow-empty`). `AlreadyExists` goes to a new private `adopt` helper that runs the checks in the planned order (not a folder or a symlink, `project exists`, no `.git`, `.git` not a folder, branch not `main` with `, not <branch>` when on one, dirty status), then writes and commits only `backlog/meta.md` as `Add Slipway backlog`. On failure it unstages and removes `backlog/meta.md`, and removes `backlog/` only if it created it.
- `CONTRIBUTING.md`: the first-commit line now describes both commits, the adopt rules and the rollback.
- Tests (`crates/slipway-core/tests/git.rs`): updated `creates_a_project_and_a_feature` (meta.md tracked, clean status), `refuses_conflicts_and_bad_input` (`project exists`), and the two merge tests that expected `?? backlog/` (now a clean status). Added `adopts_a_clean_git_repo_on_main` (with an ignored file and an unborn `main`), `refuses_folders_it_cannot_adopt` (all nine cases) and `rolls_back_a_failed_adopt` (`pre-commit` hook, unix only).
- `cargo test`: all pass. `cargo clippy` is not installed in the container, so it was not run.
- The test fixture `Repos::project` still makes the old empty first commit with an untracked `backlog/meta.md`; tests that use it only need a project on disk, so it is unchanged.

Review (`/code-review`) fixes:

- `adopt` now runs `git rev-parse --show-toplevel` and refuses unless it is the folder itself, so an empty or broken `.git` never makes git commit into a parent repository. It also passes on git's own errors (git missing, `safe.directory`), so a failing `symbolic-ref` after it means only a detached `HEAD`.
- A merge, cherry-pick, revert or rebase in progress (`MERGE_HEAD`, `CHERRY_PICK_HEAD`, `REVERT_HEAD`, `rebase-merge`, `rebase-apply` in `.git`) is refused, so the Slipway commit never finishes the user's merge.
- The clean check uses `git status --porcelain --untracked-files=all`, so `status.showUntrackedFiles=no` does not hide untracked files.
- `CONTRIBUTING.md`: the `create_project` command row and the adopt rules. `README.md`: the New project line no longer says the first commit is empty (phase 20 still adds the full adopt docs).
- Tests: `refuses_folders_it_cannot_adopt` adds the `showUntrackedFiles=no` and merge-in-progress cases; new `refuses_an_empty_git_folder_inside_another_repo`. `cargo test`: all pass.

## Review

| Reported | Fixed |
|---|---|
| An empty or invalid `.git` folder makes git use a parent repository, and the commit lands there | Yes |
| `git status --porcelain` hides untracked files with `status.showUntrackedFiles=no` | Yes |
| A pending merge with a clean status makes the Slipway commit a merge commit | Yes |
| `unwrap_or_default()` on `symbolic-ref` hides git errors behind the branch-main message | Yes: the `rev-parse --show-toplevel` check before it returns git's error |
| `CONTRIBUTING.md` command table still says error if the folder exists | Yes |
| `README.md` still says New project makes an empty first commit | Yes |
