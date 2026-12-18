//! Client against server in one process: direct addresses, no relay, a fake handler.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use iroh::endpoint::presets;
use iroh::{Endpoint, EndpointAddr, EndpointId};
use serde_json::{Value, json};
use slipway_link::*;
use tokio::sync::broadcast;

type Sink = Box<dyn Fn(Vec<u8>) -> bool + Send>;

#[derive(Default)]
struct Fake {
    paired: Mutex<HashSet<EndpointId>>,
    pairing: Mutex<Option<Pairing>>,
    events: Mutex<Option<broadcast::Sender<Value>>>,
    sink: Mutex<Option<Sink>>,
    log: Arc<Mutex<Vec<String>>>,
}

impl Fake {
    fn broadcast(&self, event: Value) {
        self.events.lock().unwrap().as_ref().unwrap().send(event).unwrap();
    }

    fn drop_sink(&self) {
        self.sink.lock().unwrap().take();
    }

    fn output(&self, data: &[u8]) {
        assert!((self.sink.lock().unwrap().as_ref().unwrap())(data.to_vec()));
    }

    async fn wait_log(&self, line: &str) {
        let start = Instant::now();
        while !self.log.lock().unwrap().iter().any(|l| l == line) {
            assert!(start.elapsed() < Duration::from_secs(5), "no {line:?} in {:?}", self.log.lock().unwrap());
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }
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
            "echo" => Ok(args),
            _ => Err(format!("not allowed from a phone: {cmd}")),
        }
    }

    fn subscribe(&self) -> broadcast::Receiver<Value> {
        self.events.lock().unwrap().get_or_insert_with(|| broadcast::channel(16).0).subscribe()
    }

    fn terminal(
        &self,
        _peer: EndpointId,
        project: &str,
        feature: &str,
        cols: u16,
        rows: u16,
        output: Sink,
    ) -> Result<(u64, Box<dyn TerminalHandle>), String> {
        if feature == "missing" {
            return Err("no such feature".to_string());
        }
        self.log.lock().unwrap().push(format!("attach {project}/{feature} {cols}x{rows}"));
        *self.sink.lock().unwrap() = Some(output);
        Ok((7, Box::new(FakeHandle(self.log.clone()))))
    }
}

struct FakeHandle(Arc<Mutex<Vec<String>>>);

impl TerminalHandle for FakeHandle {
    fn write(&self, data: &[u8]) -> Result<(), String> {
        self.0.lock().unwrap().push(format!("write {}", String::from_utf8_lossy(data)));
        Ok(())
    }

    fn resize(&self, cols: u16, rows: u16) -> Result<(), String> {
        self.0.lock().unwrap().push(format!("resize {cols}x{rows}"));
        Ok(())
    }
}

impl Drop for FakeHandle {
    fn drop(&mut self) {
        self.0.lock().unwrap().push("detach".to_string());
    }
}

struct Setup {
    fake: Arc<Fake>,
    server: Server,
    addr: EndpointAddr,
    _endpoint: Endpoint,
}

const SECRET: [u8; 16] = [9; 16];

async fn setup() -> Setup {
    let endpoint = Endpoint::builder(presets::Minimal).alpns(vec![ALPN.to_vec()]).bind().await.unwrap();
    let fake = Arc::new(Fake::default());
    *fake.pairing.lock().unwrap() = Some(Pairing::new(SECRET));
    let addr = endpoint.addr();
    let server = serve(endpoint.clone(), fake.clone());
    Setup { fake, server, addr, _endpoint: endpoint }
}

async fn phone() -> Endpoint {
    Endpoint::builder(presets::Minimal).bind().await.unwrap()
}

async fn paired(s: &Setup) -> (Endpoint, Client) {
    let ep = phone().await;
    let client = Client::connect(&ep, s.addr.clone(), Some(SECRET), Some("Phone")).await.unwrap();
    (ep, client)
}

/// Sends `request` as the first stream on a raw connection; returns the reply and the close reason.
async fn first_stream(s: &Setup, request: &[u8]) -> (Option<Frame>, String) {
    let ep = phone().await;
    let conn = ep.connect(s.addr.clone(), ALPN).await.unwrap();
    let (mut send, mut recv) = conn.open_bi().await.unwrap();
    send.write_all(request).await.unwrap();
    send.finish().unwrap();
    let reply = read_frame(&mut recv).await.ok().flatten();
    let closed = tokio::time::timeout(Duration::from_secs(5), conn.closed()).await.expect("connection not closed");
    let reason = match closed {
        iroh::endpoint::ConnectionError::ApplicationClosed(c) => String::from_utf8_lossy(&c.reason).into_owned(),
        e => e.to_string(),
    };
    (reply, reason)
}

async fn json_frame(value: Value) -> Vec<u8> {
    let mut buf = Vec::new();
    write_json(&mut buf, &value).await.unwrap();
    buf
}

#[tokio::test(flavor = "multi_thread")]
async fn pairs_with_the_secret_then_connects_without_it() {
    let s = setup().await;
    let (ep, client) = paired(&s).await;
    assert!(s.fake.paired.lock().unwrap().contains(&ep.id()));
    client.close();
    Client::connect(&ep, s.addr.clone(), None, None).await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn refuses_a_wrong_reused_or_expired_secret_and_an_unknown_peer() {
    let s = setup().await;
    let ep = phone().await;
    assert_eq!(Client::connect(&ep, s.addr.clone(), Some([1; 16]), None).await.err().unwrap(), "not paired");
    assert_eq!(Client::connect(&ep, s.addr.clone(), None, None).await.err().unwrap(), "not paired");
    paired(&s).await;
    let reused = Client::connect(&phone().await, s.addr.clone(), Some(SECRET), None).await;
    assert_eq!(reused.err().unwrap(), "not paired");
    *s.fake.pairing.lock().unwrap() = Some(Pairing { secret: SECRET, expires: Instant::now() });
    let expired = Client::connect(&phone().await, s.addr.clone(), Some(SECRET), None).await;
    assert_eq!(expired.err().unwrap(), "not paired");

    let (reply, reason) = first_stream(&s, &json_frame(json!({"kind": "hello", "version": VERSION})).await).await;
    assert_eq!(reply, Some(Frame::Json(json!({"error": "not paired"}))));
    assert_eq!(reason, "not paired");
}

#[tokio::test(flavor = "multi_thread")]
async fn refuses_a_stream_before_hello() {
    let s = setup().await;
    let (reply, reason) = first_stream(&s, &json_frame(json!({"kind": "call", "cmd": "echo"})).await).await;
    assert_eq!(reply, Some(Frame::Json(json!({"error": "hello first"}))));
    assert_eq!(reason, "hello first");
}

#[tokio::test(flavor = "multi_thread")]
async fn refuses_another_version() {
    let s = setup().await;
    let hello = json!({"kind": "hello", "version": VERSION + 1, "secret": "09".repeat(16)});
    let (_, reason) = first_stream(&s, &json_frame(hello).await).await;
    assert!(reason.contains("update Slipway or reload the app"), "{reason}");
    assert!(s.fake.paired.lock().unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn refuses_an_oversized_frame() {
    let s = setup().await;
    let head = ((MAX_FRAME + 1) as u32).to_be_bytes();
    let (_, reason) = first_stream(&s, &[&head[..], &[0]].concat()).await;
    assert!(reason.contains("too large"), "{reason}");
}

#[tokio::test(flavor = "multi_thread")]
async fn calls() {
    let s = setup().await;
    let (_ep, client) = paired(&s).await;
    assert_eq!(client.call("echo", json!({"a": 1})).await.unwrap(), json!({"a": 1}));
    assert_eq!(client.call("merge", json!({})).await.err().unwrap(), "not allowed from a phone: merge");
}

#[tokio::test(flavor = "multi_thread")]
async fn events() {
    let s = setup().await;
    let (_ep, client) = paired(&s).await;
    let mut events = client.events().await.unwrap();
    let event = json!({"event": "change", "payload": {"project": "p"}});
    s.fake.broadcast(event.clone());
    assert_eq!(events.next().await, Some(event));
}

#[tokio::test(flavor = "multi_thread")]
async fn terminal() {
    let s = setup().await;
    let (_ep, client) = paired(&s).await;
    assert_eq!(client.terminal("p", "missing", 80, 24).await.err().unwrap(), "no such feature");

    let (id, mut input, mut output) = client.terminal("p", "f", 80, 24).await.unwrap();
    assert_eq!(id, 7);
    s.fake.wait_log("attach p/f 80x24").await;
    s.fake.output(b"hello");
    assert_eq!(output.next().await, Some(Output::Data(b"hello".to_vec())));
    input.write(b"ls\r").await.unwrap();
    input.resize(100, 30).await.unwrap();
    s.fake.wait_log("write ls\r").await;
    s.fake.wait_log("resize 100x30").await;

    // Another process's exit is not this one's.
    s.fake.broadcast(json!({"event": "terminal_exit", "payload": {"id": 6, "code": 1}}));
    s.fake.output(b"\r\n[process exited with code 3]\r\n");
    s.fake.broadcast(json!({"event": "terminal_exit", "payload": {"id": 7, "code": 3}}));
    assert_eq!(output.next().await, Some(Output::Data(b"\r\n[process exited with code 3]\r\n".to_vec())));
    assert_eq!(output.next().await, Some(Output::Exit(3)));
    assert_eq!(output.next().await, None);
    s.fake.wait_log("detach").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn exit_arrives_after_the_sink_closes() {
    let s = setup().await;
    let (_ep, client) = paired(&s).await;
    let (_, _input, mut output) = client.terminal("p", "f", 80, 24).await.unwrap();
    s.fake.wait_log("attach p/f 80x24").await;
    s.fake.output(b"bye");
    s.fake.drop_sink();
    tokio::time::sleep(Duration::from_millis(100)).await;
    s.fake.broadcast(json!({"event": "terminal_exit", "payload": {"id": 7, "code": 0}}));
    assert_eq!(output.next().await, Some(Output::Data(b"bye".to_vec())));
    assert_eq!(output.next().await, Some(Output::Exit(0)));
}

#[tokio::test(flavor = "multi_thread")]
async fn finishing_the_terminal_stream_detaches() {
    let s = setup().await;
    let (_ep, client) = paired(&s).await;
    let (_, mut input, mut output) = client.terminal("p", "f", 80, 24).await.unwrap();
    input.finish();
    s.fake.wait_log("detach").await;
    assert_eq!(output.next().await, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn disconnect_closes_the_connection() {
    let s = setup().await;
    let (ep, client) = paired(&s).await;
    s.server.disconnect(ep.id());
    let reason = tokio::time::timeout(Duration::from_secs(5), client.closed()).await.unwrap();
    assert_eq!(reason, "unpaired");
    s.fake.paired.lock().unwrap().remove(&ep.id());
    assert_eq!(Client::connect(&ep, s.addr.clone(), None, None).await.err().unwrap(), "not paired");
}

#[test]
fn ticket_round_trip() {
    let addr = EndpointAddr::new(iroh::SecretKey::from_bytes(&[3; 32]).public());
    let ticket = Ticket { addr, secret: [0xab; 16] };
    let text = ticket.to_string();
    assert!(text.chars().all(|c| c.is_ascii_alphanumeric() || c == '.'), "{text}");
    assert_eq!(text.parse::<Ticket>().unwrap(), ticket);
    assert!("garbage".parse::<Ticket>().is_err());
    assert!(format!("{text}x").parse::<Ticket>().is_err());
}

#[test]
fn pairing_check() {
    let p = Pairing::new(SECRET);
    assert!(p.check(&"09".repeat(16)));
    assert!(!p.check(&"09".repeat(15)));
    assert!(!p.check(&"09".repeat(17)));
    assert!(!p.check("zz"));
    assert!(!Pairing { secret: SECRET, expires: Instant::now() }.check(&"09".repeat(16)));
}

#[tokio::test(flavor = "multi_thread")]
async fn gives_up_on_a_desktop_that_does_not_answer() {
    // A UDP socket that never replies: the dial stalls, as with an offline desktop.
    let silent = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let id = Endpoint::builder(presets::Minimal).bind().await.unwrap().id();
    let addr = EndpointAddr::new(id).with_ip_addr(silent.local_addr().unwrap());
    let start = Instant::now();
    let result = Client::connect(&phone().await, addr, None, None).await;
    assert_eq!(result.err().unwrap(), "desktop not reachable");
    assert!(start.elapsed() < CONNECT_TIMEOUT + Duration::from_secs(5));
}
