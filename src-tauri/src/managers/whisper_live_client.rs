use anyhow::{Result, Context};
use futures_util::{SinkExt, StreamExt};
use log::{debug, error, info};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};
use tauri::{AppHandle, Emitter};

#[derive(Debug, Serialize, Deserialize)]
pub struct WhisperSegment {
    pub text: String,
    pub start: f32,
    pub end: f32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WhisperResponse {
    pub uid: String,
    pub segments: Vec<WhisperSegment>,
}

pub struct WhisperLiveClient {
    tx: mpsc::Sender<Vec<u8>>,
}

impl WhisperLiveClient {
    pub fn new(app_handle: AppHandle) -> Self {
        let (tx, mut rx) = mpsc::channel::<Vec<u8>>(100);
        let url = "ws://127.0.0.1:9090";

        tokio::spawn(async move {
            loop {
                info!("Tentative de connexion à Whisper Live sur {}", url);
                match connect_async(url).await {
                    Ok((mut ws_stream, _)) => {
                        info!("Connecté à Whisper Live");

                        loop {
                            tokio::select! {
                                Some(audio_data) = rx.recv() => {
                                    if let Err(e) = ws_stream.send(Message::Binary(audio_data)).await {
                                        error!("Erreur d'envoi audio WebSocket: {}", e);
                                        break;
                                    }
                                }
                                Some(msg) = ws_stream.next() => {
                                    match msg {
                                        Ok(Message::Text(text)) => {
                                            if let Ok(response) = serde_json::from_str::<WhisperResponse>(&text) {
                                                debug!("Transcription reçue: {:?}", response);
                                                let _ = app_handle.emit("whisper-live-transcription", response);
                                            }
                                        }
                                        Ok(Message::Close(_)) => {
                                            info!("Connexion Whisper Live fermée");
                                            break;
                                        }
                                        Err(e) => {
                                            error!("Erreur WebSocket: {}", e);
                                            break;
                                        }
                                        _ => {}
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        error!("Échec de connexion Whisper Live: {}. Nouvelle tentative dans 5s...", e);
                        tokio::time::sleep(tokio::time::Duration::from_secs(5)).await;
                    }
                }
            }
        });

        Self { tx }
    }

    pub async fn send_audio(&self, pcm_data: Vec<u8>) -> Result<()> {
        self.tx.send(pcm_data).await.context("Échec d'envoi dans le channel MPSC")
    }
}
