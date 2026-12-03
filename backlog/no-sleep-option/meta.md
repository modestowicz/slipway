# No sleep option

Slipway desktop app should have an option switch that would keep the OS awake, like caffeinate on Mac. To prevent stopping phases and disconnecting with phone app when AFK.

## Decisions

- **Keep awake** is a switch in the sidebar's top row, before **Phone**: a toggle button with `aria-pressed`, a coffee-cup icon, and a title that says its state.
- While it is on, Slipway keeps the system from idle sleep for the whole time the app runs, whether or not a terminal runs. The display can still turn off and lock (like `caffeinate -i`).
- It is one global setting, `keep_awake` in `config.json`, applied on start and when toggled. A phone cannot see or change it.
- The [`keepawake`](https://crates.io/crates/keepawake) crate (MIT) does the work: an IOKit power assertion on macOS, `SetThreadExecutionState` on Windows, a systemd-logind idle inhibitor over D-Bus (`zbus`) on Linux. It is a new dependency: per-platform code by hand would be more code to maintain.
- If the OS refuses, the switch stays off, the setting is not saved, and the error shows in the error bar. In this container there is no D-Bus, so only the error path can be tested here; the on path needs a check on the real platforms.

## Host check

WARNING: New dependency `keepawake` 0.6.1 (MIT) in `src-tauri/Cargo.toml`, which adds 36 crates to `Cargo.lock` (zbus, the async-io family, derive_builder/darling, objc2-io-kit, uds_windows). Two have build scripts, both read: `async-io` probes the rustc version with autocfg; `keepawake`'s does nothing without its `bin` feature, which is off. No network access at build time.
WARNING: At run time, with Keep awake on, the app changes the host's power management: an IOKit assertion on macOS, `SetThreadExecutionState` on Windows, and a logind idle inhibitor over the system D-Bus on Linux. It is released when the switch goes off or the app quits. No network access and no file access beyond `config.json`.
