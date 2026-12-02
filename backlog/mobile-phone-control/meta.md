# Mobile phone control

Find a cheapest way to introduce mobile control of the slipway app running on the desktop:
- scan a qr code in desktop app to pair
- preferrably direct communication, without central server - do a search and present multiple options as a result here
- ability to switch between projects, create new features and browse them and to run terminal and take over it as a full screen experience in a way Claude Code do when synchronized with Claude mobile app with remote-control command
- preferrably PWA, to bypass store release process and dependency on Google and Apple - would need comparison here, with possible features, pros and cons.

## Plan

### Research: channels considered

The phone is used on mobile carrier data only: on the same Wi-Fi, the desktop app is at hand. Pairing may happen anywhere (scanning a QR), but every later connection goes over the carrier. A phone behind carrier NAT (CGNAT) and a desktop behind a home router cannot find each other without a machine on the internet; every option below needs one, native apps included.

| Option | Path on carrier data | Third party | Verdict |
|---|---|---|---|
| LAN HTTP or WebSocket server in the app | none | none | Out: same Wi-Fi only. Also plain HTTP: not a secure context (no service worker, no PWA), traffic not encrypted |
| Desktop-served PWA with its own CA | none | none | Out: same Wi-Fi only; installing and trusting a CA on the phone is clumsy and risky |
| Hosted PWA + WebRTC, offer built from the QR (ICE-lite on the desktop) | none | static host | Out: same Wi-Fi only |
| Tailscale + `tailscale serve` (HTTPS `*.ts.net`, PWA) | direct WireGuard, DERP relay fallback | Tailscale account and apps on both devices | Out: too many dependencies, takes the iOS VPN slot; no gain over Claude Code remote-control in the Slipway terminal |
| Headscale (own Tailscale control server) | as Tailscale | own VPS, Tailscale apps | Out: same app dependencies, and no free HTTPS certificates for a PWA |
| Own WireGuard (`boringtun`) with a port forward or a VPS hub | direct with a reachable home IP, else through the VPS | WireGuard app on the phone (VPN slot), port forward or VPS | Out: NAT traversal is the hard part and WireGuard does not do it; HTTPS for a PWA needs an own domain and DNS-01 |
| Hosted PWA + WebRTC with public signaling (e.g. Nostr relays) + STUN | direct when the NATs allow | signaling relay, STUN, TURN when carrier NAT blocks the direct path | Out: free TURN is not reliable; signaling and WebRTC (`str0m`) are custom code |
| Native app (Tauri v2 mobile) + iroh | direct after hole punching, relay fallback | iroh relay | Later: needs iOS signing ($99/year, or Xcode free provisioning re-signed every 7 days; AltStore automates it) and a mobile build. Same desktop endpoint, so it can be added later |
| **Hosted PWA + iroh (WASM)** | always through an iroh relay, encrypted end to end | iroh relay (n0 public; own `iroh-relay` later), static host | **Chosen**: no store, no signing, no VPN, no accounts; the relay only forwards ciphertext. Browsers cannot send UDP, so iroh in a browser never goes direct |

PWA vs native, for this feature:

| | PWA (chosen) | Native (Tauri v2 mobile) |
|---|---|---|
| Install | open a URL, Add to Home Screen; updates on each deploy | APK sideload on Android; iOS needs signing, TestFlight or re-signing every 7 days |
| Connection | relay only | direct most of the time |
| Code | `phone/` in plain JS, shared modules from `web/`, iroh built to WASM | a second Tauri app for iOS and Android |
| Background | iOS suspends it: reconnects when in the foreground | same, plus background modes needing review |
| Push notifications | iOS 16.4+ for installed PWAs only (not in scope) | yes (not in scope) |
| Trust | whoever controls the PWA host can ship code that gets the phone's key | the signing account |

Sources: MDN Secure contexts, web.dev "When to use HTTPS for local development", Tailscale `serve` docs, Chrome "Local Network Access" (June 2025), iroh docs "Wasm browser support" and "Public relays".

### Decisions

- **Channel**: iroh 1.x (`iroh = "1.5"`). The desktop runs an iroh endpoint with a persistent secret key; its public key (endpoint ID) is the desktop's identity. The phone runs iroh compiled to WASM in the PWA and reaches the desktop through the relay. ALPN `slipway/1`.
- **Relay**: n0's public relays by default (rate-limited, no SLA). An optional `relay_url` in `config.json` switches the desktop to an own `iroh-relay`; the pairing ticket carries the desktop's address with its relay URL, so the phone follows.
- **PWA host**: a static HTTPS site holding the repo's `web/` and `phone/` folders, so `phone/` imports `../web/...` shared modules and vendored libraries both locally and deployed. Deployed by a GitHub Actions workflow that builds the WASM. The PWA URL is a constant in the desktop app (`PHONE_URL`).
- **Pairing**: the desktop's **Phone** button shows one QR code, `<PHONE_URL>#pair=<ticket>`, where the ticket is the desktop's endpoint address and a one-time 128-bit secret, valid 10 minutes; a new QR replaces the previous secret. The fragment is never sent to the host. The same QR first opens the page in the phone browser (install instructions), then is scanned again from inside the installed app: on iOS an installed web app does not share storage with Safari, so pairing in Safari would be lost on install. The phone generates its own iroh key (IndexedDB), dials the desktop and sends the secret and a device name. The desktop saves the phone's endpoint ID as a paired device. Later connections are accepted only from paired IDs; **Unpair** on the desktop refuses the ID at once and closes its connections.
- **Phone scope**: switch projects, browse open features and the archive (description, phases, phase details), create a feature, and the terminal full screen. Not on the phone: merge, edit description, new project, instructions, repos folder, terminal command, the desktop's last view. The desktop enforces this with an allowlist of calls; anything else is refused.
- **Terminal**: one process per feature as now, now with several viewers (the desktop and any number of phone connections). Output goes to all viewers. The last 256 KiB of output are kept and replayed to a viewer that attaches, which also fixes the known limit that a webview reload loses the terminal's screen. **PTY size: last active wins**: the viewer that last attached, resized or typed sets the PTY size; full-screen programs such as Claude Code redraw on the resulting `SIGWINCH`. Input from all viewers goes to the one PTY. The phone terminal has a key row: Esc, Tab, Shift+Tab, Ctrl+C, arrows.
- **Protocol** (`crates/slipway-link`, shared by the desktop and the WASM client, tested natively): every request is one QUIC bi stream with length-prefixed frames. The first stream of a connection is `hello` (protocol version, optional pairing secret and device name). Then `call` (allowlisted command name and JSON args, one JSON result or error), `events` (the server pushes `change` and `terminal_exit` as JSON), and `terminal` (attach with size, then raw output down and input/resize frames up; closing the stream detaches). A protocol version mismatch is answered with an error the phone shows as "update Slipway or reload the app".
- **Phone UI testing**: no mobile browser runs in the container. The protocol and pairing are tested in Rust (native client against the server, direct addresses, no relay). The PWA is checked by hand on a real iPhone and Android phone; the phase result lists the checks.
- **Security**: the terminal is a shell on the desktop, so a paired phone is as powerful as an SSH key. The pairing secret is single use, expires, and is compared in constant time. The phone's key lies in IndexedDB as plain bytes (any WASM-held key does). The PWA host is trusted code: it must be an account the user controls, with 2FA. Unpair a lost phone from the desktop.
- **Host**: GitHub Pages from a public repo, deployed by a GitHub Actions workflow. The user and repo, and so `PHONE_URL` (`https://<user>.github.io/<repo>/phone/`), are given at phase 70; until then `PHONE_URL` is a placeholder.

## Host checks

WARNING: new Rust dependencies from crates.io: `iroh` 1.5, `iroh-tickets`, `iroh-relay` (dev, `server` feature), `qrcode`, `data-encoding`, `wasm-bindgen` 0.2.130, `wasm-bindgen-futures`, `js-sys`, `getrandom` 0.3; their build scripts run on `cargo build` (`ring` compiles C).
WARNING: new npm dev dependency `binaryen` (`wasm-opt`); `npm install` pulls it on the host.
WARNING: the desktop app now opens network connections: an iroh endpoint that connects to n0's public relays and `dns.iroh.link` (or `relay_url`), started when a phone is paired or **Phone** is opened, and accepts paired phones that can run commands in feature terminals.
WARNING: the desktop app writes a new file outside the project, `<app_config_dir>/phone.key` (the endpoint's secret key), and stores paired phones in `config.json`.
WARNING: `cargo run -p slipway-link --example test-server` binds a local relay and test endpoint on the host's network.
WARNING: `.github/workflows/phone.yml` runs on GitHub, not the host, but whoever controls `modestowicz/slipway` controls the code that `PHONE_URL` serves to paired phones, which can reach the desktop's terminals.
