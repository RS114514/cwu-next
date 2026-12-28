use futures_util::{SinkExt, StreamExt};
use std::time::Duration;
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::Message;
use tokio_util::sync::CancellationToken;

const SEMICOLON_ESC: &str = "@%!semicolon@%!";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NeffosFrame {
    pub wait: String,
    pub namespace: String,
    pub room: String,
    pub event: String,
    pub is_error: bool,
    pub is_no_op: bool,
    pub body: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WsEvent {
    Connected,
    Disconnected,
    Update,
}

#[derive(Debug, Clone)]
pub struct NeffosConfig {
    pub url: String,
    pub namespace: String,
    pub ping_interval: Duration,
    pub pong_timeout: Duration,
    pub reconnect_delay: Duration,
}

impl NeffosConfig {
    pub fn for_dalaba(ws_url: impl Into<String>) -> Self {
        Self {
            url: ws_url.into(),
            namespace: "dalaba".to_string(),
            ping_interval: Duration::from_secs(45),
            pong_timeout: Duration::from_secs(2),
            reconnect_delay: Duration::from_secs(5),
        }
    }
}

fn esc(s: &str) -> String {
    s.replace(';', SEMICOLON_ESC)
}

fn unesc(s: &str) -> String {
    s.replace(SEMICOLON_ESC, ";")
}

pub fn encode_frame(frame: &NeffosFrame) -> String {
    let err = if frame.is_error { "1" } else { "0" };
    let noop = if frame.is_no_op { "1" } else { "0" };
    format!(
        "{};{};{};{};{};{};{}",
        frame.wait,
        esc(&frame.namespace),
        esc(&frame.room),
        esc(&frame.event),
        err,
        noop,
        frame.body
    )
}

pub fn decode_frame(raw: &str) -> Option<NeffosFrame> {
    if raw.is_empty() {
        return None;
    }
    let parts: Vec<&str> = raw.splitn(7, ';').collect();
    if parts.len() != 7 {
        return None;
    }
    Some(NeffosFrame {
        wait: parts[0].to_string(),
        namespace: unesc(parts[1]),
        room: unesc(parts[2]),
        event: unesc(parts[3]),
        is_error: parts[4] == "1",
        is_no_op: parts[5] == "1",
        body: parts[6].to_string(),
    })
}

pub struct NeffosClient;

impl NeffosClient {
    pub async fn run<F>(cfg: NeffosConfig, cancel: CancellationToken, mut on_event: F)
    where
        F: FnMut(WsEvent) + Send,
    {
        loop {
            if cancel.is_cancelled() {
                break;
            }
            let connected = Self::run_once(&cfg, &cancel, &mut on_event).await;
            if connected {
                on_event(WsEvent::Disconnected);
            }
            if cancel.is_cancelled() {
                break;
            }
            tokio::select! {
                _ = cancel.cancelled() => break,
                _ = tokio::time::sleep(cfg.reconnect_delay) => {}
            }
        }
    }

    async fn run_once<F>(cfg: &NeffosConfig, cancel: &CancellationToken, on_event: &mut F) -> bool
    where
        F: FnMut(WsEvent) + Send,
    {
        let connect_fut = connect_async(&cfg.url);
        let (mut ws, _) = match tokio::select! {
            _ = cancel.cancelled() => return false,
            res = tokio::time::timeout(Duration::from_secs(10), connect_fut) => {
                match res {
                    Ok(Ok(pair)) => pair,
                    _ => return false,
                }
            }
        } {
            pair => pair,
        };

        // Step 1: Send Neffos handshake "M"
        if ws.send(Message::Text("M".into())).await.is_err() {
            return false;
        }

        // Step 2: Wait for ack "A<id>" (reject "H<err>")
        let ack_ok = tokio::time::timeout(Duration::from_secs(10), async {
            while let Some(msg) = ws.next().await {
                match msg {
                    Ok(Message::Text(txt)) => {
                        if txt.starts_with('A') {
                            return true;
                        }
                        if txt.starts_with('H') {
                            return false;
                        }
                    }
                    Ok(Message::Ping(p)) => {
                        let _ = ws.send(Message::Pong(p)).await;
                    }
                    Ok(Message::Close(_)) | Err(_) => return false,
                    _ => {}
                }
            }
            false
        })
        .await
        .unwrap_or(false);

        if !ack_ok {
            return false;
        }

        // Step 3: Connect to namespace (e.g. "dalaba")
        let connect_frame = NeffosFrame {
            wait: "#1".to_string(),
            namespace: cfg.namespace.clone(),
            room: String::new(),
            event: "_OnNamespaceConnect".to_string(),
            is_error: false,
            is_no_op: false,
            body: String::new(),
        };
        if ws
            .send(Message::Text(encode_frame(&connect_frame).into()))
            .await
            .is_err()
        {
            return false;
        }

        // Step 4: Wait for namespace connect confirmation
        let ns_ok = tokio::time::timeout(Duration::from_secs(10), async {
            while let Some(msg) = ws.next().await {
                match msg {
                    Ok(Message::Text(txt)) => {
                        if let Some(frame) = decode_frame(&txt) {
                            let is_reply = frame.wait == "#1"
                                || frame.wait == "$1"
                                || frame.event == "_OnNamespaceConnected";
                            if is_reply {
                                return !frame.is_error;
                            }
                            if frame.namespace == cfg.namespace && frame.event == "update" {
                                on_event(WsEvent::Update);
                            }
                        }
                    }
                    Ok(Message::Ping(p)) => {
                        let _ = ws.send(Message::Pong(p)).await;
                    }
                    Ok(Message::Close(_)) | Err(_) => return false,
                    _ => {}
                }
            }
            false
        })
        .await
        .unwrap_or(false);

        if !ns_ok {
            return false;
        }

        on_event(WsEvent::Connected);

        // Step 5: Message + heartbeat loop
        let mut ping_timer = tokio::time::interval(cfg.ping_interval);
        ping_timer.tick().await; // consume immediate first tick
        let mut waiting_pong = false;
        let pong_deadline = tokio::time::sleep(Duration::from_secs(86400));
        tokio::pin!(pong_deadline);

        loop {
            tokio::select! {
                _ = cancel.cancelled() => {
                    let _ = ws.close(None).await;
                    return true;
                }
                _ = ping_timer.tick() => {
                    if ws.send(Message::Ping(Vec::new().into())).await.is_err() {
                        return true;
                    }
                    waiting_pong = true;
                    pong_deadline.as_mut().reset(tokio::time::Instant::now() + cfg.pong_timeout);
                }
                _ = &mut pong_deadline, if waiting_pong => {
                    let _ = ws.close(None).await;
                    return true;
                }
                msg = ws.next() => {
                    match msg {
                        Some(Ok(Message::Text(txt))) => {
                            if let Some(frame) = decode_frame(&txt) {
                                if frame.namespace == cfg.namespace && frame.event == "update" {
                                    on_event(WsEvent::Update);
                                }
                            }
                        }
                        Some(Ok(Message::Pong(_))) => {
                            waiting_pong = false;
                        }
                        Some(Ok(Message::Ping(p))) => {
                            let _ = ws.send(Message::Pong(p)).await;
                        }
                        Some(Ok(Message::Close(_))) | Some(Err(_)) | None => {
                            return true;
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;
    use tokio::sync::mpsc;

    #[test]
    fn frame_roundtrip_escapes_semicolons() {
        let f = NeffosFrame {
            wait: "#1".into(),
            namespace: "dalaba".into(),
            room: "a;b".into(),
            event: "update".into(),
            is_error: false,
            is_no_op: true,
            body: "payload;with;semi".into(),
        };
        let encoded = encode_frame(&f);
        assert_eq!(encoded, "#1;dalaba;a@%!semicolon@%!b;update;0;1;payload;with;semi");
        let decoded = decode_frame(&encoded).unwrap();
        assert_eq!(decoded, f);
    }

    #[tokio::test]
    async fn mock_neffos_handshake_and_update() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        let srv = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();

            // Expect "M"
            let m = ws.next().await.unwrap().unwrap();
            assert_eq!(m.into_text().unwrap(), "M");
            ws.send(Message::Text("Aclient123".into())).await.unwrap();

            // Expect namespace connect
            let c = ws.next().await.unwrap().unwrap();
            assert_eq!(c.into_text().unwrap(), "#1;dalaba;;_OnNamespaceConnect;0;0;");
            ws.send(Message::Text("$1;dalaba;;_OnNamespaceConnect;0;0;".into()))
                .await
                .unwrap();

            // Send update event
            ws.send(Message::Text(";dalaba;;update;0;0;{}".into()))
                .await
                .unwrap();

            // Keep open briefly then close
            tokio::time::sleep(Duration::from_millis(200)).await;
            let _ = ws.close(None).await;
        });

        let (tx, mut rx) = mpsc::unbounded_channel();
        let cancel = CancellationToken::new();
        let cancel_bg = cancel.clone();
        let cfg = NeffosConfig {
            url: format!("ws://{addr}/ws"),
            namespace: "dalaba".into(),
            ping_interval: Duration::from_secs(30),
            pong_timeout: Duration::from_secs(2),
            reconnect_delay: Duration::from_secs(10),
        };
        let task = tokio::spawn(async move {
            NeffosClient::run(cfg, cancel_bg, move |ev| {
                let _ = tx.send(ev);
            })
            .await;
        });

        let ev1 = tokio::time::timeout(Duration::from_secs(3), rx.recv())
            .await
            .unwrap()
            .unwrap();
        let ev2 = tokio::time::timeout(Duration::from_secs(3), rx.recv())
            .await
            .unwrap()
            .unwrap();
        assert_eq!(ev1, WsEvent::Connected);
        assert_eq!(ev2, WsEvent::Update);

        cancel.cancel();
        let _ = task.await;
        let _ = srv.await;
    }
}
