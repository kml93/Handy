use anyhow::{Result, Context};
use futures_util::{SinkExt, StreamExt};
use log::{debug, error, info, warn};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::mpsc;
use tokio_tungstenite::{connect_async, tungstenite::protocol::Message};
use tauri::{AppHandle, Emitter, Manager};
use crate::settings::get_settings;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WhisperSegment {
    pub text: String,
    pub start: String,
    pub end: String,
    pub completed: bool,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct WhisperResponse {
    pub uid: String,
    #[serde(default)]
    pub segments: Vec<WhisperSegment>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(default)]
    pub message: Option<String>,
}

pub enum WhisperMessage {
    Audio(Vec<f32>),
    Stop,
}

pub struct WhisperLiveClient {
    tx: mpsc::Sender<WhisperMessage>,
}

impl WhisperLiveClient {
    pub fn new(app_handle: AppHandle) -> Self {
        let (tx, mut rx) = mpsc::channel::<WhisperMessage>(100);
        let url = "ws://127.0.0.1:9090";

        tauri::async_runtime::spawn(async move {
            let mut last_text = String::new();
            loop {
                info!("Tentative de connexion à Whisper Live sur {}", url);
                match connect_async(url).await {
                    Ok((mut ws_stream, _)) => {
                        info!("Connecté à Whisper Live. Envoi du handshake...");

                        let settings = get_settings(&app_handle);
                        let language = settings.whisper_live_language.unwrap_or_else(|| "None".to_string());

                        // ÉTAPE 2 : Handshake initial dynamique
                        let handshake = serde_json::json!({
                            "uid": "handy-uuid",
                            "language": if language == "None" { serde_json::Value::Null } else { serde_json::Value::String(language) },
                            "task": "transcribe",
                            "use_vad": true,
                            "model": settings.whisper_live_model
                        });

                        if let Err(e) = ws_stream.send(Message::Text(handshake.to_string().into())).await {
                            error!("Erreur d'envoi du handshake: {}", e);
                            continue;
                        }

                        let mut server_ready = false;

                        loop {
                            tokio::select! {
                                Some(whisper_msg) = rx.recv() => {
                                    match whisper_msg {
                                        WhisperMessage::Audio(audio_data) => {
                                            if !server_ready {
                                                continue; // On ignore l'audio tant que le serveur n'est pas prêt
                                            }

                                            // ÉTAPE 2 : Conversion f32 -> bytes (LE)
                                            let binary_data: Vec<u8> = audio_data
                                                .iter()
                                                .flat_map(|&f| f.to_le_bytes())
                                                .collect();

                                            if let Err(e) = ws_stream.send(Message::Binary(binary_data.into())).await {
                                                error!("Erreur d'envoi audio WebSocket: {}", e);
                                                break;
                                            }
                                        }
                                        WhisperMessage::Stop => {
                                            let _ = ws_stream.send(Message::Text("END_OF_AUDIO".into())).await;
                                            info!("Signal END_OF_AUDIO envoyé");
                                        }
                                    }
                                }
                                Some(msg) = ws_stream.next() => {
                                    match msg {
                                        Ok(Message::Text(text)) => {
                                            debug!("Message texte reçu de Whisper Live: {}", text);

                                            // ÉTAPE 2 : Attente du signal READY
                                            if text.contains("SERVER_READY") {
                                                info!("Serveur WhisperLive prêt à recevoir l'audio");
                                                server_ready = true;
                                                continue;
                                            }

                                            match serde_json::from_str::<WhisperResponse>(&text) {
                                                Ok(response) => {
                                                    if let Some(status) = &response.status {
                                                        if status == "WAIT" {
                                                            warn!("Serveur Whisper Live plein. Message: {:?}", response.message);
                                                            break;
                                                        }
                                                        if status == "ERROR" {
                                                            error!("Erreur du serveur Whisper Live: {:?}", response.message);
                                                            break;
                                                        }
                                                    }

                                                    if response.segments.is_empty() {
                                                        continue;
                                                    }

                                                    debug!("Transcription reçue: {:?}", response);

                                                    // Concaténation des segments pour le texte complet
                                                    let new_text = response.segments.iter().map(|s| s.text.as_str()).collect::<Vec<_>>().join("");
                                                    let is_final = response.segments.last().map(|s| s.completed).unwrap_or(false);

                                                    if let Some(enigo_state) = app_handle.try_state::<crate::input::EnigoState>() {
                                                        if let Err(e) = enigo_state.type_with_diff(&last_text, &new_text) {
                                                            error!("Erreur lors de l'injection RealtimeDiff: {}", e);
                                                        }
                                                    }

                                                    if is_final {
                                                        last_text = String::new();
                                                        if let Some(enigo_state) = app_handle.try_state::<crate::input::EnigoState>() {
                                                            let _ = enigo_state.type_with_diff("", " ");
                                                        }
                                                    } else {
                                                        last_text = new_text;
                                                    }

                                                    let _ = app_handle.emit("whisper-live-transcription", response);
                                                }
                                                Err(e) => {
                                                    if !text.contains("SERVER_READY") && !text.contains("status") {
                                                        warn!("Échec du parsing du message Whisper: {}. Erreur: {}", text, e);
                                                    }
                                                }
                                            }
                                        }
                                        Ok(Message::Close(frame)) => {
                                            info!("Connexion Whisper Live fermée par le serveur: {:?}", frame);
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

    pub async fn send_audio(&self, audio_data: Vec<f32>) -> Result<()> {
        self.tx.send(WhisperMessage::Audio(audio_data)).await.context("Échec d'envoi dans le channel MPSC")
    }

    pub async fn stop(&self) -> Result<()> {
        self.tx.send(WhisperMessage::Stop).await.context("Échec d'envoi Stop dans le channel MPSC")
    }
}
