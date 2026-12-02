---
status: done
---
# Terminal viewers

Let several viewers share one feature's terminal process, replay recent output on attach, and size the PTY for the last active viewer. Desktop only in this phase; phase 40 adds phone viewers through the same functions.

- Move the terminal code out of `src-tauri/src/main.rs` into `src-tauri/src/terminal.rs` (the `Terminal` and `Terminals` types, `pty_size`, `shell_command`, the spawn and wait threads, kill on exit). `main.rs` keeps the three `#[tauri::command]` functions as thin wrappers.
- Viewers: replace `output: Arc<Mutex<Channel>>` with `Arc<Mutex<Viewers>>`:
  - `Viewers { list: HashMap<u64, Viewer>, buffer: VecDeque<u8>, active: u64 }`, `Viewer { send: Box<dyn Fn(Vec<u8>) -> bool + Send>, cols: u16, rows: u16 }`. `send` returns false when the viewer is gone; it is then removed.
  - Viewer id `0` is the desktop webview; `terminal_open` replaces it, as the channel is replaced today. Phone viewers take ids from a counter.
  - The reader thread appends each chunk to `buffer`, drops the oldest bytes beyond 256 KiB (`const REPLAY: usize = 256 * 1024`), then sends the chunk to every viewer. The exit note goes to every viewer.
- Functions in `terminal.rs`, used by the commands now and by the phone in phase 40:
  - `attach(app, project, feature, viewer_id, cols, rows, send) -> Result<u64, String>`: starts the process if none runs (as `terminal_open` does now), else adds or replaces the viewer, sends it the buffer as one chunk first, makes it active and resizes the PTY to its size. Returns the process id.
  - `write(app, project, feature, viewer_id, data)`: if the viewer is not the active one, makes it active and resizes the PTY to its stored size first, then writes.
  - `resize(app, project, feature, viewer_id, cols, rows)`: stores the viewer's size; resizes the PTY only if the viewer is active.
  - `detach(app, project, feature, viewer_id)`: removes the viewer. The process keeps running.
  - Resizes go through one helper that skips a resize to the PTY's current size.
- The buffer is replayed only to a viewer attaching to a running process. In the desktop UI, `terminal_open` is called only when its xterm has no running process, i.e. after a webview reload or a new process, so the desktop never gets output twice.
- Replay can start in the middle of an escape sequence: send `\x1b[0m` before the buffer. Full-screen programs redraw on the resize that follows; record in the result how Claude Code looks after a reload.
- `web/app.js`: no change expected; check that a reload, then **Terminal**, shows the earlier output.
- Tests in `tests/ui/app.test.js`:
  - after typing lines into the fake command, reload the page (`location.reload()`), click **Terminal**: the earlier lines are on the screen;
  - existing terminal tests still pass.
- README: the `terminal_open` row (replays the last 256 KiB to a reattaching UI, and sizes the PTY for the last active viewer), the Terminal section, and remove "reloading the webview loses the terminal's screen" from Known limits.
- Run `cargo test` and `npm run test:ui`.

## Result

- `src-tauri/src/terminal.rs` holds the terminal code: `Terminals`, `Terminal`, `Viewers`, `pty_size`, `shell_command`, and `attach`, `write`, `resize`, `detach`, `stop` (kill and wait, used by `merge_feature`) and `kill_all` (app exit). `main.rs` keeps `terminal_open`, `terminal_write` and `terminal_resize` as wrappers with viewer id `terminal::DESKTOP` (0).
- The viewer send type is `terminal::Sender`. `detach` is unused until phase 40 (`#[expect(dead_code)]`). The phone viewer id counter is left to phase 40, its only user.
- `Terminal::resize` skips a resize to the PTY's current size; `Terminal::activate` makes a viewer active and resizes to its stored size.
- Replay is sent under the viewers lock, so no live chunk comes between it and the attach; it starts with `\x1b[0m`.
- New UI test: after typing, reload, **Terminal**: the earlier lines show once (`hello` twice: echo and `cat`), and typing still works. `cargo test` and `npm run test:ui` (46 tests) pass.
- A reattach at the PTY's current size first resizes to one row less, so full-screen programs get a `SIGWINCH` and redraw over the replay.
- The desktop viewer's send ignores `Channel` errors and always reports the viewer present, as the old channel did: the UI does not reattach while its process runs.
- Claude Code after a reload (checked on `:99` with `claude` on its trust prompt, selection moved first): the same screen, selection included, redrawn once with no duplicated lines.
- Known limit, in the README: terminal modes set before the last 256 KiB (bracketed paste, mouse, cursor keys) are lost in a reloaded UI.
- `web/app.js` unchanged. README: `terminal_open`, `terminal_write`, `terminal_resize` rows, Terminal section, Known limits.

## Review

| Reported | Fixed |
|---|---|
| UI test can pass on the pre-reload page | Yes: waits until `.terminal` is gone before clicking Terminal |
| A removed active viewer keeps the PTY at its size; a failed desktop send drops the desktop for good | Yes: `resize` from any viewer takes over when the active one is gone; the desktop send always reports present |
| `attach` returns an error after adding the viewer when the resize fails | No: same as the old `terminal_open`, and a PTY resize failure is not expected |
| A failed resize in `write` drops the input | Yes: logged, input still written |
| Replay of a full buffer starts mid-sequence | Yes: a full buffer replays from its first line start |
| Waiter removes a newer process with the same key | Yes: removes only its own process id |
| Replay loses terminal modes set long ago | No: cannot be restored from output; documented in Known limits |
| Reattach at the same size sends no `SIGWINCH` | Yes: resizes to one row less first |
| Replay is sent under the global terminals lock | No: one 256 KiB send on attach; the resize needs the master, which is under that lock |
| Output copied once per viewer | No: `Channel` takes an owned `Vec`; one or two viewers |
| Unused `Default` on `Viewers` | Yes: removed |
