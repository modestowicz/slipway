//! Phone access: the iroh endpoint, pairing and paired devices, and the `Handler` that serves phones.

use std::fs;
use std::io::{self, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use iroh::endpoint::presets;
use iroh::{Endpoint, EndpointAddr, EndpointId, RelayMode, SecretKey};
use qrcode::QrCode;
use qrcode::render::svg;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use slipway_link::{ALPN, Handler, PAIRING_TTL, Pairing, Server, TerminalHandle, Ticket};
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::broadcast;

use crate::{
    create_feature, get_archive, get_feature, list_features, list_projects, merge_feature, read_config, remove_feature,
    set_feature_description, terminal, update_config,
};

/// Where the phone app is served; the QR code opens it with the pairing ticket.
const PHONE_URL: &str = "https://modestowicz.github.io/slipway/phone/";
/// How long `phone_pair` waits for the relay, so the ticket carries its URL. Without it the phone looks the relay up.
const ONLINE_TIMEOUT: Duration = Duration::from_secs(10);

/// A paired phone.
#[derive(Clone, Serialize, Deserialize)]
pub struct Device {
    /// The phone's endpoint ID.
    pub id: String,
    pub name: String,
    /// Seconds since the epoch.
    pub paired_at: u64,
}

pub struct Phone {
    /// The events for phones: `{"event", "payload"}`.
    events: broadcast::Sender<Value>,
    /// Async lock: held while the endpoint binds, so two calls do not bind two.
    running: tokio::sync::Mutex<Option<(Endpoint, Server)>>,
    pairing: Mutex<Option<Pairing>>,
}

impl Default for Phone {
    fn default() -> Phone {
        Phone { events: broadcast::channel(256).0, running: Default::default(), pairing: Default::default() }
    }
}

/// Emits to the webview and to the phones.
pub fn emit(app: &AppHandle, event: &str, payload: Value) {
    let _ = app.emit(event, &payload);
    let _ = app.state::<Phone>().events.send(json!({"event": event, "payload": payload}));
}

/// Debug builds only: `SLIPWAY_RELAY=disabled` binds without relay or address lookup, for tests without network.
fn relay_disabled() -> bool {
    cfg!(debug_assertions) && std::env::var("SLIPWAY_RELAY").as_deref() == Ok("disabled")
}

/// The endpoint's key: its ID is what paired phones dial. A broken file is an error, since replacing it unpairs
/// every phone.
fn secret_key(app: &AppHandle) -> Result<SecretKey, String> {
    let path = app.path().app_config_dir().map_err(|e| e.to_string())?.join("phone.key");
    match fs::read(&path) {
        Ok(bytes) => match <[u8; 32]>::try_from(bytes) {
            Ok(bytes) => Ok(SecretKey::from_bytes(&bytes)),
            Err(_) => Err(format!(
                "{}: not a 32-byte key. Delete it to make a new one, which unpairs every phone",
                path.display()
            )),
        },
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let mut bytes = [0; 32];
            getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
            fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
            // Written whole, then renamed, so a failed write does not leave a broken key.
            let tmp = path.with_extension("key.tmp");
            let mut options = fs::OpenOptions::new();
            options.write(true).create(true).truncate(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            options
                .open(&tmp)
                .and_then(|mut f| f.write_all(&bytes).and_then(|()| f.sync_all()))
                .and_then(|()| fs::rename(&tmp, &path))
                .map_err(|e| format!("{}: {e}", path.display()))?;
            Ok(SecretKey::from_bytes(&bytes))
        }
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// Starts the endpoint unless it runs. A failed start is retried on the next call.
pub async fn start(app: &AppHandle) -> Result<Endpoint, String> {
    let state = app.state::<Phone>();
    let mut running = state.running.lock().await;
    if let Some((endpoint, _)) = &*running {
        return Ok(endpoint.clone());
    }
    let key = secret_key(app)?;
    let builder = match relay_disabled() {
        true => Endpoint::builder(presets::Minimal),
        false => match read_config(app)?.relay_url {
            Some(url) => {
                let url = url.parse().map_err(|e| format!("relay_url {url}: {e}"))?;
                Endpoint::builder(presets::N0).relay_mode(RelayMode::custom([slipway_link::dotless(&url)]))
            }
            None => Endpoint::builder(presets::N0).relay_mode(RelayMode::Custom(slipway_link::n0_relays())),
        },
    };
    let endpoint = builder
        .secret_key(key)
        .alpns(vec![ALPN.to_vec()])
        .bind()
        .await
        .map_err(|e| format!("Could not start the phone connection: {e}"))?;
    let server = slipway_link::serve(endpoint.clone(), Arc::new(PhoneHandler(app.clone())));
    *running = Some((endpoint.clone(), server));
    Ok(endpoint)
}

/// Opens a new pairing, replacing an open one. Returns the URL for the QR code, the code as SVG, and its validity.
#[tauri::command]
pub async fn phone_pair(app: AppHandle) -> Result<Value, String> {
    let endpoint = start(&app).await?;
    if !relay_disabled() {
        let _ = tokio::time::timeout(ONLINE_TIMEOUT, endpoint.online()).await;
    }
    // A browser cannot dial IP addresses: only the relay goes in the ticket.
    let addr = endpoint.addr();
    let addr = EndpointAddr::from_parts(addr.id, addr.addrs.into_iter().filter(|a| a.is_relay()));
    let mut secret = [0; 16];
    getrandom::fill(&mut secret).map_err(|e| e.to_string())?;
    *app.state::<Phone>().pairing.lock().unwrap() = Some(Pairing::new(secret));
    let url = format!("{PHONE_URL}#pair={}", Ticket { addr, secret });
    let svg = QrCode::new(&url).map_err(|e| e.to_string())?.render::<svg::Color>().min_dimensions(240, 240).build();
    Ok(json!({"url": url, "svg": svg, "ttl": PAIRING_TTL.as_secs()}))
}

#[tauri::command(async)]
pub fn list_devices(app: AppHandle) -> Result<Vec<Device>, String> {
    Ok(read_config(&app)?.devices)
}

/// Removes the device before closing its connections, so it cannot reconnect in between.
#[tauri::command]
pub async fn unpair_device(app: AppHandle, id: String) -> Result<(), String> {
    update_config(&app, |c| c.devices.retain(|d| d.id != id))?;
    if let (Some((_, server)), Ok(peer)) = (&*app.state::<Phone>().running.lock().await, id.parse::<EndpointId>()) {
        server.disconnect(peer);
    }
    Ok(())
}

struct PhoneHandler(AppHandle);

/// Phone terminal viewers; 0 is the desktop's.
static NEXT_VIEWER: AtomicU64 = AtomicU64::new(1);

impl Handler for PhoneHandler {
    fn authorize(&self, peer: EndpointId, secret: Option<&str>, name: Option<&str>) -> Result<(), String> {
        let id = peer.to_string();
        // The peer is not trusted yet: it does not get local paths from the error.
        let settings = |e: String| {
            eprintln!("phone: {e}");
            "Slipway could not read or save its settings".to_string()
        };
        if read_config(&self.0).map_err(settings)?.devices.iter().any(|d| d.id == id) {
            return Ok(());
        }
        let state = self.0.state::<Phone>();
        let mut pairing = state.pairing.lock().unwrap();
        if !secret.is_some_and(|s| pairing.as_ref().is_some_and(|p| p.check(s))) {
            return Err("This phone is not paired: scan the QR code in Slipway's Phone dialog".to_string());
        }
        let name: String = name.unwrap_or_default().trim().chars().take(50).collect();
        let name = match name.trim_end() {
            "" => "Phone".to_string(),
            n => n.to_string(),
        };
        let paired_at = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let device = Device { id: id.clone(), name: name.clone(), paired_at };
        update_config(&self.0, |c| c.devices.push(device)).map_err(settings)?;
        *pairing = None;
        let _ = self.0.emit("phone_paired", json!({"id": id, "name": name}));
        Ok(())
    }

    fn call(&self, _peer: EndpointId, cmd: &str, args: Value) -> Result<Value, String> {
        let app = self.0.clone();
        let arg = |key: &str| args[key].as_str().map(String::from).ok_or_else(|| format!("{cmd}: missing {key}"));
        // Local paths stay on the desktop: the phone does not use them.
        let without_path = |mut v: Value| {
            match &mut v {
                Value::Array(items) => items.iter_mut().for_each(|f| _ = f.as_object_mut().map(|f| f.remove("path"))),
                Value::Object(f) => _ = f.remove("path"),
                _ => {}
            }
            v
        };
        Ok(match cmd {
            "list_projects" => json!(list_projects(app)?),
            "list_features" => without_path(json!(list_features(app, arg("project")?)?)),
            "get_feature" => without_path(get_feature(app, arg("project")?, arg("feature")?)?),
            "get_archive" => without_path(get_archive(app, arg("project")?)?),
            "create_feature" => {
                create_feature(app, arg("project")?, arg("name")?, arg("title")?, arg("description")?)?;
                Value::Null
            }
            "set_feature_description" => {
                set_feature_description(app, arg("project")?, arg("feature")?, arg("description")?)?;
                Value::Null
            }
            // Both stop the feature's terminal: a phone attached to it sees the exit.
            "merge_feature" => {
                merge_feature(app, arg("project")?, arg("feature")?)?;
                Value::Null
            }
            "remove_feature" => {
                remove_feature(app, arg("project")?, arg("feature")?)?;
                Value::Null
            }
            _ => return Err(format!("not allowed from a phone: {cmd}")),
        })
    }

    fn subscribe(&self) -> broadcast::Receiver<Value> {
        self.0.state::<Phone>().events.subscribe()
    }

    fn terminal(
        &self,
        _peer: EndpointId,
        project: &str,
        feature: &str,
        cols: u16,
        rows: u16,
        output: terminal::Sender,
    ) -> Result<(u64, Box<dyn TerminalHandle>), String> {
        // `""` is the main worktree's terminal, which the phone does not offer.
        if feature.is_empty() {
            return Err("unknown feature".into());
        }
        let viewer = NEXT_VIEWER.fetch_add(1, Ordering::Relaxed);
        let (project, feature) = (project.to_string(), feature.to_string());
        let id = terminal::attach(&self.0, project.clone(), feature.clone(), viewer, cols, rows, output)?;
        Ok((id, Box::new(PhoneTerminal { app: self.0.clone(), project, feature, viewer })))
    }
}

struct PhoneTerminal {
    app: AppHandle,
    project: String,
    feature: String,
    viewer: u64,
}

impl TerminalHandle for PhoneTerminal {
    fn write(&self, data: &[u8]) -> Result<(), String> {
        terminal::write(&self.app, self.project.clone(), self.feature.clone(), self.viewer, data)
    }

    fn resize(&self, cols: u16, rows: u16) -> Result<(), String> {
        terminal::resize(&self.app, self.project.clone(), self.feature.clone(), self.viewer, cols, rows)
    }
}

impl Drop for PhoneTerminal {
    fn drop(&mut self) {
        terminal::detach(&self.app, self.project.clone(), self.feature.clone(), self.viewer);
    }
}
