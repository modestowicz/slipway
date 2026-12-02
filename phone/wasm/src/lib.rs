//! The PWA's iroh client: a `wasm-bindgen` wrapper over `slipway_link::Client`. Errors reject with a string.

use std::rc::Rc;

use iroh::endpoint::presets;
use iroh::{Endpoint, EndpointAddr, RelayMode, SecretKey};
use iroh_tickets::endpoint::EndpointTicket;
use js_sys::{Function, JSON, Promise, Uint8Array};
use slipway_link::{Client, Output, TerminalInput, Ticket};
use tokio::sync::Mutex;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::{future_to_promise, spawn_local};

// Only for its `wasm_js` feature.
use getrandom as _;

/// A new phone key, 32 bytes, for IndexedDB.
#[wasm_bindgen(js_name = generateKey)]
pub fn generate_key() -> Vec<u8> {
    SecretKey::generate().to_bytes().to_vec()
}

/// Connects with the phone's `key` to `addr_or_ticket`: a pairing ticket (from `#pair=`) pairs as `name`, a stored
/// address (`Session.address`) connects as a paired phone.
#[wasm_bindgen]
pub async fn connect(key: Vec<u8>, addr_or_ticket: String, name: Option<String>) -> Result<Session, String> {
    let key: [u8; 32] = key.try_into().map_err(|_| "the key must be 32 bytes".to_string())?;
    // Only a pairing ticket has a `.`: its error, not the address's, for a truncated one.
    let (addr, secret) = match addr_or_ticket.parse::<Ticket>() {
        Ok(ticket) => (ticket.addr, Some(ticket.secret)),
        Err(e) if addr_or_ticket.contains('.') => return Err(e),
        Err(_) => {
            let addr: EndpointTicket = addr_or_ticket.parse().map_err(|_| "invalid address".to_string())?;
            (addr.into(), None)
        }
    };
    let addr = slipway_link::dotless_addr(addr);
    let endpoint = Endpoint::builder(presets::N0)
        .relay_mode(RelayMode::Custom(slipway_link::n0_relays()))
        .secret_key(SecretKey::from_bytes(&key))
        .bind()
        .await
        .map_err(err)?;
    let client = Client::connect(&endpoint, addr.clone(), secret, name.as_deref()).await;
    match client {
        Ok(client) => {
            let client = Rc::new(client);
            // A connection that ends on its own also frees the key's endpoint, so a reconnect does not compete with it.
            let (c, ep) = (client.clone(), endpoint.clone());
            spawn_local(async move {
                c.closed().await;
                ep.close().await;
            });
            Ok(Session { client, addr, endpoint })
        }
        Err(e) => {
            endpoint.close().await;
            Err(e)
        }
    }
}

#[wasm_bindgen]
pub struct Session {
    client: Rc<Client>,
    addr: EndpointAddr,
    endpoint: Endpoint,
}

#[wasm_bindgen]
impl Session {
    /// The desktop's address to store and connect to later.
    #[wasm_bindgen(getter)]
    pub fn address(&self) -> String {
        EndpointTicket::new(self.addr.clone()).to_string()
    }

    /// Calls a desktop command with JSON-able `args`; resolves with its result.
    pub fn call(&self, cmd: String, args: JsValue) -> Promise {
        let client = self.client.clone();
        future_to_promise(async move {
            let args = if args.is_undefined() { serde_json::Value::Null } else { from_js(&args)? };
            to_js(&client.call(&cmd, args).await?)
        })
    }

    /// Calls `callback({event, payload})` for each desktop event; resolves once subscribed.
    #[wasm_bindgen(js_name = onEvent)]
    pub fn on_event(&self, callback: Function) -> Promise {
        let client = self.client.clone();
        future_to_promise(async move {
            let mut events = client.events().await?;
            spawn_local(async move {
                while let Some(event) = events.next().await {
                    if let Ok(event) = to_js(&event) {
                        let _ = callback.call1(&JsValue::NULL, &event);
                    }
                }
            });
            Ok(JsValue::UNDEFINED)
        })
    }

    /// Attaches to the feature's terminal, starting its process if none runs. `onData(Uint8Array)` gets the output.
    pub fn terminal(&self, project: String, feature: String, cols: u16, rows: u16, on_data: Function) -> Promise {
        let client = self.client.clone();
        future_to_promise(async move {
            let (_, input, mut output) = client.terminal(&project, &feature, cols, rows).await?;
            let (tx, rx) = tokio::sync::oneshot::channel();
            spawn_local(async move {
                let mut code = JsValue::NULL;
                while let Some(out) = output.next().await {
                    match out {
                        Output::Data(data) => {
                            let _ = on_data.call1(&JsValue::NULL, &Uint8Array::from(&data[..]));
                        }
                        Output::Exit(c) => code = (c as f64).into(),
                    }
                }
                let _ = tx.send(code);
            });
            // Resolves with the exit code, or `null` when detached or the connection ended.
            let exited = future_to_promise(async move { Ok(rx.await.unwrap_or(JsValue::NULL)) });
            Ok(Terminal { input: Rc::new(Mutex::new(input)), exited }.into())
        })
    }

    /// Calls `callback(reason)` once the connection ends: closed, `unpaired`, desktop offline, relay lost.
    #[wasm_bindgen(js_name = onClose)]
    pub fn on_close(&self, callback: Function) {
        let client = self.client.clone();
        spawn_local(async move {
            let reason = client.closed().await;
            let _ = callback.call1(&JsValue::NULL, &reason.into());
        });
    }

    /// Closes the connection and the phone's endpoint.
    pub fn close(&self) -> Promise {
        self.client.close();
        let endpoint = self.endpoint.clone();
        future_to_promise(async move {
            endpoint.close().await;
            Ok(JsValue::UNDEFINED)
        })
    }
}

#[wasm_bindgen]
pub struct Terminal {
    input: Rc<Mutex<TerminalInput>>,
    exited: Promise,
}

#[wasm_bindgen]
impl Terminal {
    pub fn write(&self, data: Vec<u8>) -> Promise {
        let input = self.input.clone();
        future_to_promise(async move {
            input.lock().await.write(&data).await?;
            Ok(JsValue::UNDEFINED)
        })
    }

    pub fn resize(&self, cols: u16, rows: u16) -> Promise {
        let input = self.input.clone();
        future_to_promise(async move {
            input.lock().await.resize(cols, rows).await?;
            Ok(JsValue::UNDEFINED)
        })
    }

    /// Detaches; the process keeps running.
    pub fn close(&self) -> Promise {
        let input = self.input.clone();
        future_to_promise(async move {
            input.lock().await.finish();
            Ok(JsValue::UNDEFINED)
        })
    }

    /// Resolves with the exit code, or `null` when detached or the connection ended.
    #[wasm_bindgen(getter)]
    pub fn exited(&self) -> Promise {
        self.exited.clone()
    }
}

fn from_js(value: &JsValue) -> Result<serde_json::Value, JsValue> {
    // `undefined` for a function or symbol, which `.into()` would throw on.
    let text = JSON::stringify(value).ok().and_then(|s| s.as_string()).ok_or("args are not JSON")?;
    serde_json::from_str(&text).map_err(|e| e.to_string().into())
}

fn to_js(value: &serde_json::Value) -> Result<JsValue, JsValue> {
    JSON::parse(&value.to_string())
}

fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
