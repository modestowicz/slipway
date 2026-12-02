//! The desktop's side: accepts phones and serves their streams through a `Handler`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use data_encoding::HEXLOWER_PERMISSIVE;
use iroh::endpoint::{Connection, RecvStream, SendStream};
use iroh::{Endpoint, EndpointId};
use serde_json::{Value, json};
use tokio::sync::broadcast::{self, error::RecvError};
use tokio::sync::mpsc;

use crate::{ALPN, Frame, PAIRING_TTL, Request, Resize, VERSION, err, read_frame, write_data, write_json};

/// How long a new connection has to say hello.
const HELLO_TIMEOUT: Duration = Duration::from_secs(10);
/// How long a terminal stream waits for the exit event after the output ends.
const EXIT_WAIT: Duration = Duration::from_secs(2);

/// What the desktop does for its phones. The calls run on a blocking thread.
pub trait Handler: Send + Sync + 'static {
    /// Runs with the live connections locked: it must not call `Server::disconnect`.
    /// Accepts a paired `peer`, or pairs it when `secret` (hex) is the open pairing's: then stores the device.
    fn authorize(&self, peer: EndpointId, secret: Option<&str>, name: Option<&str>) -> Result<(), String>;
    /// An allowlisted command.
    fn call(&self, peer: EndpointId, cmd: &str, args: Value) -> Result<Value, String>;
    /// The events for phones: `{"event", "payload"}`, including `terminal_exit` with the process `id` and `code`.
    fn subscribe(&self) -> broadcast::Receiver<Value>;
    /// Attaches a viewer that gets the output through `output` (false once nobody listens). Returns the process id
    /// and the handle, which detaches on drop.
    fn terminal(
        &self,
        peer: EndpointId,
        project: &str,
        feature: &str,
        cols: u16,
        rows: u16,
        output: Box<dyn Fn(Vec<u8>) -> bool + Send>,
    ) -> Result<(u64, Box<dyn TerminalHandle>), String>;
}

/// A phone's view of a terminal. Dropping it detaches.
pub trait TerminalHandle: Send {
    fn write(&self, data: &[u8]) -> Result<(), String>;
    fn resize(&self, cols: u16, rows: u16) -> Result<(), String>;
}

/// An open pairing: a one-time secret, valid for `PAIRING_TTL`. The handler clears it once used.
pub struct Pairing {
    pub secret: [u8; 16],
    pub expires: Instant,
}

impl Pairing {
    pub fn new(secret: [u8; 16]) -> Pairing {
        Pairing { secret, expires: Instant::now() + PAIRING_TTL }
    }

    /// Whether `candidate` (hex, as sent in hello) is the secret and the pairing has not expired. Compares in
    /// constant time.
    pub fn check(&self, candidate: &str) -> bool {
        let Ok(candidate) = HEXLOWER_PERMISSIVE.decode(candidate.as_bytes()) else { return false };
        let diff = self.secret.iter().zip(&candidate).fold(0, |acc, (a, b)| acc | (a ^ b));
        candidate.len() == self.secret.len() && diff == 0 && Instant::now() < self.expires
    }
}

/// The running server: its live connections by peer.
#[derive(Clone, Default)]
pub struct Server {
    conns: Arc<Mutex<HashMap<EndpointId, Vec<Connection>>>>,
}

impl Server {
    /// Closes the peer's connections, for **Unpair**. The handler removes the device first, so it cannot reconnect.
    pub fn disconnect(&self, peer: EndpointId) {
        for conn in self.conns.lock().unwrap().remove(&peer).unwrap_or_default() {
            conn.close(1u32.into(), b"unpaired");
        }
    }

    async fn connection(&self, conn: Connection, handler: Arc<dyn Handler>) {
        let peer = conn.remote_id();
        match self.hello(&conn, peer, &handler).await {
            Err(e) => conn.close(1u32.into(), e.as_bytes()),
            Ok(()) => {
                while let Ok((send, recv)) = conn.accept_bi().await {
                    tokio::spawn(stream(send, recv, peer, handler.clone()));
                }
            }
        }
        // Also after a failed hello: the connection may have been added before its reply failed.
        let mut conns = self.conns.lock().unwrap();
        if let Some(list) = conns.get_mut(&peer) {
            list.retain(|c| c.stable_id() != conn.stable_id());
            if list.is_empty() {
                conns.remove(&peer);
            }
        }
    }

    /// The first stream: authorizes the peer and adds the connection to the live ones. An error is replied before
    /// the caller closes the connection with it.
    async fn hello(&self, conn: &Connection, peer: EndpointId, handler: &Arc<dyn Handler>) -> Result<(), String> {
        // Only the wait for the request: once `authorize` runs, it must finish.
        let first = async {
            let (send, mut recv) = conn.accept_bi().await.map_err(err)?;
            Ok::<_, String>((send, request(&mut recv).await))
        };
        let (mut send, request) =
            tokio::time::timeout(HELLO_TIMEOUT, first).await.map_err(|_| "no hello".to_string())??;
        let result = match request {
            Ok(Request::Hello { version, secret, name }) if version == VERSION => {
                let handler = handler.clone();
                let conns = self.conns.clone();
                let conn = conn.clone();
                // Under the lock, so an unpair either refuses this peer or finds its connection to close.
                tokio::task::spawn_blocking(move || {
                    let mut conns = conns.lock().unwrap();
                    handler.authorize(peer, secret.as_deref(), name.as_deref())?;
                    conns.entry(peer).or_default().push(conn);
                    Ok(())
                })
                .await
                .map_err(err)?
            }
            Ok(Request::Hello { version, .. }) => {
                Err(format!("protocol version {version}, Slipway speaks {VERSION}: update Slipway or reload the app"))
            }
            Ok(_) => Err("hello first".to_string()),
            Err(e) => Err(e),
        };
        write_json(&mut send, &reply(result.clone().map(|_| json!(true)))).await?;
        let _ = send.finish();
        if result.is_err() {
            // Let the reply arrive before the connection closes.
            let _ = tokio::time::timeout(Duration::from_secs(5), send.stopped()).await;
        }
        result
    }
}

/// Starts accepting phones on `endpoint`, which must have `ALPN`. Needs tokio's multi-thread runtime (the terminal
/// input runs in `block_in_place`).
pub fn serve(endpoint: Endpoint, handler: Arc<dyn Handler>) -> Server {
    let server = Server::default();
    let s = server.clone();
    tokio::spawn(async move {
        while let Some(incoming) = endpoint.accept().await {
            let (s, handler) = (s.clone(), handler.clone());
            tokio::spawn(async move {
                if let Ok(conn) = incoming.await
                    && conn.alpn() == ALPN
                {
                    s.connection(conn, handler).await;
                }
            });
        }
    });
    server
}

pub(crate) fn reply(result: Result<Value, String>) -> Value {
    match result {
        Ok(value) => json!({"ok": value}),
        Err(e) => json!({"error": e}),
    }
}

async fn request(recv: &mut RecvStream) -> Result<Request, String> {
    match read_frame(recv).await? {
        Some(Frame::Json(v)) => serde_json::from_value(v).map_err(|e| format!("invalid request: {e}")),
        _ => Err("expected a request".to_string()),
    }
}

async fn stream(mut send: SendStream, mut recv: RecvStream, peer: EndpointId, handler: Arc<dyn Handler>) {
    // Dropping `send` finishes it.
    let _ = match request(&mut recv).await {
        Ok(Request::Call { cmd, args }) => {
            let result = tokio::task::spawn_blocking(move || handler.call(peer, &cmd, args)).await.map_err(err);
            write_json(&mut send, &reply(result.and_then(|r| r))).await
        }
        Ok(Request::Events) => events(&mut send, handler).await,
        Ok(Request::Terminal { project, feature, cols, rows }) => {
            terminal(&mut send, recv, peer, handler, project, feature, cols, rows).await
        }
        Ok(Request::Hello { .. }) => write_json(&mut send, &reply(Err("hello already done".to_string()))).await,
        Err(e) => write_json(&mut send, &reply(Err(e))).await,
    };
}

async fn events(send: &mut SendStream, handler: Arc<dyn Handler>) -> Result<(), String> {
    let mut rx = handler.subscribe();
    write_json(send, &reply(Ok(Value::Null))).await?;
    // Ends the stream when the phone goes away, also while no events come.
    let stopped = send.stopped();
    tokio::pin!(stopped);
    loop {
        tokio::select! {
            _ = &mut stopped => return Ok(()),
            event = rx.recv() => match event {
                Ok(event) => write_json(send, &event).await?,
                // Events were lost: the phone fetches its view again.
                Err(RecvError::Lagged(_)) => write_json(send, &json!({"event": "lagged"})).await?,
                Err(RecvError::Closed) => return Ok(()),
            },
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn terminal(
    send: &mut SendStream,
    mut recv: RecvStream,
    peer: EndpointId,
    handler: Arc<dyn Handler>,
    project: String,
    feature: String,
    cols: u16,
    rows: u16,
) -> Result<(), String> {
    // shortcut: unbounded, a phone that reads slower than the output grows it; bound it if that shows up.
    let (tx, mut output) = mpsc::unbounded_channel();
    // Before attaching, so the exit of a process that ends right away is not missed.
    let mut events = handler.subscribe();
    let h = handler.clone();
    let sink = Box::new(move |data| tx.send(data).is_ok());
    let attached = tokio::task::spawn_blocking(move || h.terminal(peer, &project, &feature, cols, rows, sink))
        .await
        .map_err(err)
        .and_then(|r| r);
    let (id, handle) = match attached {
        Ok(attached) => attached,
        Err(e) => return write_json(send, &reply(Err(e))).await,
    };
    write_json(send, &reply(Ok(id.into()))).await?;
    // Its own task, since a frame read is not safe to cancel in `select!`. It owns the handle: ending it detaches.
    let mut input = tokio::spawn(async move {
        while let Ok(Some(frame)) = read_frame(&mut recv).await {
            // A PTY write blocks while the program does not read its input.
            let done = tokio::task::block_in_place(|| match frame {
                Frame::Data(data) => handle.write(&data),
                Frame::Json(v) => match serde_json::from_value::<Resize>(v) {
                    Ok(Resize { resize: (cols, rows) }) => handle.resize(cols, rows),
                    // An unknown control frame, from a newer phone app.
                    Err(_) => Ok(()),
                },
            });
            if done.is_err() {
                break;
            }
        }
    });
    let is_exit = |e: &Value| e["event"] == "terminal_exit" && e["payload"]["id"] == id;
    let result = async {
        loop {
            tokio::select! {
                _ = &mut input => return Ok(()),
                data = output.recv() => match data {
                    Some(data) => write_data(send, &data).await?,
                    None => {
                        // The sink also closes when the process exits, maybe just before the exit event.
                        let exit = tokio::time::timeout(EXIT_WAIT, async {
                            loop {
                                match events.recv().await {
                                    Ok(e) if is_exit(&e) => return Some(e),
                                    Err(RecvError::Closed) => return None,
                                    _ => {}
                                }
                            }
                        });
                        return match exit.await {
                            Ok(Some(e)) => write_json(send, &json!({"exit": e["payload"]["code"]})).await,
                            _ => Ok(()),
                        };
                    }
                },
                event = events.recv() => match event {
                    Ok(e) if is_exit(&e) => {
                        // The exit note is sent before the event: deliver it first.
                        while let Ok(data) = output.try_recv() {
                            write_data(send, &data).await?;
                        }
                        return write_json(send, &json!({"exit": e["payload"]["code"]})).await;
                    }
                    Err(RecvError::Closed) => return Ok(()),
                    _ => {}
                },
            }
        }
    }
    .await;
    input.abort();
    result
}
