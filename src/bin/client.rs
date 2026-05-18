use futures_util::SinkExt;
use futures_util::stream::StreamExt;
use http::Uri;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio_websockets::{ClientBuilder, Message};

fn split_sender_and_body(text: &str) -> (&str, &str) {
    if let Some(closing) = text.find(']') {
        if text.starts_with('[') {
            let sender = &text[1..closing];
            let body = text[closing + 1..].trim_start();
            return (sender, body);
        }
    }
    ("unknown", text)
}

#[tokio::main]
async fn main() -> Result<(), tokio_websockets::Error> {
    let (mut ws_stream, _) =
        ClientBuilder::from_uri(Uri::from_static("ws://127.0.0.1:8080"))
            .connect()
            .await?;

    let stdin = tokio::io::stdin();
    let mut stdin = BufReader::new(stdin).lines();

    println!("Connected to chat server.");
    println!("Type a message and press Enter.");

    loop {
        tokio::select! {
            user_input = stdin.next_line() => {
                match user_input {
                    Ok(Some(line)) => {
                        if line.trim().is_empty() {
                            continue;
                        }
                        ws_stream.send(Message::text(line)).await?;
                    }
                    Ok(None) => {
                        break;
                    }
                    Err(err) => {
                        eprintln!("stdin error: {err}");
                        break;
                    }
                }
            }
            incoming = ws_stream.next() => {
                match incoming {
                    Some(Ok(msg)) => {
                        if msg.is_text() {
                            if let Some(text) = msg.as_text() {
                                let (sender, body) = split_sender_and_body(text);
                                println!("From {sender}: {body}");
                            }
                        } else if msg.is_close() {
                            println!("Server closed the connection");
                            break;
                        }
                    }
                    Some(Err(err)) => {
                        eprintln!("websocket error: {err}");
                        break;
                    }
                    None => {
                        println!("Disconnected from server");
                        break;
                    }
                }
            }
        }
    }

    Ok(())
}
