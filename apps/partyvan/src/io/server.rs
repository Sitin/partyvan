use futures_util::{SinkExt, StreamExt};
use json::{JsonValue, object::Object};
use tokio::net::TcpListener;
use tokio_websockets::{Error, Message, ServerBuilder};

use crate::io::{ApiHandler, RemoteEvent, LocalEvent, api::{make_local_events_channel, make_remote_events_channel}};

#[derive(Debug, PartialEq, Eq)]
enum MessageParseError {
    NotAText,
    InvalidTextData,
    InvalidJson(json::Error),
    NotAJsonObject,
    ActionNotSpecified,
}

pub async fn start_server() -> Result<ApiHandler, Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("0.0.0.0:3042").await?;

    let (local_tx, mut local_rx) = make_local_events_channel();
    let (remote_tx, remote_rx) = make_remote_events_channel();

    tokio::task::spawn(async move {
        while let Ok((stream, addr)) = listener.accept().await {
            tracing::info!("Received incoming connection from {addr}.");

            let (_request, ws_stream) = ServerBuilder::new()
                .accept(stream)
                .await?;

            let local_rx = local_rx.clone();

            tokio::spawn(async move {
                let (mut ws_sink, mut ws_stream) = ws_stream.split();

                loop {
                    tokio::select! {
                        // Outgoing (local) events
                        Ok(Some(event)) = local_rx.recv() => match event {
                            LocalEvent::Mute(id) => {
                                tracing::info!("Sending 'mute' event for ID={id}...");
                                _ = ws_sink.send(Message::text(json::stringify(json::object! {
                                    action: "mute",
                                    meetId: id,
                                }))).await;
                            },
                            LocalEvent::UnMute(id) => {
                                tracing::info!("Sending 'unmute' event for ID={id}...");
                                _ = ws_sink.send(Message::text(json::stringify(json::object! {
                                    action: "unmute",
                                    meetId: id,
                                }))).await;
                            },
                        },
                        // Incoming (remote) events
                        msg = ws_stream.next() => match msg {
                            Some(Ok(msg)) => {
                                let (action, data) = match parse_remote_message_data(msg) {
                                    Ok((action, data)) => (action, data),
                                    Err(err) => {
                                        tracing::warn!("Message parsing error: {err:?}");
                                        continue;
                                    }
                                };

                                match action.as_str() {
                                    "greeting" => {
                                        tracing::info!("Received greeting from client.");
                                        
                                        _ = ws_sink.send(Message::text(json::stringify(json::object! {
                                            action: "greeting",
                                        }))).await;

                                        tracing::info!("Sent greeting event to client.");
                                    }
                                    "heartbeat" => {
                                        tracing::info!("Received heartbeat.");
                                    }
                                    "register" => {
                                        tracing::info!("Registering new meeting.");
                                    }
                                    "deregister" => {
                                        tracing::info!("Registering new meeting.");
                                    }
                                    _ => {
                                        tracing::warn!("Received unknown action: '{action}'");
                                    }
                                }
                            }
                            _ => break,
                        }
                    }
                }

                tracing::warn!("Connection to {addr} closed.");
                Ok::<_, Error>(())
            });
        }

        tracing::warn!("WebSocket server stopped.");
        Ok::<_, Error>(())
    });

    Ok(ApiHandler::new(local_tx, remote_rx))
}

fn parse_remote_message_data(message: Message) -> Result<(String, Object), MessageParseError> {
    if !message.is_text() {
        return Err(MessageParseError::NotAText);
    }
    let text = if let Some(text) = message.as_text() {
        text
    } else {
        return Err(MessageParseError::InvalidTextData);
    };

    tracing::debug!("Received message: {text}");

    let data: Object = match json::parse(text) {
        Ok(JsonValue::Object(data)) => data,
        Ok(data) => {
            return Err(MessageParseError::NotAJsonObject);
        }
        Err(err) => {
            return Err(MessageParseError::InvalidJson(err));
        }
    };

    tracing::debug!("Received message data: {data:?}");

    let action = if let Some(JsonValue::Short(action)) = data.get("action").cloned() {
        action.to_string()
    } else {
        return Err(MessageParseError::ActionNotSpecified);
    };

    tracing::debug!("Received action: '{action}'");

    Ok((action, data))
}
