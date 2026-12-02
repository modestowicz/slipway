//! A desktop stand-in for the phone WASM's Node test (`tests/phone/link.test.js`): a local HTTP relay (a browser
//! endpoint can only reach the desktop through a relay), an endpoint on it and a fake handler. Prints the pairing
//! ticket. Calls: `echo` returns its args. Terminals echo their input; Ctrl+D exits with code 3.

use std::collections::HashSet;
use std::net::Ipv4Addr;
use std::sync::{Arc, Mutex};

use iroh::endpoint::presets;
use iroh::{Endpoint, EndpointAddr, EndpointId, RelayMode, RelayUrl};
use iroh_relay::server::{RelayConfig, Server, ServerConfig};
use serde_json::{Value, json};
use slipway_link::{ALPN, Handler, Pairing, TerminalHandle, Ticket, serve};
use tokio::sync::broadcast;

type Sink = Mutex<Option<Box<dyn Fn(Vec<u8>) -> bool + Send>>>;

const SECRET: [u8; 16] = [9; 16];

struct Fake {
    paired: Mutex<HashSet<EndpointId>>,
    pairing: Mutex<Option<Pairing>>,
    events: broadcast::Sender<Value>,
}

impl Handler for Fake {
    fn authorize(&self, peer: EndpointId, secret: Option<&str>, _name: Option<&str>) -> Result<(), String> {
        if self.paired.lock().unwrap().contains(&peer) {
            return Ok(());
        }
        let mut pairing = self.pairing.lock().unwrap();
        match (secret, pairing.as_ref()) {
            (Some(s), Some(p)) if p.check(s) => {
                *pairing = None;
                self.paired.lock().unwrap().insert(peer);
                Ok(())
            }
            _ => Err("not paired".to_string()),
        }
    }

    fn call(&self, _peer: EndpointId, cmd: &str, args: Value) -> Result<Value, String> {
        match cmd {
            "echo" => {
                let _ = self.events.send(json!({"event": "change", "payload": args}));
                Ok(args)
            }
            _ => Err(format!("not allowed from a phone: {cmd}")),
        }
    }

    fn subscribe(&self) -> broadcast::Receiver<Value> {
        self.events.subscribe()
    }

    fn terminal(
        &self,
        _peer: EndpointId,
        project: &str,
        feature: &str,
        cols: u16,
        rows: u16,
        output: Box<dyn Fn(Vec<u8>) -> bool + Send>,
    ) -> Result<(u64, Box<dyn TerminalHandle>), String> {
        output(format!("{project}/{feature} {cols}x{rows}\r\n").into_bytes());
        let sink = Mutex::new(Some(output));
        Ok((1, Box::new(Echo { sink, events: self.events.clone() })))
    }
}

struct Echo {
    sink: Sink,
    events: broadcast::Sender<Value>,
}

impl TerminalHandle for Echo {
    fn write(&self, data: &[u8]) -> Result<(), String> {
        if data == b"\x04" {
            self.sink.lock().unwrap().take();
            let _ = self.events.send(json!({"event": "terminal_exit", "payload": {"id": 1, "code": 3}}));
        } else if let Some(sink) = self.sink.lock().unwrap().as_ref() {
            sink(data.to_vec());
        }
        Ok(())
    }

    fn resize(&self, cols: u16, rows: u16) -> Result<(), String> {
        if let Some(sink) = self.sink.lock().unwrap().as_ref() {
            sink(format!("resize {cols}x{rows}\r\n").into_bytes());
        }
        Ok(())
    }
}

#[tokio::main]
async fn main() {
    let mut config = ServerConfig::default();
    config.relay = Some(RelayConfig::new((Ipv4Addr::LOCALHOST, 0)));
    let relay = Server::spawn(config).await.unwrap();
    let url: RelayUrl = format!("http://{}", relay.http_addr().unwrap()).parse().unwrap();

    let endpoint = Endpoint::builder(presets::Minimal)
        .relay_mode(RelayMode::custom([url]))
        .alpns(vec![ALPN.to_vec()])
        .bind()
        .await
        .unwrap();
    endpoint.online().await;
    let fake = Fake {
        paired: Mutex::default(),
        pairing: Mutex::new(Some(Pairing::new(SECRET))),
        events: broadcast::channel(16).0,
    };
    let _server = serve(endpoint.clone(), Arc::new(fake));
    // As the desktop does: a browser cannot dial IP addresses.
    let addr = endpoint.addr();
    let addr = EndpointAddr::from_parts(addr.id, addr.addrs.into_iter().filter(|a| a.is_relay()));
    println!("{}", Ticket { addr, secret: SECRET });
    // Until the test kills it.
    std::future::pending::<()>().await;
}
