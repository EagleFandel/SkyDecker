//! Streams 16 kHz mono PCM to a local streaming ASR sidecar over WebSocket and
//! relays its partial/final transcript events. The sidecar owns endpointing.
use base64::{Engine, engine::general_purpose::STANDARD};
use futures::StreamExt;
use serde_json::{Value, json};

use super::{Ctx, Input, ModelError, Output, Pcm, ProfileConfig, Speech, SpeechEvent};
use crate::models::brain::transport::{Events, Socket, Transport, invalid_response, output, receive, send};

pub(super) struct LocalStream {
    transport: Transport,
}

impl LocalStream {
    pub fn new(profile: &ProfileConfig, key: Option<&str>) -> Result<Self, ModelError> {
        let endpoint = profile.endpoint_url()?;
        let transport = Transport::new(endpoint, key, "authorization")?;
        if !transport.websocket() {
            return Err(ModelError::Config(
                "Streaming speech requires a WebSocket endpoint".into(),
            ));
        }
        Ok(Self { transport })
    }
}

impl Speech for LocalStream {
    fn open(&self, ctx: Ctx, pcm: Input<Pcm>) -> Output<SpeechEvent> {
        let transport = self.transport.clone();
        output(ctx, move |events| async move {
            let socket = transport.connect("/stream").await?;
            relay(&events, socket, pcm).await
        })
    }
}

async fn relay(
    events: &Events<SpeechEvent>,
    mut socket: Socket,
    mut pcm: Input<Pcm>,
) -> Result<(), ModelError> {
    let mut pcm_open = true;
    loop {
        tokio::task::consume_budget().await;
        tokio::select! {
            frame = pcm.next(), if pcm_open => match frame {
                Some(samples) => {
                    let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
                    let message = json!({"type": "audio", "pcm": STANDARD.encode(bytes)});
                    send(&mut socket, message).await?;
                }
                None => {
                    send(&mut socket, json!({"type": "end"})).await?;
                    pcm_open = false;
                }
            },
            incoming = receive(&mut socket) => {
                let Some(value) = incoming? else {
                    return Ok(());
                };
                let (latency_ms, event) = decode(&value)?;
                if let Some(ms) = latency_ms {
                    events.emit(SpeechEvent::AsrLatency(ms)).await?;
                }
                events.emit(event).await?;
            }
        }
    }
}

fn decode(value: &Value) -> Result<(Option<u64>, SpeechEvent), ModelError> {
    let text = |value: &Value| {
        value["text"]
            .as_str()
            .map(String::from)
            .ok_or_else(invalid_response)
    };
    match value["type"].as_str() {
        Some("speech_started") => Ok((None, SpeechEvent::SpeechStarted)),
        Some("partial") => Ok((None, SpeechEvent::Partial(text(value)?))),
        Some("final") => {
            let ms = value
                .get("ms")
                .filter(|ms| !ms.is_null())
                .map(|ms| ms.as_u64().ok_or_else(invalid_response))
                .transpose()?;
            Ok((ms, SpeechEvent::Final(text(value)?)))
        }
        Some("speech_ended") => Ok((None, SpeechEvent::SpeechEnded)),
        _ => Err(invalid_response()),
    }
}
