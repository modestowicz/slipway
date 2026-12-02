//! Slipway link: the phone protocol over iroh. Frames, the pairing ticket, the client (native and WASM) and the
//! server (native only, the desktop plugs in a `Handler`).

mod client;
#[cfg(not(target_family = "wasm"))]
mod server;

use std::fmt;
use std::str::FromStr;
use std::time::Duration;

use data_encoding::BASE32_NOPAD;
use iroh::EndpointAddr;
use iroh_tickets::endpoint::EndpointTicket;
use serde::{Deserialize, Serialize};
use serde_json::Value;
#[cfg(test)]
use serde_json::json;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

pub use client::{Client, Events, Output, TerminalInput, TerminalOutput};
// Only for its `wasm_js` feature.
#[cfg(target_family = "wasm")]
use getrandom as _;
#[cfg(not(target_family = "wasm"))]
pub use server::{Handler, Pairing, Server, TerminalHandle, serve};

pub const ALPN: &[u8] = b"slipway/1";
pub const VERSION: u32 = 1;
pub const PAIRING_TTL: Duration = Duration::from_secs(10 * 60);
/// The largest frame payload; a larger length is an error.
pub const MAX_FRAME: usize = 1 << 20;

const JSON: u8 = 0;
const DATA: u8 = 1;

#[derive(Debug, PartialEq)]
pub enum Frame {
    Json(Value),
    Data(Vec<u8>),
}

pub async fn write_json(send: &mut (impl AsyncWrite + Unpin), value: &Value) -> Result<(), String> {
    write_frame(send, JSON, &serde_json::to_vec(value).unwrap()).await
}

/// Writes `data` as `Data` frames, split at `MAX_FRAME`.
pub async fn write_data(send: &mut (impl AsyncWrite + Unpin), data: &[u8]) -> Result<(), String> {
    for chunk in data.chunks(MAX_FRAME) {
        write_frame(send, DATA, chunk).await?;
    }
    Ok(())
}

async fn write_frame(send: &mut (impl AsyncWrite + Unpin), kind: u8, payload: &[u8]) -> Result<(), String> {
    if payload.len() > MAX_FRAME {
        return Err(format!("frame too large: {} bytes", payload.len()));
    }
    let len = (payload.len() as u32).to_be_bytes();
    send.write_all(&[len[0], len[1], len[2], len[3], kind]).await.map_err(err)?;
    send.write_all(payload).await.map_err(err)
}

/// Reads one frame: `u32` big-endian payload length, kind byte, payload. `None` at the end of the stream.
pub async fn read_frame(recv: &mut (impl AsyncRead + Unpin)) -> Result<Option<Frame>, String> {
    let mut head = [0; 5];
    if recv.read(&mut head[..1]).await.map_err(err)? == 0 {
        return Ok(None);
    }
    recv.read_exact(&mut head[1..]).await.map_err(err)?;
    let len = u32::from_be_bytes(head[..4].try_into().unwrap()) as usize;
    if len > MAX_FRAME {
        return Err(format!("frame too large: {len} bytes"));
    }
    let mut payload = vec![0; len];
    recv.read_exact(&mut payload).await.map_err(err)?;
    match head[4] {
        JSON => serde_json::from_slice(&payload).map(|v| Some(Frame::Json(v))).map_err(err),
        DATA => Ok(Some(Frame::Data(payload))),
        kind => Err(format!("unknown frame kind {kind}")),
    }
}

/// What the QR code carries after `#pair=`: the desktop's address and a one-time pairing secret.
#[derive(Debug, Clone, PartialEq)]
pub struct Ticket {
    pub addr: EndpointAddr,
    pub secret: [u8; 16],
}

/// `<EndpointTicket>.<secret as lowercase base32>`: URL-safe, the endpoint ticket has no `.`.
impl fmt::Display for Ticket {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let secret = BASE32_NOPAD.encode(&self.secret).to_ascii_lowercase();
        write!(f, "{}.{secret}", EndpointTicket::new(self.addr.clone()))
    }
}

impl FromStr for Ticket {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, String> {
        let invalid = || "invalid pairing ticket".to_string();
        let (addr, secret) = s.rsplit_once('.').ok_or_else(invalid)?;
        let addr: EndpointTicket = addr.parse().map_err(|_| invalid())?;
        let secret = BASE32_NOPAD.decode(secret.to_ascii_uppercase().as_bytes()).map_err(|_| invalid())?;
        Ok(Ticket { addr: addr.into(), secret: secret.try_into().map_err(|_| invalid())? })
    }
}

/// The first frame of every stream.
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Request {
    Hello {
        version: u32,
        /// The pairing secret, hex.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        secret: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    Call {
        cmd: String,
        #[serde(default)]
        args: Value,
    },
    Events,
    Terminal {
        project: String,
        feature: String,
        cols: u16,
        rows: u16,
    },
}

/// The terminal client's control frame.
#[derive(Serialize, Deserialize)]
struct Resize {
    resize: (u16, u16),
}

fn unreply(mut value: Value) -> Result<Value, String> {
    if let Some(ok) = value.get_mut("ok") {
        return Ok(ok.take());
    }
    Err(value.get("error").and_then(Value::as_str).unwrap_or("invalid reply").to_string())
}

fn err(e: impl fmt::Display) -> String {
    e.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::server::reply;

    #[tokio::test]
    async fn frames() {
        let mut buf = Vec::new();
        write_json(&mut buf, &json!({"a": 1})).await.unwrap();
        write_data(&mut buf, b"xy").await.unwrap();
        let mut r = &buf[..];
        assert_eq!(read_frame(&mut r).await.unwrap(), Some(Frame::Json(json!({"a": 1}))));
        assert_eq!(read_frame(&mut r).await.unwrap(), Some(Frame::Data(b"xy".to_vec())));
        assert_eq!(read_frame(&mut r).await.unwrap(), None);
    }

    #[tokio::test]
    async fn oversized_frame() {
        let head = ((MAX_FRAME + 1) as u32).to_be_bytes();
        let mut r = &[&head[..], &[DATA]].concat()[..];
        assert!(read_frame(&mut r).await.unwrap_err().contains("too large"));
    }

    #[tokio::test]
    async fn big_data_is_split() {
        let mut buf = Vec::new();
        write_data(&mut buf, &vec![7; MAX_FRAME + 3]).await.unwrap();
        let mut r = &buf[..];
        assert!(matches!(read_frame(&mut r).await.unwrap(), Some(Frame::Data(d)) if d.len() == MAX_FRAME));
        assert!(matches!(read_frame(&mut r).await.unwrap(), Some(Frame::Data(d)) if d.len() == 3));
    }

    #[test]
    fn replies() {
        assert_eq!(unreply(reply(Ok(json!(5)))), Ok(json!(5)));
        assert_eq!(unreply(reply(Err("no".into()))), Err("no".into()));
        assert!(unreply(json!({})).is_err());
    }
}
