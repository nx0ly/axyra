use std::sync::Arc;
use futures_util::{stream::{SplitSink, SplitStream}, SinkExt, StreamExt};
use tokio::{net::{TcpListener, TcpStream}, sync::Mutex};
use tokio_tungstenite::{accept_async, tungstenite::Message, WebSocketStream};

type Ws = WebSocketStream<TcpStream>;

struct WaitingClient {
    peer_tx: tokio::sync::oneshot::Sender<Ws>,
}

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("0.0.0.0:8080")
        .await
        .expect("bind failed");
    println!("Listening on 0.0.0.0:8080");

    let waiting: Arc<Mutex<Option<WaitingClient>>> = Arc::new(Mutex::new(None));

    loop {
        let (stream, addr) = listener.accept().await.unwrap();
        let waiting = waiting.clone();

        tokio::spawn(async move {
            println!("TCP connect: {}", addr);
            let ws = match accept_async(stream).await {
                Ok(ws) => ws,
                Err(e) => { eprintln!("Handshake failed: {}", e); return; }
            };
            println!("WebSocket connect: {}", addr);

            let mut slot = waiting.lock().await;

            match slot.take() {
                None => {
                    println!("{} waiting for peer", addr);
                    let (peer_tx, mut peer_rx) = tokio::sync::oneshot::channel::<Ws>();
                    *slot = Some(WaitingClient { peer_tx });
                    drop(slot); // release lock NOW before blocking

                    // collect messages while waiting — ws is still whole here
                    let mut queue: Vec<Message> = Vec::new();
                    let mut ws = ws;

                    // poll ws for messages until peer_rx fires
                    loop {
                        tokio::select! {
                            biased; // check peer_rx first every iteration
                            peer = &mut peer_rx => {
                                match peer {
                                    Ok(b_ws) => {
                                        println!("Pair ready, flushing {} queued msgs", queue.len());
                                        tokio::spawn(handle_pair(ws, queue, b_ws, vec![]));
                                    }
                                    Err(_) => {} // sender dropped
                                }
                                return;
                            }
                            msg = ws.next() => {
                                match msg {
                                    Some(Ok(m)) => queue.push(m),
                                    _ => return, // A disconnected
                                }
                            }
                        }
                    }
                }
                Some(other) => {
                    println!("Matched {} with waiting client", addr);
                    drop(slot);
                    let _ = other.peer_tx.send(ws); // wake A with B's ws
                }
            }
        });
    }
}

async fn handle_pair(
    a: Ws, a_queue: Vec<Message>,
    b: Ws, b_queue: Vec<Message>,
) {
    let (mut a_tx, a_rx) = a.split();
    let (mut b_tx, b_rx) = b.split();

    for msg in a_queue {
        if b_tx.send(msg).await.is_err() { return; }
    }
    for msg in b_queue {
        if a_tx.send(msg).await.is_err() { return; }
    }

    let a_to_b = forward(a_rx, b_tx);
    let b_to_a = forward(b_rx, a_tx);

    tokio::select! {
        _ = a_to_b => {}
        _ = b_to_a => {}
    }
    println!("Pair disconnected");
}

async fn forward(mut rx: SplitStream<Ws>, mut tx: SplitSink<Ws, Message>) {
    while let Some(msg) = rx.next().await {
        match msg {
            Ok(msg) => { if tx.send(msg).await.is_err() { break; } }
            Err(_) => break,
        }
    }
}