//! The phone's side: native for the tests, WASM in the PWA.

use iroh::endpoint::{Connection, ConnectionError, RecvStream, SendStream};
use iroh::{Endpoint, EndpointAddr};
use serde_json::Value;

use crate::{ALPN, Frame, Request, Resize, VERSION, err, read_frame, unreply, write_data, write_json};

/// How long `Client::connect` waits for the dial and the hello before it gives up.
pub const CONNECT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(15);

/// A connection to the desktop that has said hello.
pub struct Client {
    conn: Connection,
}

impl Client {
    /// Connects and says hello: with the ticket's `secret` (and a device `name`) to pair, without it as a paired
    /// phone. Fails with `desktop not reachable` after `CONNECT_TIMEOUT`: an offline desktop can stall the dial.
    pub async fn connect(
        endpoint: &Endpoint,
        addr: EndpointAddr,
        secret: Option<[u8; 16]>,
        name: Option<&str>,
    ) -> Result<Client, String> {
        let hello = async {
            let conn = endpoint.connect(addr, ALPN).await.map_err(err)?;
            let client = Client { conn };
            let secret = secret.map(|s| data_encoding::HEXLOWER.encode(&s));
            client.request(&Request::Hello { version: VERSION, secret, name: name.map(str::to_string) }).await?;
            Ok(client)
        };
        n0_future::time::timeout(CONNECT_TIMEOUT, hello).await.map_err(|_| "desktop not reachable".to_string())?
    }

    /// Calls an allowlisted desktop command.
    pub async fn call(&self, cmd: &str, args: Value) -> Result<Value, String> {
        self.request(&Request::Call { cmd: cmd.to_string(), args }).await
    }

    /// Subscribes to the desktop's `change` and `terminal_exit` events.
    pub async fn events(&self) -> Result<Events, String> {
        let (_, mut recv) = self.open(&Request::Events).await?;
        self.read_reply(&mut recv).await?;
        Ok(Events { recv })
    }

    /// Attaches to the feature's terminal, starting its process if none runs. Returns the process id.
    pub async fn terminal(
        &self,
        project: &str,
        feature: &str,
        cols: u16,
        rows: u16,
    ) -> Result<(u64, TerminalInput, TerminalOutput), String> {
        let request = Request::Terminal { project: project.into(), feature: feature.into(), cols, rows };
        let (send, mut recv) = self.open(&request).await?;
        let id = self.read_reply(&mut recv).await?.as_u64().ok_or("invalid reply")?;
        Ok((id, TerminalInput { send }, TerminalOutput { recv }))
    }

    /// Closes the connection.
    pub fn close(&self) {
        self.conn.close(0u32.into(), b"closed");
    }

    /// Waits until the connection closes, and returns why: the desktop's reason, such as `unpaired`, or the error.
    pub async fn closed(&self) -> String {
        reason(self.conn.closed().await)
    }

    /// Opens a stream and writes its request.
    async fn open(&self, request: &Request) -> Result<(SendStream, RecvStream), String> {
        let (mut send, recv) = self.conn.open_bi().await.map_err(|e| self.error(e))?;
        write_json(&mut send, &serde_json::to_value(request).unwrap()).await.map_err(|e| self.error(e))?;
        // Nothing else goes up a stream with a single reply.
        if !matches!(request, Request::Terminal { .. }) {
            let _ = send.finish();
        }
        Ok((send, recv))
    }

    async fn request(&self, request: &Request) -> Result<Value, String> {
        let (_, mut recv) = self.open(request).await?;
        self.read_reply(&mut recv).await
    }

    async fn read_reply(&self, recv: &mut RecvStream) -> Result<Value, String> {
        match read_frame(recv).await {
            Ok(Some(Frame::Json(v))) => unreply(v),
            Ok(_) => Err("no reply".to_string()),
            Err(e) => Err(self.error(e)),
        }
    }

    /// The connection's close reason when it is closed, else `e`: a refused hello closes it with the error.
    fn error(&self, e: impl std::fmt::Display) -> String {
        self.conn.close_reason().map_or_else(|| e.to_string(), reason)
    }
}

fn reason(e: ConnectionError) -> String {
    match e {
        ConnectionError::ApplicationClosed(c) => String::from_utf8_lossy(&c.reason).into_owned(),
        e => e.to_string(),
    }
}

/// The desktop's events, as `{"event", "payload"}`.
pub struct Events {
    recv: RecvStream,
}

impl Events {
    /// The next event; `None` when the stream or connection ends.
    pub async fn next(&mut self) -> Option<Value> {
        match read_frame(&mut self.recv).await {
            Ok(Some(Frame::Json(v))) => Some(v),
            _ => None,
        }
    }
}

/// Input and resize to the terminal. Finishing or dropping it detaches.
pub struct TerminalInput {
    send: SendStream,
}

impl TerminalInput {
    pub async fn write(&mut self, data: &[u8]) -> Result<(), String> {
        write_data(&mut self.send, data).await
    }

    pub async fn resize(&mut self, cols: u16, rows: u16) -> Result<(), String> {
        write_json(&mut self.send, &serde_json::to_value(Resize { resize: (cols, rows) }).unwrap()).await
    }

    /// Detaches from the terminal; the process keeps running.
    pub fn finish(&mut self) {
        let _ = self.send.finish();
    }
}

#[derive(Debug, PartialEq)]
pub enum Output {
    Data(Vec<u8>),
    /// The process exited with this code.
    Exit(i64),
}

pub struct TerminalOutput {
    recv: RecvStream,
}

impl TerminalOutput {
    /// The next output; `None` when the stream ends without an exit (detached, or the connection closed).
    pub async fn next(&mut self) -> Option<Output> {
        match read_frame(&mut self.recv).await {
            Ok(Some(Frame::Data(d))) => Some(Output::Data(d)),
            Ok(Some(Frame::Json(v))) => v["exit"].as_i64().map(Output::Exit),
            _ => None,
        }
    }
}
