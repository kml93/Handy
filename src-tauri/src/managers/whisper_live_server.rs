use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use tokio::sync::Mutex;
use crate::settings::get_settings;
use crate::managers::whisper_live_path_resolver::resolve_whisper_live_path;
use tauri::{AppHandle, Manager};
use tracing::{info, error, warn};

pub struct WhisperLiveServer {
    child: Arc<Mutex<Option<Child>>>,
}

impl WhisperLiveServer {
    pub fn new() -> Self {
        Self {
            child: Arc::new(Mutex::new(None)),
        }
    }

    pub async fn start(&self, app: &AppHandle) -> Result<(), String> {
        let settings = get_settings(app);

        if !settings.use_whisper_live_engine {
            return Ok(());
        }

        let mut child_lock = self.child.lock().await;
        if child_lock.is_some() {
            return Ok(()); // Déjà démarré
        }

        let whisper_path = resolve_whisper_live_path(&settings.whisper_live_path)
            .ok_or_else(|| "Impossible de trouver le répertoire WhisperLive avec run_server.py".to_string())?;

        info!("Démarrage du serveur WhisperLive dans : {:?}", whisper_path);

        let mut args = vec![
            "run".to_string(),
            "run_server.py".to_string(),
            "--port".to_string(),
            "9090".to_string(),
            "--backend".to_string(),
            settings.whisper_live_backend,
            "--cpu_threads".to_string(),
            settings.whisper_live_threads.to_string(),
        ];

        if !settings.whisper_live_cache_path.is_empty() {
            args.push("--cache_path".to_string());
            args.push(settings.whisper_live_cache_path);
        }

        let child = Command::new("uv")
            .args(args)
            .current_dir(whisper_path)
            .stdout(Stdio::null()) // On évite de polluer les logs globaux sauf si nécessaire
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("Échec du lancement de uv : {}", e))?;

        *child_lock = Some(child);
        info!("Serveur WhisperLive lancé avec succès");

        Ok(())
    }

    pub async fn stop(&self) -> Result<(), String> {
        let mut child_lock = self.child.lock().await;
        if let Some(mut child) = child_lock.take() {
            info!("Arrêt du serveur WhisperLive...");
            child.kill().map_err(|e| format!("Erreur lors de l'arrêt : {}", e))?;
            child.wait().map_err(|e| format!("Erreur lors de l'attente de sortie : {}", e))?;
        }
        Ok(())
    }
}

// Implémentation de Drop pour garantir que le processus est tué à la fermeture de l'app
impl Drop for WhisperLiveServer {
    fn drop(&mut self) {
        // Note: Dans un contexte async, drop ne peut pas attendre.
        // On essaie de tuer le processus de manière synchrone si possible.
        if let Ok(mut child_lock) = self.child.try_lock() {
            if let Some(mut child) = child_lock.take() {
                let _ = child.kill();
                warn!("Processus WhisperLive tué via Drop");
            }
        }
    }
}
