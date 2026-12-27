use futures_util::{SinkExt, StreamExt};
use tokio::{net::TcpListener, sync::broadcast};
use tokio_tungstenite::{accept_async, tungstenite::Message};

// https://websocket.org/guides/languages/rust/
#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = TcpListener::bind("127.0.0.1:8030").await?;
    let (tx, _) = broadcast::channel::<String>(256);
    loop {
        println!("waiting");
        let (stream, addr) = listener.accept().await?;
        println!("connected to {addr}");
        let tx = tx.clone();
        let mut rx = tx.subscribe();

        tokio::spawn(async move {
            let Ok(ws) = accept_async(stream).await else {
                println!("{addr}: handshake failed");
                return;
            };
            println!("upgraded to ws");
            let (mut sink, mut source) = ws.split();

            if let Err(e) = sink.send(Message::text("helllo")).await { println!("{e}") }

            let write = tokio::spawn(async move {
                while let Ok(msg) = rx.recv().await {
                    if sink.send(Message::text(msg)).await.is_err() {
                        break;
                    }
                }
            });

            while let Some(Ok(msg)) = source.next().await {
                dbg!(&msg);
                if let Message::Text(text) = msg {
                    let _ = tx.send(text.as_str().into());
                }
            }
            write.abort();
            println!("{addr} disconnected");
        });
    }
}
